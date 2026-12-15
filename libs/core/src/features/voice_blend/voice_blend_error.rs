use std::path::PathBuf;

/// Why the voices cannot be read or blended.
#[derive(Debug, thiserror::Error)]
pub enum VoiceBlendError {
    /// The voice file cannot be read.
    #[error("cannot read the voice file {path}: {message}")]
    Read {
        /// The voice file.
        path: PathBuf,
        /// The cause.
        message: String,
    },
    /// A voice table is not the shape Kokoro uses.
    #[error("the voice {voice} is not a Kokoro voice table: {message}")]
    Shape {
        /// The voice name.
        voice: String,
        /// What is wrong.
        message: String,
    },
    /// The recipe names a voice that the voice file does not have.
    #[error("the voice file has no voice {0}")]
    UnknownVoice(String),
}
