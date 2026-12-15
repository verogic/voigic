use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::Engine as _;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State};
use voigic_core::features::doctor::{check_speaker, locate_runtimes, RuntimeOverrides};
use voigic_core::features::export::wav_bytes;
use voigic_core::features::runtime_install::{
    home_folder, install_runtime as install, installable_runtimes, managed_program, plan_install,
    this_platform, Consent, InstallSource,
};

use crate::features::engine::Engine;

/// The event that carries the progress of an installation.
const INSTALL_PROGRESS: &str = "install-progress";

/// The shortest time between two progress events of the same step.
const PROGRESS_GAP: Duration = Duration::from_millis(100);

/// Whether the user asked to stop the running installation.
#[derive(Default)]
pub struct InstallState {
    stop: AtomicBool,
}

fn home() -> Result<PathBuf, String> {
    home_folder().ok_or_else(|| "no home folder (USERPROFILE or HOME)".to_string())
}

/// What voigic found, and the install plan of each runtime, for the first-start wizard.
///
/// # Returns
///
/// `{ ready, missing, runtimes, plans }`, where `plans` holds one plan for each runtime.
///
/// # Errors
///
/// Returns a message when there is no home folder or a runtime has no download here.
#[tauri::command]
pub async fn runtime_report() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let home = home()?;
        let located = locate_runtimes(Some(&home), &RuntimeOverrides::default());
        let mut value = located.report.to_value();
        let plans = installable_runtimes()
            .iter()
            .map(|runtime| {
                plan_install(runtime, &this_platform(), &home).map(|plan| plan.to_value())
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        value["plans"] = json!(plans);
        Ok(value)
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Whether an optional runtime, such as the Japanese dictionary, is installed, and its plan.
///
/// # Parameters
///
/// - `runtime`: the runtime, for example `japanese-dictionary`.
///
/// # Returns
///
/// `{ installed, plan }`.
///
/// # Errors
///
/// Returns a message when there is no home folder or voigic cannot install the runtime here.
#[tauri::command]
pub async fn optional_runtime(runtime: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let home = home()?;
        let plan = plan_install(&runtime, &this_platform(), &home).map_err(|e| e.to_string())?;
        Ok(json!({
            "installed": managed_program(&home, &runtime).is_some(),
            "plan": plan.to_value(),
        }))
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Installs one runtime. The user's click on "Install for me" or "Use these files" is the
/// consent: the window shows the plan (address, size, licence, folder) next to that button.
///
/// # Parameters
///
/// - `runtime`: `kokoro`, `onnxruntime` or `espeak-ng`.
/// - `from`: a folder that holds the files already, or `None` to download them.
///
/// # Returns
///
/// The installed main file.
///
/// # Errors
///
/// Returns the reason as a message: a file that is not the pinned one, a stop, or a failed step.
#[tauri::command]
pub async fn install_runtime(
    app: AppHandle,
    runtime: String,
    from: Option<String>,
) -> Result<String, String> {
    app.state::<InstallState>()
        .stop
        .store(false, Ordering::SeqCst);
    let worker = app.clone();
    let program = tauri::async_runtime::spawn_blocking(move || {
        let plan = plan_install(&runtime, &this_platform(), &home()?).map_err(|e| e.to_string())?;
        let consent = Consent {
            agreed: true,
            accepted_licence: None,
        };
        let source = from
            .map(PathBuf::from)
            .map_or(InstallSource::Download, InstallSource::LocalFolder);
        let last = Mutex::new((Instant::now() - PROGRESS_GAP, String::new()));
        install(&plan, &consent, &source, &|progress| {
            let key = format!("{}:{}", progress.file_number, progress.step.name());
            if let Ok(mut last) = last.lock() {
                if last.1 != key || last.0.elapsed() >= PROGRESS_GAP {
                    *last = (Instant::now(), key);
                    let mut value = progress.to_value();
                    value["runtime"] = json!(runtime);
                    let _ = worker.emit(INSTALL_PROGRESS, value);
                }
            }
            !worker.state::<InstallState>().stop.load(Ordering::SeqCst)
        })
        .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())??;
    app.state::<Engine>().reset();
    Ok(program.display().to_string())
}

/// Asks the running installation to stop. It stops at its next progress step and leaves
/// nothing behind.
#[tauri::command]
pub fn cancel_install(state: State<'_, InstallState>) {
    state.stop.store(true, Ordering::SeqCst);
}

/// Runs the device check: speaks the test sentence with the window's engine and checks that the
/// audio is not silent.
///
/// # Returns
///
/// The check as JSON, with the audio as a base64 WAV in `wav`, so that the window plays it.
///
/// # Errors
///
/// Returns a message when a runtime is missing or the model fails.
#[tauri::command]
pub async fn check_device(app: AppHandle) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let started = Instant::now();
        app.state::<Engine>().with_speaker(|speaker| {
            let (check, speech) = check_speaker(speaker).map_err(|error| error.to_string())?;
            let mut value = check.to_value();
            value["firstSoundMs"] = json!(started.elapsed().as_millis());
            value["wav"] = json!(base64::engine::general_purpose::STANDARD
                .encode(wav_bytes(&speech.samples, speech.sample_rate)));
            Ok(value)
        })
    })
    .await
    .map_err(|error| error.to_string())?
}
