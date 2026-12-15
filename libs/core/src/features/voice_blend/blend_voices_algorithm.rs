use crate::features::voice_recipe::{normalise_blend, VoiceRecipe};

use super::voice_blend_error::VoiceBlendError;
use super::voice_pack_repository::VoicePack;
use super::voice_table_model::VoiceTable;

/// Blends voice tables: `t0 * w0 + t1 * w1 + ...`, value by value in `f32`, left to right, as
/// numpy computes `a * 0.8 + b * 0.2` on `float32` arrays.
///
/// # Parameters
///
/// - `parts`: each table with its weight. All tables must have the same number of rows.
///
/// # Returns
///
/// The blended table, or `None` when `parts` is empty or the tables differ in size.
pub fn blend_voices(parts: &[(&VoiceTable, f32)]) -> Option<VoiceTable> {
    let (first, first_weight) = parts.first()?;
    let mut sum: Vec<f32> = first.values().iter().map(|v| v * first_weight).collect();
    for (table, weight) in &parts[1..] {
        if table.values().len() != sum.len() {
            return None;
        }
        for (acc, value) in sum.iter_mut().zip(table.values()) {
            *acc += value * weight;
        }
    }
    VoiceTable::from_values(sum)
}

/// Blends the voices that a recipe names, with its weights normalised to a sum of 1.
///
/// # Parameters
///
/// - `pack`: the voice file.
/// - `recipe`: a valid recipe.
///
/// # Returns
///
/// The blended voice table.
///
/// # Errors
///
/// Returns [`VoiceBlendError`] when a voice is missing or the tables differ in size.
pub fn blend_recipe(pack: &VoicePack, recipe: &VoiceRecipe) -> Result<VoiceTable, VoiceBlendError> {
    let weights = normalise_blend(&recipe.blend);
    let parts = weights
        .iter()
        .map(|(voice, weight)| Ok((pack.voice(voice)?, *weight)))
        .collect::<Result<Vec<_>, VoiceBlendError>>()?;
    blend_voices(&parts).ok_or_else(|| VoiceBlendError::Shape {
        voice: weights
            .iter()
            .map(|(v, _)| v.as_str())
            .collect::<Vec<_>>()
            .join(" + "),
        message: "the voice tables differ in size".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::voice_table_model::STYLE_WIDTH;
    use super::*;

    #[test]
    fn sums_the_weighted_tables() {
        let a = VoiceTable::from_values(vec![1.0; STYLE_WIDTH]).unwrap();
        let b = VoiceTable::from_values(vec![3.0; STYLE_WIDTH]).unwrap();
        let blended = blend_voices(&[(&a, 0.75), (&b, 0.25)]).unwrap();
        assert!(blended.values().iter().all(|v| *v == 1.5));
    }
}
