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
    seconds >= expected_seconds(text, rate) * 0.55 && seconds <= longest_seconds(text, rate)
}

/// The longest speech that [`plausible_length`] accepts for a sentence: the decoder can stop
/// there, because a longer take is refused anyway.
///
/// # Parameters
///
/// - `text`: the text of the sentence.
/// - `rate`: the speaking rate step of the voice, from -3 to 3.
///
/// # Returns
///
/// The seconds.
pub fn longest_seconds(text: &str, rate: i8) -> f64 {
    expected_seconds(text, rate) * 2.0 + 1.0
}

/// The usual length of a sentence at a speaking rate.
fn expected_seconds(text: &str, rate: i8) -> f64 {
    let words = text
        .split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count()
        .max(1) as f64;
    words * SECONDS_PER_WORD / RATE_STEP.powi(i32::from(rate))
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
        assert!(!plausible_length(text, longest_seconds(text, 0) + 0.1, 0));
    }
}
