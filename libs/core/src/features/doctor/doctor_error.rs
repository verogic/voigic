use thiserror::Error;

/// Why voigic cannot speak on this computer yet.
#[derive(Debug, Error)]
pub enum DoctorError {
    /// Some runtimes are missing.
    #[error("voigic needs {}: install with `voigic install <name> --yes`, or run `voigic doctor`", .0.join(", "))]
    Missing(Vec<String>),
    /// The model or the test sentence failed.
    #[error("{0}")]
    Speak(String),
}
