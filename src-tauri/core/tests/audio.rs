use notlok_core::audio::{is_silent, Mixer, Resampler, Source, CHUNK_MAX, SAMPLE_RATE};

fn resample(rate: u32, channels: u16, input: &[f32]) -> Vec<f32> {
    let mut out = Vec::new();
    Resampler::new(rate, channels).push(input, &mut out);
    out
}

#[test]
fn downsampling_averages_the_samples_it_replaces() {
    assert_eq!(
        resample(48_000, 1, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
        [2.0, 5.0]
    );
}

#[test]
fn stereo_is_mixed_down_to_mono() {
    assert_eq!(resample(16_000, 2, &[1.0, 3.0, 2.0, 4.0]), [2.0, 3.0]);
}

#[test]
fn upsampling_repeats_samples() {
    assert_eq!(resample(8_000, 1, &[1.0, 2.0]), [1.0, 1.0, 2.0, 2.0]);
}

#[test]
fn resampling_in_pieces_equals_resampling_at_once() {
    let input: Vec<f32> = (0..4410).map(|i| (i % 97) as f32 / 97.0).collect();
    let whole = resample(44_100, 1, &input);
    assert_eq!(whole.len(), 1600);

    let mut pieces = Vec::new();
    let mut resampler = Resampler::new(44_100, 1);
    let mut rest = input.as_slice();
    for size in [1, 7, 64, 1000, 3, 441, 5000] {
        let (head, tail) = rest.split_at(size.min(rest.len()));
        resampler.push(head, &mut pieces);
        rest = tail;
    }
    assert!(rest.is_empty());
    assert_eq!(pieces, whole);
}

#[test]
fn sources_are_summed_on_one_timeline() {
    let mut mixer = Mixer::default();
    mixer.write(Source::Microphone, &[0.5; 4], 4);
    mixer.write(Source::System, &[0.25; 4], 4);
    assert_eq!(mixer.take_rest(), [0.75; 4]);
}

#[test]
fn the_mix_is_clamped_to_full_scale() {
    let mut mixer = Mixer::default();
    mixer.write(Source::Microphone, &[0.8, -0.8], 2);
    mixer.write(Source::System, &[0.8, -0.8], 2);
    assert_eq!(mixer.take_rest(), [1.0, -1.0]);
}

#[test]
fn a_source_that_was_silent_resumes_at_the_clock_position() {
    let mut mixer = Mixer::default();
    mixer.write(Source::System, &[0.1; 4], 4);
    mixer.write(Source::System, &[0.2; 4], 20_000);
    let mix = mixer.take_rest();
    assert_eq!(mix.len(), 20_000);
    assert_eq!(mix[..4], [0.1; 4]);
    assert!(mix[4..19_996].iter().all(|&sample| sample == 0.0));
    assert_eq!(mix[19_996..], [0.2; 4]);
}

#[test]
fn callback_jitter_does_not_open_a_gap() {
    let mut mixer = Mixer::default();
    mixer.write(Source::Microphone, &[0.1; 160], 160);
    mixer.write(Source::Microphone, &[0.1; 160], 400);
    assert_eq!(mixer.take_rest().len(), 320);
}

#[test]
fn no_chunk_before_enough_audio_has_settled() {
    let mut mixer = Mixer::default();
    mixer.write(Source::Microphone, &[0.5; 400_000], 400_000);
    assert!(mixer.take_chunk(415_999).is_none());
    assert!(mixer.take_chunk(416_000).is_some());
}

#[test]
fn a_chunk_is_cut_in_the_quietest_frame() {
    let mut audio = vec![0.5; 400_000];
    audio[320_000..321_600].fill(0.0);
    let mut mixer = Mixer::default();
    mixer.write(Source::Microphone, &audio, 400_000);
    let chunk = mixer.take_chunk(416_000).unwrap();
    assert_eq!(chunk.len(), 320_800);
    assert_eq!(mixer.take_rest().len(), 79_200);
}

#[test]
fn silence_from_every_source_still_advances_the_timeline() {
    let mut mixer = Mixer::default();
    let chunk = mixer.take_chunk(416_000).unwrap();
    assert_eq!(chunk.len(), 240_800);
    assert!(is_silent(&chunk));
}

#[test]
fn samples_older_than_the_last_cut_are_dropped() {
    let mut mixer = Mixer::default();
    mixer.take_chunk(416_000).unwrap();
    mixer.write(Source::System, &[0.5; 100], 100);
    let rest = mixer.take_rest();
    assert_eq!(rest.len(), 159_200);
    assert!(rest.iter().all(|&sample| sample == 0.0));
}

#[test]
fn chunks_hand_out_every_sample_exactly_once() {
    let mut seed = 7u32;
    let mut random = move || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) % 2000
    };
    let input: Vec<f32> = (0..60 * SAMPLE_RATE)
        .map(|i| (i % 211) as f32 / 422.0)
        .collect();

    let mut mixer = Mixer::default();
    let mut output = Vec::new();
    let mut written = 0;
    while written < input.len() {
        let size = (random() as usize + 1).min(input.len() - written);
        mixer.write(
            Source::Microphone,
            &input[written..written + size],
            written + size,
        );
        written += size;
        while let Some(chunk) = mixer.take_chunk(written) {
            assert!(chunk.len() <= CHUNK_MAX);
            output.extend(chunk);
        }
    }
    output.extend(mixer.take_rest());
    assert_eq!(output.len(), 960_000);
    assert!(output == input);
}

#[test]
fn the_peak_is_reported_once() {
    let mut mixer = Mixer::default();
    mixer.write(Source::Microphone, &[0.1, -0.6, 0.3], 3);
    assert_eq!(mixer.take_peak(), 0.6);
    assert_eq!(mixer.take_peak(), 0.0);
}

#[test]
fn silence_is_anything_below_one_percent_of_full_scale() {
    assert!(is_silent(&[0.0, 0.009, -0.009]));
    assert!(!is_silent(&[0.0, 0.02]));
    assert!(!is_silent(&[-0.02]));
}
