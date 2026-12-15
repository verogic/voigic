/// Converts samples from -1..1 to 16-bit integers as libsndfile 1.2 does for soundfile's
/// `PCM_16`: times 32768, rounded down, clipped to the 16-bit range. The product is exact,
/// because 32768 is a power of two.
///
/// # Parameters
///
/// - `samples`: the float samples.
///
/// # Returns
///
/// The 16-bit samples.
pub fn pcm16_samples(samples: &[f32]) -> Vec<i16> {
    samples
        .iter()
        .map(|s| (f64::from(*s) * 32768.0).floor().clamp(-32768.0, 32767.0) as i16)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_rounds_down_and_clips() {
        assert_eq!(
            pcm16_samples(&[0.0, 1.0, -1.0, 2.0, 0.5, -0.00001, 0.99999]),
            vec![0, 32767, -32768, 32767, 16384, -1, 32767]
        );
    }
}
