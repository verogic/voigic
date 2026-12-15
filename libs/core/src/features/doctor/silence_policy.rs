/// The peak level under which audio counts as silent. Kokoro speech peaks far above it (about
/// 0.3 to 0.9), so a value under it means the model gave nothing usable.
pub const SILENCE_PEAK: f32 = 1e-3;

/// Decides whether audio counts as silent: no samples, a sample that is not a number, or a peak
/// under [`SILENCE_PEAK`].
///
/// # Parameters
///
/// - `samples`: the audio, from -1 to 1.
///
/// # Returns
///
/// `true` when the audio is silent or broken.
pub fn is_silent(samples: &[f32]) -> bool {
    if samples.is_empty() || samples.iter().any(|sample| !sample.is_finite()) {
        return true;
    }
    samples
        .iter()
        .fold(0f32, |peak, sample| peak.max(sample.abs()))
        < SILENCE_PEAK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeros_noise_floor_and_broken_samples_count_as_silent() {
        assert!(is_silent(&[]));
        assert!(is_silent(&[0.0; 2400]));
        assert!(is_silent(&[0.0005, -0.0009]));
        assert!(is_silent(&[0.5, f32::NAN]));
    }

    #[test]
    fn speech_does_not_count_as_silent() {
        assert!(!is_silent(&[0.0, 0.3, -0.6, 0.1]));
    }
}
