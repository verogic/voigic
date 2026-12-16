use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ort::environment::Environment;

use super::onnx_runtime_error::OnnxRuntimeError;

/// The one ONNX Runtime environment of this process, and the library it came from. `ort` allows
/// one environment per process, and never a second one, even after the first is dropped. So the
/// environment stays here for the life of the process, and Kokoro and Parler-TTS share it.
static ENVIRONMENT: Mutex<Option<(PathBuf, Environment)>> = Mutex::new(None);

/// Gives the process's ONNX Runtime environment, and loads the library first on the first call.
///
/// # Parameters
///
/// - `onnx_runtime`: the ONNX Runtime library file.
///
/// # Returns
///
/// The shared environment.
///
/// # Errors
///
/// Returns [`OnnxRuntimeError::Load`] when the library does not load, or when this process
/// already loaded a different ONNX Runtime library (a restart of voigic is then necessary).
pub fn shared_environment(onnx_runtime: &Path) -> Result<Environment, OnnxRuntimeError> {
    let load_error = |message: String| OnnxRuntimeError::Load {
        what: "ONNX Runtime",
        path: onnx_runtime.to_path_buf(),
        message,
    };
    let mut guard = ENVIRONMENT
        .lock()
        .map_err(|_| load_error("an earlier load failed; restart voigic".to_string()))?;
    if let Some((loaded, environment)) = guard.as_ref() {
        if loaded != onnx_runtime {
            return Err(load_error(format!(
                "voigic already uses ONNX Runtime from {}; restart voigic to use the new one",
                loaded.display()
            )));
        }
        return Ok(environment.clone());
    }
    preload_directml(onnx_runtime);
    let environment = ort::init_from(onnx_runtime)
        .map_err(|e| load_error(e.to_string()))?
        .build()
        .map_err(|e| load_error(e.to_string()))?;
    *guard = Some((onnx_runtime.to_path_buf(), environment.clone()));
    Ok(environment)
}

/// Loads the DirectML.dll that came with the DirectML build of ONNX Runtime, before ONNX Runtime
/// itself, so that Windows does not pick the older copy in System32.
#[cfg(windows)]
fn preload_directml(onnx_runtime: &Path) {
    // Beside ONNX Runtime, or where `voigic install onnxruntime-directml` puts it: the NuGet
    // packages hold onnxruntime.dll in runtimes/win-x64/native and DirectML.dll in bin/x64-win.
    let found = onnx_runtime.ancestors().skip(1).take(4).find_map(|folder| {
        [
            folder.join("DirectML.dll"),
            folder.join("bin/x64-win/DirectML.dll"),
        ]
        .into_iter()
        .find(|path| path.is_file())
    });
    if let Some(directml) = found {
        // SAFETY: DirectML.dll is a plain library with no start-up code that depends on us.
        if let Ok(library) = unsafe { libloading::Library::new(&directml) } {
            std::mem::forget(library);
        }
    }
}

#[cfg(not(windows))]
fn preload_directml(_onnx_runtime: &Path) {}
