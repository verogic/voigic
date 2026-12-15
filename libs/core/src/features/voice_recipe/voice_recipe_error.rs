use std::path::PathBuf;

/// Why a voice recipe cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum VoiceRecipeError {
    /// The file cannot be read.
    #[error("cannot read the voice recipe {path}: {source}")]
    Read {
        /// The recipe file.
        path: PathBuf,
        /// The cause.
        source: std::io::Error,
    },
    /// The file is not a recipe in JSON.
    #[error("the voice recipe is not valid JSON for {format}: {0}", format = super::VOICE_RECIPE_FORMAT)]
    Parse(#[from] serde_json::Error),
    /// The recipe breaks a rule of the format.
    #[error("the voice recipe is not valid: {0}")]
    Invalid(String),
}
