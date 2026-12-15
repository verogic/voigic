use std::path::{Path, PathBuf};

use ort::session::Session;
use ort::value::Tensor;

use super::onnx_runtime_error::OnnxRuntimeError;

/// The environment variable that names the ONNX Runtime library file, as the `ort` crate uses it.
pub const ONNX_RUNTIME_ENV: &str = "ORT_DYLIB_PATH";

/// Finds the ONNX Runtime library: the given file, then [`ONNX_RUNTIME_ENV`], then the folder of
/// the running program.
///
/// # Parameters
///
/// - `explicit`: a file that the user named, if any.
///
/// # Returns
///
/// The library file.
///
/// # Errors
///
/// Returns [`OnnxRuntimeError::NotFound`] when no file exists.
pub fn find_onnx_runtime(explicit: Option<&Path>) -> Result<PathBuf, OnnxRuntimeError> {
    let name = if cfg!(windows) {
        "onnxruntime.dll"
    } else if cfg!(target_os = "macos") {
        "libonnxruntime.dylib"
    } else {
        "libonnxruntime.so"
    };
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join(name)));
    explicit
        .map(Path::to_path_buf)
        .into_iter()
        .chain(std::env::var_os(ONNX_RUNTIME_ENV).map(PathBuf::from))
        .chain(beside)
        .find(|candidate| candidate.is_file())
        .ok_or(OnnxRuntimeError::NotFound)
}

/// The Kokoro v1.0 model, loaded into ONNX Runtime.
pub struct KokoroModel {
    session: Session,
}

impl KokoroModel {
    /// Loads ONNX Runtime from its library file, then the model.
    ///
    /// # Parameters
    ///
    /// - `onnx_runtime`: the ONNX Runtime library file.
    /// - `model`: the model file (`kokoro-v1.0.onnx`).
    ///
    /// # Returns
    ///
    /// The loaded model.
    ///
    /// # Errors
    ///
    /// Returns [`OnnxRuntimeError::Load`] when the library or the model does not load.
    pub fn load(onnx_runtime: &Path, model: &Path) -> Result<Self, OnnxRuntimeError> {
        let load_error = |what, path: &Path, message: String| OnnxRuntimeError::Load {
            what,
            path: path.to_path_buf(),
            message,
        };
        let environment = ort::init_from(onnx_runtime)
            .map_err(|e| load_error("ONNX Runtime", onnx_runtime, e.to_string()))?
            .build()
            .map_err(|e| load_error("ONNX Runtime", onnx_runtime, e.to_string()))?;
        let session = Session::builder(&environment)
            .and_then(|mut builder| builder.commit_from_file(model))
            .map_err(|e| load_error("the model", model, e.to_string()))?;
        Ok(Self { session })
    }

    /// Runs the model once: the tokens between two pads, one style vector and the speed.
    ///
    /// # Parameters
    ///
    /// - `tokens`: the token ids, without the pads.
    /// - `style`: the style vector (256 values).
    /// - `speed`: the speed, from 0.5 to 2.0.
    ///
    /// # Returns
    ///
    /// The audio: mono `f32` samples at 24 kHz.
    ///
    /// # Errors
    ///
    /// Returns [`OnnxRuntimeError::Run`] when the model fails.
    pub fn infer(
        &mut self,
        tokens: &[i64],
        style: &[f32],
        speed: f32,
    ) -> Result<Vec<f32>, OnnxRuntimeError> {
        let run_error = |e: ort::Error| OnnxRuntimeError::Run(e.to_string());
        let mut padded = Vec::with_capacity(tokens.len() + 2);
        padded.push(0);
        padded.extend_from_slice(tokens);
        padded.push(0);
        let token_count = padded.len();
        let inputs = ort::inputs![
            "tokens" => Tensor::from_array(([1, token_count], padded)).map_err(run_error)?,
            "style" => Tensor::from_array(([1, style.len()], style.to_vec())).map_err(run_error)?,
            "speed" => Tensor::from_array(([1], vec![speed])).map_err(run_error)?,
        ];
        let outputs = self.session.run(inputs).map_err(run_error)?;
        let (_, audio) = outputs["audio"]
            .try_extract_tensor::<f32>()
            .map_err(run_error)?;
        Ok(audio.to_vec())
    }
}
