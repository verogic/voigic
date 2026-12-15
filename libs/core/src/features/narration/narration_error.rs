use thiserror::Error;

/// Why a narration failed.
#[derive(Debug, Error)]
pub enum NarrationError {
    /// The script holds no text to say.
    #[error("the script holds no text to say")]
    Empty,
    /// A sentence is too long for one run of the model, even when split at its commas.
    #[error("block {block}, sentence {sentence} is too long for the model: split it into shorter sentences")]
    SentenceTooLong {
        /// The block number, from 1.
        block: usize,
        /// The sentence number in the block, from 1.
        sentence: usize,
    },
    /// The pronunciation list is not valid.
    #[error("the pronunciation list is not valid: {0}")]
    Pronunciations(String),
    /// Speaking a sentence failed.
    #[error("block {block}, sentence {sentence}: {message}")]
    Speak {
        /// The block number, from 1.
        block: usize,
        /// The sentence number in the block, from 1.
        sentence: usize,
        /// What went wrong.
        message: String,
    },
    /// The caller stopped the narration.
    #[error("the narration was stopped")]
    Cancelled,
}
