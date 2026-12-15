use super::kokoro_vocabulary_config::vocabulary;

/// Maps phonemes to Kokoro token ids, and drops each character that is not in the vocabulary,
/// as kokoro-onnx does.
///
/// # Parameters
///
/// - `phonemes`: the phoneme text.
///
/// # Returns
///
/// The token ids, without the pads.
pub fn tokenize_phonemes(phonemes: &str) -> Vec<i64> {
    let vocabulary = vocabulary();
    phonemes
        .chars()
        .filter_map(|c| vocabulary.get(&c).copied())
        .collect()
}

/// Keeps only the characters that Kokoro knows.
///
/// # Parameters
///
/// - `phonemes`: the phoneme text.
///
/// # Returns
///
/// The text without unknown characters.
pub fn known_phonemes(phonemes: &str) -> String {
    let vocabulary = vocabulary();
    phonemes
        .chars()
        .filter(|c| vocabulary.contains_key(c))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_unknown_characters() {
        assert_eq!(tokenize_phonemes("a b#"), vec![43, 16, 44]);
        assert_eq!(known_phonemes("a_b"), "ab");
    }
}
