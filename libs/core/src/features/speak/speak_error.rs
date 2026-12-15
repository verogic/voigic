use crate::features::voice_blend::VoiceBlendError;

/// Why a block was not spoken.
#[derive(Debug, thiserror::Error)]
pub enum SpeakError {
    /// The text gave no phonemes: espeak-ng failed or the Japanese dictionary is missing.
    #[error("{0}")]
    Phonemes(String),
    /// The model did not load or run. The message comes from the ONNX Runtime client.
    #[error("{0}")]
    Model(String),
    /// The voices did not load or blend.
    #[error(transparent)]
    Voices(#[from] VoiceBlendError),
    /// The model file is not the one the recipe names.
    #[error("the model file is not the one the recipe names: the recipe has sha256 {expected}, the file has {actual}")]
    ModelMismatch {
        /// The sha256 of the recipe.
        expected: String,
        /// The sha256 of the file.
        actual: String,
    },
    /// The model file cannot be read to check it.
    #[error("cannot read the model file to check it: {0}")]
    ModelRead(std::io::Error),
    /// The text gave no phoneme that Kokoro knows.
    #[error("the text gave no phoneme that Kokoro knows")]
    NoPhonemes,
    /// The block is longer than the model takes at once.
    #[error("the block has {count} phonemes and Kokoro takes at most {max}: split the text into shorter blocks")]
    TooLong {
        /// The phoneme count.
        count: usize,
        /// The limit.
        max: usize,
    },
}
