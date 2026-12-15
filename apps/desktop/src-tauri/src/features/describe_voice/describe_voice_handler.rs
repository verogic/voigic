use serde_json::Value;

use crate::integrations::ollama::{chat_json, model_names, OllamaError};

/// The models that Ollama has on this computer.
///
/// # Returns
///
/// The model names; an empty list when Ollama does not run.
///
/// # Errors
///
/// Returns a message when Ollama runs but fails.
#[tauri::command]
pub async fn ollama_models() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(|| match model_names() {
        Ok(names) => Ok(names),
        Err(OllamaError::NotRunning) => Ok(Vec::new()),
        Err(error) => Err(error.to_string()),
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Asks a local model for voice settings in the shape of `schema`. The window writes the
/// instructions and checks the answer; this command only carries them to Ollama.
///
/// # Parameters
///
/// - `model`: the Ollama model.
/// - `system`: the instructions.
/// - `question`: the description and the current settings.
/// - `schema`: the JSON schema of the answer.
///
/// # Returns
///
/// The model's answer.
///
/// # Errors
///
/// Returns a message when Ollama does not run, fails, or does not answer in JSON.
#[tauri::command]
pub async fn describe_voice(
    model: String,
    system: String,
    question: String,
    schema: Value,
) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        chat_json(&model, &system, &question, &schema).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}
