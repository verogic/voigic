use std::path::PathBuf;

/// The arguments of `voigic speak`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpeakArguments {
    /// The voice recipe file.
    pub recipe: PathBuf,
    /// The text, or `-` to read it from standard input. Empty with `--jobs`.
    pub text: String,
    /// A batch file of `{ text, file, speed }` jobs, or `-` for standard input.
    pub jobs: Option<String>,
    /// The WAV file to write.
    pub out: PathBuf,
    /// The folder with `kokoro-v1.0.onnx` and `voices-v1.0.bin`, if named.
    pub model: Option<PathBuf>,
    /// The ONNX Runtime library file, if named.
    pub onnx_runtime: Option<PathBuf>,
    /// The espeak-ng program, if named.
    pub espeak_ng: Option<PathBuf>,
    /// True to answer with one JSON object.
    pub json: bool,
}
