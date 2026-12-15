use std::path::PathBuf;

/// The arguments of `voigic doctor`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DoctorArguments {
    /// The folder with the model and the voices, if named.
    pub model: Option<PathBuf>,
    /// The ONNX Runtime library file, if named.
    pub onnx_runtime: Option<PathBuf>,
    /// The espeak-ng program, if named.
    pub espeak_ng: Option<PathBuf>,
    /// True to also speak the test sentence (the device check).
    pub speak: bool,
    /// True to answer with one JSON object.
    pub json: bool,
}
