use std::time::Instant;

use serde_json::{json, Value};
use tauri::ipc::Response;
use tauri::{AppHandle, Manager};
use voigic_core::features::export::wav_bytes;
use voigic_core::features::parler_speech::parler_model_sha256;
use voigic_core::features::voice_recipe::{
    read_voice_recipe, validate_voice_recipe, VoiceRecipe, KOKORO_ENGINE_ID, KOKORO_ENGINE_VERSION,
    PARLER_ENGINE_ID, PARLER_ENGINE_VERSION, PARLER_SPEAKERS,
};

use crate::features::engine::{parler_files, Engine};

/// Tells whether Parler-TTS is installed, without loading it.
///
/// # Returns
///
/// `{ installed: false }`, or `{ installed: true, engine, version, modelSha256, speakers,
/// gpu }`, where `gpu` says whether the DirectML build of ONNX Runtime is installed.
#[tauri::command]
pub fn parler_info() -> Value {
    let Ok(files) = parler_files() else {
        return json!({ "installed": false });
    };
    let Ok(sha) = parler_model_sha256(&files.folder) else {
        return json!({ "installed": false });
    };
    json!({
        "installed": true,
        "engine": PARLER_ENGINE_ID,
        "version": PARLER_ENGINE_VERSION,
        "modelSha256": sha,
        "speakers": PARLER_SPEAKERS.to_vec(),
        "gpu": files.onnx_runtime.to_string_lossy().contains("onnxruntime-directml"),
    })
}

/// Opens the engine when needed and describes it.
///
/// # Returns
///
/// `{ engine, version, modelSha256, voices, readyMs }`. `voices` holds the voice names of the
/// voices file, sorted.
///
/// # Errors
///
/// Returns a message when a runtime is missing or the model does not load.
#[tauri::command]
pub async fn engine_info(app: AppHandle) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let started = Instant::now();
        app.state::<Engine>().with_speaker(|speaker| {
            let mut voices: Vec<&str> = speaker.voices().names().collect();
            voices.sort_unstable();
            Ok(json!({
                "engine": KOKORO_ENGINE_ID,
                "version": KOKORO_ENGINE_VERSION,
                "modelSha256": speaker.model_sha256(),
                "voices": voices,
                "readyMs": started.elapsed().as_millis(),
            }))
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Speaks a text with a recipe.
///
/// # Parameters
///
/// - `recipe`: the voice recipe.
/// - `text`: the text, at most one block (510 phonemes).
///
/// # Returns
///
/// A 16-bit PCM WAV file, as raw bytes.
///
/// # Errors
///
/// Returns a message when the recipe is not valid, a runtime is missing or the model fails.
#[tauri::command]
pub async fn speak_text(
    app: AppHandle,
    recipe: VoiceRecipe,
    text: String,
) -> Result<Response, String> {
    validate_voice_recipe(&recipe).map_err(|error| error.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        if recipe.engine.id == PARLER_ENGINE_ID {
            return app.state::<Engine>().with_parler(|speaker| {
                let speech = speaker
                    .speak_recipes(&[(text, recipe)], &mut |_| {})
                    .map_err(|error| error.to_string())?;
                let speech = speech.first().ok_or("Parler-TTS gave no speech")?;
                Ok(Response::new(wav_bytes(
                    &speech.samples,
                    speech.sample_rate,
                )))
            });
        }
        app.state::<Engine>().with_speaker(|speaker| {
            let speech = speaker
                .speak(&text, &recipe)
                .map_err(|error| error.to_string())?;
            Ok(Response::new(wav_bytes(
                &speech.samples,
                speech.sample_rate,
            )))
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Reads a voice recipe file.
///
/// # Parameters
///
/// - `path`: the file, which the user picked or dropped.
///
/// # Returns
///
/// The recipe.
///
/// # Errors
///
/// Returns a message when the file cannot be read or is not a valid recipe.
#[tauri::command]
pub fn read_recipe_file(path: String) -> Result<VoiceRecipe, String> {
    read_voice_recipe(std::path::Path::new(&path)).map_err(|error| error.to_string())
}

/// Writes a voice recipe file, as indented JSON.
///
/// # Parameters
///
/// - `path`: the file, which the user picked in the save dialog.
/// - `recipe`: the recipe.
///
/// # Errors
///
/// Returns a message when the recipe is not valid or the file cannot be written.
#[tauri::command]
pub fn write_recipe_file(path: String, recipe: VoiceRecipe) -> Result<(), String> {
    validate_voice_recipe(&recipe).map_err(|error| error.to_string())?;
    let text = serde_json::to_string_pretty(&recipe).map_err(|error| error.to_string())?;
    std::fs::write(&path, format!("{text}\n"))
        .map_err(|error| format!("cannot write {path}: {error}"))
}
