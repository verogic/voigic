use std::path::PathBuf;

/// The arguments of `voigic narrate`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NarrateArguments {
    /// The voice recipe file.
    pub recipe: PathBuf,
    /// The script: a `.txt` or `.md` file.
    pub script: PathBuf,
    /// The output files without an extension: `<out>.wav`, `<out>.vtt` and the others.
    pub out: PathBuf,
    /// The pronunciation list file, if named.
    pub pronunciations: Option<PathBuf>,
    /// True to write `<out>.mp3` as well, with FFmpeg.
    pub mp3: bool,
    /// The FFmpeg program, if named.
    pub ffmpeg: Option<PathBuf>,
    /// The folder with `kokoro-v1.0.onnx` and `voices-v1.0.bin`, if named.
    pub model: Option<PathBuf>,
    /// The ONNX Runtime library file, if named.
    pub onnx_runtime: Option<PathBuf>,
    /// The espeak-ng program, if named.
    pub espeak_ng: Option<PathBuf>,
    /// True to answer with JSON lines.
    pub json: bool,
}
