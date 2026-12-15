use std::collections::HashSet;

use super::voice_recipe_contract::{
    VoiceRecipe, VoiceTransformers, KOKORO_ENGINE_ID, KOKORO_ENGINE_VERSION, VOICE_RECIPE_FORMAT,
    VOICE_RECIPE_FORMAT_V2,
};
use super::voice_recipe_error::VoiceRecipeError;

/// Checks the rules of `voigic.voice/1` and `voigic.voice/2` that the JSON shape cannot express.
///
/// # Parameters
///
/// - `recipe`: the parsed recipe.
///
/// # Errors
///
/// Returns [`VoiceRecipeError::Invalid`] with the first rule that the recipe breaks.
pub fn validate_voice_recipe(recipe: &VoiceRecipe) -> Result<(), VoiceRecipeError> {
    let invalid = |message: String| Err(VoiceRecipeError::Invalid(message));
    if recipe.format != VOICE_RECIPE_FORMAT && recipe.format != VOICE_RECIPE_FORMAT_V2 {
        return invalid(format!(
            "format must be {VOICE_RECIPE_FORMAT} or {VOICE_RECIPE_FORMAT_V2}, not {:?}",
            recipe.format
        ));
    }
    if recipe.format == VOICE_RECIPE_FORMAT && recipe.transformers.is_some() {
        return invalid(format!(
            "transformers need the format {VOICE_RECIPE_FORMAT_V2}"
        ));
    }
    if recipe.name.trim().is_empty() {
        return invalid("name must not be empty".into());
    }
    if recipe.engine.id != KOKORO_ENGINE_ID || recipe.engine.version != KOKORO_ENGINE_VERSION {
        return invalid(format!(
            "engine must be {KOKORO_ENGINE_ID} {KOKORO_ENGINE_VERSION}, not {} {}",
            recipe.engine.id, recipe.engine.version
        ));
    }
    let sha = &recipe.engine.model_sha256;
    if sha.len() != 64
        || !sha
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    {
        return invalid("engine.modelSha256 must be 64 lower-case hex digits".into());
    }
    if recipe.blend.is_empty() {
        return invalid("blend must name at least one voice".into());
    }
    let mut seen = HashSet::new();
    for entry in &recipe.blend {
        if entry.voice.trim().is_empty() {
            return invalid("a blend voice must have a name".into());
        }
        if !seen.insert(entry.voice.as_str()) {
            return invalid(format!("the voice {} is in the blend twice", entry.voice));
        }
        if !entry.weight.is_finite() || entry.weight <= 0.0 {
            return invalid(format!("the weight of {} must be more than 0", entry.voice));
        }
    }
    if !(0.5..=2.0).contains(&recipe.speed) {
        return invalid(format!(
            "speed must be from 0.5 to 2.0, not {}",
            recipe.speed
        ));
    }
    if recipe.pitch_semitones != 0.0 {
        return invalid("pitchSemitones must be 0: the pitch is in transformers".into());
    }
    match &recipe.transformers {
        Some(transformers) => validate_transformers(transformers),
        None => Ok(()),
    }
}

fn validate_transformers(t: &VoiceTransformers) -> Result<(), VoiceRecipeError> {
    let mut checks = vec![
        (
            "transformers.pitchSemitones",
            t.pitch_semitones,
            -12.0,
            12.0,
        ),
        (
            "transformers.formantSemitones",
            t.formant_semitones,
            -6.0,
            6.0,
        ),
        ("transformers.attack", t.attack, -100.0, 100.0),
        ("transformers.sustain", t.sustain, -100.0, 100.0),
        ("transformers.compression", t.compression, 0.0, 100.0),
    ];
    for gain in t.equaliser_db {
        checks.push(("transformers.equaliserDb", gain, -12.0, 12.0));
    }
    for (name, value, min, max) in checks {
        if !value.is_finite() || !(min..=max).contains(&value) {
            return Err(VoiceRecipeError::Invalid(format!(
                "{name} must be from {min} to {max}, not {value}"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::read_voice_recipe_use_case::parse_voice_recipe;

    const GOOD: &str = r#"{
      "format": "voigic.voice/1", "name": "narrator",
      "engine": { "id": "kokoro", "version": "1.0",
        "modelSha256": "7d5df8ecf7d4b1878015a32686053fd0eebe2bc377234608764cc0ef3636a6c5" },
      "blend": [ { "voice": "bf_emma", "weight": 0.8 }, { "voice": "af_heart", "weight": 0.2 } ],
      "language": "en-gb", "speed": 1.0, "pitchSemitones": 0 }"#;

    #[test]
    fn accepts_the_example_of_the_plan() {
        assert!(parse_voice_recipe(GOOD).is_ok());
    }

    #[test]
    fn refuses_each_broken_rule() {
        for (from, to) in [
            ("voigic.voice/1", "voigic.voice/3"),
            ("\"1.0\"", "\"1.1\""),
            ("7d5df8", "XYZ"),
            ("\"weight\": 0.2", "\"weight\": 0"),
            ("af_heart", "bf_emma"),
            ("\"speed\": 1.0", "\"speed\": 2.5"),
            ("\"pitchSemitones\": 0", "\"pitchSemitones\": 2"),
            ("\"en-gb\"", "\"fr-fr\""),
            ("\"speed\": 1.0,", "\"speed\": 1.0, \"transformers\": {},"),
        ] {
            assert!(
                parse_voice_recipe(&GOOD.replace(from, to)).is_err(),
                "{from} -> {to}"
            );
        }
    }

    #[test]
    fn accepts_transformers_in_version_2_only_within_their_ranges() {
        let v2 = GOOD.replace("voigic.voice/1", "voigic.voice/2").replace(
            "\"pitchSemitones\": 0",
            "\"transformers\": { \"pitchSemitones\": -3, \"formantSemitones\": 2, \"equaliserDb\": [3, 0, -2, 1, 0], \"attack\": 40, \"sustain\": -20, \"compression\": 50 }",
        );
        let recipe = parse_voice_recipe(&v2).expect("valid version 2");
        assert_eq!(recipe.transformers.unwrap().pitch_semitones, -3.0);
        for (from, to) in [
            ("-3", "-13"),
            ("\"formantSemitones\": 2", "\"formantSemitones\": 7"),
            ("[3,", "[13,"),
            ("\"attack\": 40", "\"attack\": 101"),
            ("\"compression\": 50", "\"compression\": -1"),
            ("\"compression\": 50", "\"echo\": 50"),
        ] {
            assert!(
                parse_voice_recipe(&v2.replace(from, to)).is_err(),
                "{from} -> {to}"
            );
        }
    }
}
