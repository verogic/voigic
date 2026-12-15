/// The silence after each sentence of a block, in seconds. Kokoro trims the silence at both ends
/// of what it says, so without it the sentences run into each other.
pub const SENTENCE_PAUSE_SECONDS: f32 = 0.35;

/// The silence between two blocks (paragraphs), in seconds.
pub const PARAGRAPH_PAUSE_SECONDS: f32 = 0.8;

/// The silence between the clauses of a sentence that is too long for one run of the model.
pub const CLAUSE_PAUSE_SECONDS: f32 = 0.15;

/// The longest pause tag that voigic accepts, in seconds. A longer tag is cut to this length.
pub const MAX_PAUSE_SECONDS: f32 = 10.0;

/// The number of silent samples for a pause.
///
/// # Parameters
///
/// - `seconds`: the pause, cut to 0..=[`MAX_PAUSE_SECONDS`].
/// - `sample_rate`: the sample rate in hertz.
///
/// # Returns
///
/// The number of samples.
pub(super) fn pause_samples(seconds: f32, sample_rate: u32) -> usize {
    let seconds = seconds.clamp(0.0, MAX_PAUSE_SECONDS);
    (f64::from(seconds) * f64::from(sample_rate)).round() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuts_long_and_negative_pauses() {
        assert_eq!(pause_samples(0.5, 24_000), 12_000);
        assert_eq!(pause_samples(60.0, 24_000), 240_000);
        assert_eq!(pause_samples(-1.0, 24_000), 0);
    }
}
