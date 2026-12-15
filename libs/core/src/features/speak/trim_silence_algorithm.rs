/// The frame of the silence measure, in samples.
const FRAME_LENGTH: usize = 2048;
/// The step between frames, in samples.
const HOP_LENGTH: usize = 512;
/// A frame this far below the loudest frame is silence, in decibels.
const TOP_DB: f64 = 60.0;
/// The smallest power, as librosa's `amin` squared.
const MIN_POWER: f64 = 1e-10;

/// Removes the silence at the start and the end, as librosa's `effects.trim` with its defaults
/// (60 dB below the loudest frame, frames of 2048 samples every 512, centred), which kokoro-onnx
/// uses.
///
/// The measure is in `f64` where numpy uses `float32`; the two differ only for a frame that is
/// exactly at the threshold.
///
/// # Parameters
///
/// - `samples`: the audio.
///
/// # Returns
///
/// The first and the last-plus-one sample to keep. An all-zero signal is kept whole, as librosa keeps it: its loudest frame is the floor.
pub fn trim_silence(samples: &[f32]) -> (usize, usize) {
    let half = FRAME_LENGTH / 2;
    let padded_len = samples.len() + 2 * half;
    if padded_len < FRAME_LENGTH {
        return (0, 0);
    }
    let value = |i: usize| -> f64 {
        i.checked_sub(half)
            .and_then(|j| samples.get(j))
            .map_or(0.0, |s| f64::from(*s))
    };
    let frames = 1 + (padded_len - FRAME_LENGTH) / HOP_LENGTH;
    let rms: Vec<f64> = (0..frames)
        .map(|frame| {
            let start = frame * HOP_LENGTH;
            let power: f64 = (start..start + FRAME_LENGTH)
                .map(|i| value(i).powi(2))
                .sum();
            (power / FRAME_LENGTH as f64).sqrt()
        })
        .collect();
    let loudest = rms.iter().copied().fold(0.0_f64, f64::max);
    let reference = 10.0 * loudest.powi(2).max(MIN_POWER).log10();
    let loud: Vec<usize> = rms
        .iter()
        .enumerate()
        .filter(|(_, r)| 10.0 * r.powi(2).max(MIN_POWER).log10() - reference > -TOP_DB)
        .map(|(frame, _)| frame)
        .collect();
    match (loud.first(), loud.last()) {
        (Some(first), Some(last)) => (
            first * HOP_LENGTH,
            ((last + 1) * HOP_LENGTH).min(samples.len()),
        ),
        _ => (0, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_sound_between_silences() {
        let mut samples = vec![0.0_f32; 24_000];
        samples[10_000..14_000]
            .iter_mut()
            .enumerate()
            .for_each(|(i, s)| *s = (i as f32 * 0.1).sin() * 0.5);
        let (start, end) = trim_silence(&samples);
        assert!(start <= 10_000 && start > 8_000, "start {start}");
        assert!((14_000..16_000).contains(&end), "end {end}");
    }

    #[test]
    fn keeps_all_of_a_digital_silence_as_librosa_does() {
        assert_eq!(trim_silence(&[0.0; 5000]), (0, 5000));
    }
}
