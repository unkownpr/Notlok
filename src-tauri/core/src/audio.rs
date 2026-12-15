//! Audio pipeline: resample to what Whisper expects, mix the capture sources, cut into chunks.

/// Whisper takes 16 kHz mono `f32`.
pub const SAMPLE_RATE: usize = 16_000;
/// Chunks sent to Whisper stay inside its 30 s window.
pub const CHUNK_MIN: usize = 15 * SAMPLE_RATE;
pub const CHUNK_MAX: usize = 25 * SAMPLE_RATE;

/// A source this far behind the clock was silent (WASAPI loopback sends nothing during silence).
const GAP: usize = SAMPLE_RATE / 2;
/// The newest second may still receive late callbacks, so it is not cut yet.
const SETTLE: usize = SAMPLE_RATE;
const CUT_FRAME: usize = SAMPLE_RATE / 10;
const SILENCE: f32 = 0.01;

/// Streaming downmix and resample to 16 kHz mono. State carries over between calls, so
/// callback-sized pieces give the same output as one long buffer.
pub struct Resampler {
    from: usize,
    channels: usize,
    phase: usize,
    sum: f32,
    count: u16,
}

impl Resampler {
    pub fn new(from_rate: u32, channels: u16) -> Self {
        Self {
            from: from_rate.max(1) as usize,
            channels: channels.max(1) as usize,
            phase: 0,
            sum: 0.0,
            count: 0,
        }
    }

    /// `interleaved` holds whole frames. Appends the converted samples to `out`.
    // ponytail: box-filter decimation, no real low-pass. Swap in `rubato` if aliasing ever hurts transcripts.
    pub fn push(&mut self, interleaved: &[f32], out: &mut Vec<f32>) {
        for frame in interleaved.chunks_exact(self.channels) {
            let mono = frame.iter().sum::<f32>() / self.channels as f32;
            self.sum += mono;
            self.count += 1;
            self.phase += SAMPLE_RATE;
            while self.phase >= self.from {
                self.phase -= self.from;
                // Upsampling emits more than once per input frame; the extra samples repeat it.
                out.push(if self.count > 0 {
                    self.sum / f32::from(self.count)
                } else {
                    mono
                });
                self.sum = 0.0;
                self.count = 0;
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Source {
    Microphone = 0,
    System = 1,
}

/// Capture sources summed onto one timeline. Positions are sample counts since recording started.
#[derive(Default)]
pub struct Mixer {
    buf: Vec<f32>,
    /// Timeline position of `buf[0]`.
    base: usize,
    cursors: [usize; 2],
    peak: f32,
}

impl Mixer {
    /// Adds `samples` from one source. `now` is the clock position when they arrived.
    pub fn write(&mut self, source: Source, samples: &[f32], now: usize) {
        let cursor = &mut self.cursors[source as usize];
        let expected = now.saturating_sub(samples.len());
        if *cursor + GAP < expected {
            *cursor = expected;
        }
        // Samples older than what was already handed out are dropped.
        let skip = self.base.saturating_sub(*cursor).min(samples.len());
        let at = (*cursor + skip).saturating_sub(self.base);
        let fresh = &samples[skip..];
        if self.buf.len() < at + fresh.len() {
            self.buf.resize(at + fresh.len(), 0.0);
        }
        for (mixed, sample) in self.buf[at..].iter_mut().zip(fresh) {
            *mixed += sample;
            self.peak = self.peak.max(sample.abs());
        }
        *cursor += samples.len();
    }

    /// Loudest sample since the last call, for the level meter.
    pub fn take_peak(&mut self) -> f32 {
        std::mem::take(&mut self.peak).min(1.0)
    }

    /// The next chunk once enough audio has settled, cut where it is quietest so words stay whole.
    pub fn take_chunk(&mut self, now: usize) -> Option<Vec<f32>> {
        let settled = now.saturating_sub(SETTLE).saturating_sub(self.base);
        if settled < CHUNK_MAX {
            return None;
        }
        if self.buf.len() < CHUNK_MAX {
            self.buf.resize(CHUNK_MAX, 0.0);
        }
        let cut = quietest_cut(&self.buf[..CHUNK_MAX]);
        Some(self.drain(cut))
    }

    /// Everything that is left, when recording stops.
    pub fn take_rest(&mut self) -> Vec<f32> {
        self.drain(self.buf.len())
    }

    fn drain(&mut self, count: usize) -> Vec<f32> {
        self.base += count;
        self.buf
            .drain(..count)
            .map(|sample| sample.clamp(-1.0, 1.0))
            .collect()
    }
}

/// Middle of the lowest-energy 100 ms frame after `CHUNK_MIN`.
fn quietest_cut(window: &[f32]) -> usize {
    (CHUNK_MIN..=window.len() - CUT_FRAME)
        .step_by(CUT_FRAME)
        .map(|start| {
            let energy: f32 = window[start..start + CUT_FRAME].iter().map(|s| s * s).sum();
            (energy, start)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(window.len(), |(_, start)| start + CUT_FRAME / 2)
}

/// Whisper invents text for silent input, so silent chunks are skipped.
pub fn is_silent(samples: &[f32]) -> bool {
    samples.iter().all(|sample| sample.abs() < SILENCE)
}
