//! Audio capture: the microphone through cpal, system audio through the platform's loopback.
//! Every source writes 16 kHz mono into the shared [`Mixer`].

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use notlok_core::audio::{Mixer, Resampler, Source, SAMPLE_RATE};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_millis(100);

/// A poisoned lock only means another thread panicked; the audio data is still usable.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A running recording. Setting `stop` ends every capture thread.
pub struct Capture {
    pub mixer: Arc<Mutex<Mixer>>,
    pub stop: Arc<AtomicBool>,
    started: Instant,
    sources: Vec<JoinHandle<()>>,
}

impl Capture {
    /// Ends every source and waits for it, so the mixer holds the last samples and the
    /// devices are free for the next recording.
    pub fn finish(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for source in self.sources.drain(..) {
            let _ = source.join();
        }
    }

    /// Timeline position of the clock, in samples.
    pub fn position(&self) -> usize {
        position(self.started)
    }
}

fn position(started: Instant) -> usize {
    (started.elapsed().as_secs_f64() * SAMPLE_RATE as f64) as usize
}

/// Where one source delivers its samples.
#[derive(Clone)]
pub struct Sink {
    mixer: Arc<Mutex<Mixer>>,
    started: Instant,
    source: Source,
}

impl Sink {
    pub fn write(&self, samples: &[f32]) {
        lock(&self.mixer).write(self.source, samples, position(self.started));
    }
}

/// Starts the microphone and, when asked, system audio. Returns once every source is running,
/// or the first error. `on_level` receives the peak level ten times a second.
pub fn start(
    device: Option<String>,
    system_audio: bool,
    on_level: impl Fn(f32) + Send + 'static,
) -> Result<Capture, String> {
    let mut capture = Capture {
        mixer: Arc::default(),
        stop: Arc::default(),
        started: Instant::now(),
        sources: Vec::new(),
    };
    let sink = |source| Sink {
        mixer: capture.mixer.clone(),
        started: capture.started,
        source,
    };
    let (ready, started) = channel();

    let (microphone_sink, mixer) = (sink(Source::Microphone), capture.mixer.clone());
    let mut sources = vec![spawn(
        capture.stop.clone(),
        ready.clone(),
        move || microphone(device.as_deref(), microphone_sink),
        move || {
            // The lock is released before the event goes out: audio callbacks wait on it.
            let peak = lock(&mixer).take_peak();
            on_level(peak);
        },
    )];
    if system_audio {
        let system_sink = sink(Source::System);
        sources.push(spawn(
            capture.stop.clone(),
            ready.clone(),
            move || system(system_sink),
            || {},
        ));
    }
    drop(ready);
    capture.sources = sources;

    // A source that panicked while opening reports nothing; that is a failure too.
    let results: Vec<Result<(), String>> = started.iter().collect();
    let failure = results
        .iter()
        .find_map(|result| result.clone().err())
        .or_else(|| (results.len() < capture.sources.len()).then(|| "capture_failed".into()));
    if let Some(error) = failure {
        capture.finish();
        return Err(error);
    }
    Ok(capture)
}

/// Runs one source on its own thread: cpal streams must stay on the thread that built them.
/// The value returned by `open` keeps the source alive until `stop` is set.
fn spawn<G>(
    stop: Arc<AtomicBool>,
    ready: Sender<Result<(), String>>,
    open: impl FnOnce() -> Result<G, String> + Send + 'static,
    tick: impl Fn() + Send + 'static,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let source = open();
        let _ = ready.send(source.as_ref().map(|_| ()).map_err(String::clone));
        drop(ready);
        while source.is_ok() && !stop.load(Ordering::Relaxed) {
            thread::sleep(TICK);
            tick();
        }
    })
}

fn microphone(name: Option<&str>, sink: Sink) -> Result<cpal::Stream, String> {
    let host = cpal::default_host();
    let device = name
        .and_then(|name| {
            host.input_devices()
                .ok()?
                .find(|device| device.name().is_ok_and(|found| found == name))
        })
        .or_else(|| host.default_input_device())
        .ok_or("no_microphone")?;
    let config = device.default_input_config().map_err(text)?;
    input_stream(&device, &config, sink)
}

#[cfg(target_os = "macos")]
fn system(sink: Sink) -> Result<crate::macos::SystemAudio, String> {
    crate::macos::SystemAudio::start(sink)
}

/// WASAPI loopback: an input stream opened on the default output device.
#[cfg(target_os = "windows")]
fn system(sink: Sink) -> Result<cpal::Stream, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no_output_device")?;
    let config = device.default_output_config().map_err(text)?;
    input_stream(&device, &config, sink)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn system(_sink: Sink) -> Result<(), String> {
    Err("system_audio_unsupported".into())
}

fn input_stream(
    device: &cpal::Device,
    config: &cpal::SupportedStreamConfig,
    sink: Sink,
) -> Result<cpal::Stream, String> {
    let mut resampler = Resampler::new(config.sample_rate().0, config.channels());
    let mut mono = Vec::new();
    let mut feed = move |frames: &[f32]| {
        mono.clear();
        resampler.push(frames, &mut mono);
        sink.write(&mono);
    };
    let on_error = |error| eprintln!("audio stream error: {error}");
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(
            &config.config(),
            move |frames: &[f32], _: &cpal::InputCallbackInfo| feed(frames),
            on_error,
            None,
        ),
        cpal::SampleFormat::I16 => {
            let mut floats = Vec::new();
            device.build_input_stream(
                &config.config(),
                move |frames: &[i16], _: &cpal::InputCallbackInfo| {
                    floats.clear();
                    floats.extend(frames.iter().map(|&sample| f32::from(sample) / 32768.0));
                    feed(&floats);
                },
                on_error,
                None,
            )
        }
        format => return Err(format!("unsupported sample format: {format:?}")),
    }
    .map_err(text)?;
    stream.play().map_err(text)?;
    Ok(stream)
}

pub fn input_devices() -> Vec<String> {
    cpal::default_host()
        .input_devices()
        .map(|devices| devices.filter_map(|device| device.name().ok()).collect())
        .unwrap_or_default()
}

pub fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}
