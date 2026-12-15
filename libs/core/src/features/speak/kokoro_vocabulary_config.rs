use std::collections::HashMap;
use std::sync::OnceLock;

/// The vocabulary of Kokoro v1.0: each phoneme character and its token id. It is the `vocab` of
/// the model's `config.json`, as kokoro-onnx ships it.
const VOCABULARY_JSON: &str = include_str!("kokoro_vocabulary.json");

/// The vocabulary, read once.
///
/// # Returns
///
/// The token id of each phoneme character.
///
/// # Panics
///
/// Panics when the embedded vocabulary is not a JSON map of one character to an id, which a
/// unit test rules out.
pub fn vocabulary() -> &'static HashMap<char, i64> {
    static VOCABULARY: OnceLock<HashMap<char, i64>> = OnceLock::new();
    VOCABULARY.get_or_init(|| {
        let raw: HashMap<String, i64> =
            serde_json::from_str(VOCABULARY_JSON).expect("the Kokoro vocabulary is valid JSON");
        raw.into_iter()
            .map(|(key, id)| {
                let mut chars = key.chars();
                let only = chars.next().filter(|_| chars.next().is_none());
                (
                    only.expect("each Kokoro vocabulary key is one character"),
                    id,
                )
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_the_114_phonemes_of_kokoro() {
        assert_eq!(vocabulary().len(), 114);
        assert_eq!(vocabulary()[&' '], 16);
    }
}
