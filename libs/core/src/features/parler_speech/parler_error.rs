/// Why Parler-TTS did not speak.
#[derive(Debug, thiserror::Error)]
pub enum ParlerError {
    /// A model file or ONNX Runtime does not load or run.
    #[error("Parler-TTS: {0}")]
    Model(String),
    /// The tokenizer does not load or encode.
    #[error("Parler-TTS: {0}")]
    Tokenizer(String),
    /// The model files are not installed.
    #[error("the Parler-TTS model is not installed: install it with `voigic install parler-tts` or from the voice designer")]
    Missing,
}
