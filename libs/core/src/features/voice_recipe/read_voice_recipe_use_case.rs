use std::path::Path;

use super::voice_recipe_contract::VoiceRecipe;
use super::voice_recipe_error::VoiceRecipeError;
use super::voice_recipe_validator::validate_voice_recipe;

/// Reads and validates a voice recipe file.
///
/// # Parameters
///
/// - `path`: the recipe file.
///
/// # Errors
///
/// Returns [`VoiceRecipeError`] when the file cannot be read, is not JSON of the format, or
/// breaks a rule.
pub fn read_voice_recipe(path: &Path) -> Result<VoiceRecipe, VoiceRecipeError> {
    let text = std::fs::read_to_string(path).map_err(|source| VoiceRecipeError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    parse_voice_recipe(&text)
}

/// Parses and validates the JSON text of a voice recipe.
///
/// # Parameters
///
/// - `text`: the JSON text.
///
/// # Errors
///
/// Returns [`VoiceRecipeError`] when the text is not JSON of the format or breaks a rule.
pub fn parse_voice_recipe(text: &str) -> Result<VoiceRecipe, VoiceRecipeError> {
    let recipe: VoiceRecipe = serde_json::from_str(text)?;
    validate_voice_recipe(&recipe)?;
    Ok(recipe)
}
