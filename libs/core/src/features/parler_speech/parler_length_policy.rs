/// The seconds that one word takes at a moderate speaking rate.
const SECONDS_PER_WORD: f64 = 0.33;
/// How much one rate step changes the speed.
const RATE_STEP: f64 = 1.15;

/// True when a sentence has a plausible length for its words: Parler-TTS can end a sentence too
/// early, or ramble past its end, and then voigic makes it again.
///
/// # Parameters
///
/// - `text`: the text of the sentence.
/// - `seconds`: the length of its speech.
/// - `rate`: the speaking rate step of the voice, from -3 to 3.
///
/// # Returns
///
/// Whether the length is plausible.
pub fn plausible_length(text: &str, seconds: f64, rate: i8) -> bool {
    let words = text
        .split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count()
        .max(1) as f64;
    let expected = words * SECONDS_PER_WORD / RATE_STEP.powi(i32::from(rate));
    seconds >= expected * 0.55 && seconds <= expected * 2.5 + 1.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_sentences_cut_short_or_too_long() {
        let text = "The old lighthouse stood alone on the rocky shore.";
        assert!(plausible_length(text, 3.2, 0));
        assert!(!plausible_length(text, 1.44, 0));
        assert!(!plausible_length(text, 12.0, 0));
        assert!(plausible_length(text, 2.3, 3));
    }
}
