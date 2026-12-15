use std::path::PathBuf;

/// Why the model cannot load or run.
#[derive(Debug, thiserror::Error)]
pub enum OnnxRuntimeError {
    /// No ONNX Runtime library was found.
    #[error("ONNX Runtime was not found: name its library file with --onnxruntime or {env}, or put it beside the voigic program", env = super::ONNX_RUNTIME_ENV)]
    NotFound,
    /// The library or the model did not load.
    #[error("cannot load {what} {path}: {message}")]
    Load {
        /// `ONNX Runtime` or `the model`.
        what: &'static str,
        /// The file.
        path: PathBuf,
        /// The cause.
        message: String,
    },
    /// The model ran and failed, or gave no audio.
    #[error("the model failed: {0}")]
    Run(String),
}
