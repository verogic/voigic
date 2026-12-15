use thiserror::Error;

/// Why Japanese text could not become phonemes.
#[derive(Debug, Error)]
pub enum JapaneseError {
    /// The Japanese dictionary is not installed.
    #[error("Japanese needs the Japanese dictionary: install it with `voigic install japanese-dictionary` or from the voice designer")]
    DictionaryMissing,
    /// The dictionary files cannot be read.
    #[error("the Japanese dictionary cannot be read: {0}")]
    DictionaryUnreadable(String),
}
