use std::path::{Path, PathBuf};

use crate::features::runtime_install::{managed_folder, managed_program};

use super::parler_error::ParlerError;
use super::parler_speaker_use_case::ParlerSpeakerFiles;

/// Finds the Parler-TTS model and the ONNX Runtime to run it with. The DirectML build of ONNX
/// Runtime comes first, because it runs the model on the graphics card; the plain build runs it
/// on the processor.
///
/// # Parameters
///
/// - `home`: the user's home folder, where voigic installs runtimes.
/// - `model_folder`: a model folder that the user named, which wins.
/// - `onnx_runtime`: an ONNX Runtime library that the user named, which wins.
///
/// # Returns
///
/// The files.
///
/// # Errors
///
/// Returns [`ParlerError::Missing`] when the model or ONNX Runtime is not found.
pub fn locate_parler(
    home: Option<&Path>,
    model_folder: Option<&Path>,
    onnx_runtime: Option<&Path>,
) -> Result<ParlerSpeakerFiles, ParlerError> {
    let folder: Option<PathBuf> = model_folder.map(Path::to_path_buf).or_else(|| {
        home.and_then(|h| managed_folder(h, "parler-tts"))
            .map(|(f, _)| f)
    });
    let runtime: Option<PathBuf> = onnx_runtime.map(Path::to_path_buf).or_else(|| {
        home.and_then(|h| {
            managed_program(h, "onnxruntime-directml").or_else(|| managed_program(h, "onnxruntime"))
        })
    });
    match (folder, runtime) {
        (Some(folder), Some(onnx_runtime)) if folder.join("manifest.json").is_file() => {
            Ok(ParlerSpeakerFiles {
                folder,
                onnx_runtime,
            })
        }
        _ => Err(ParlerError::Missing),
    }
}
