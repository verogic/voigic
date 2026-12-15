use std::collections::HashSet;

use super::voice_recipe_contract::{
    Language, Melody, MelodySource, VoiceRecipe, VoiceTransformers, KOKORO_ENGINE_ID,
    KOKORO_ENGINE_VERSION, PARLER_ENGINE_ID, PARLER_ENGINE_VERSION, PARLER_SPEAKERS,
    VOICE_RECIPE_FORMAT, VOICE_RECIPE_FORMAT_V2, VOICE_RECIPE_FORMAT_V3,
};
use super::voice_recipe_error::VoiceRecipeError;

/// Checks the rules of `voigic.voice/1`, `/2` and `/3` that the JSON shape cannot express.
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
    if recipe.name.trim().is_empty() {
        return invalid("name must not be empty".into());
    }
    let sha = &recipe.engine.model_sha256;
    if sha.len() != 64
        || !sha
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    {
        return invalid("engine.modelSha256 must be 64 lower-case hex digits".into());
    }
    if recipe.engine.id == PARLER_ENGINE_ID {
        validate_parler(recipe)?;
    } else {
        validate_kokoro(recipe)?;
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

/// The rules of a Kokoro recipe: version 1 or 2, a blend and no Parler-TTS voice.
fn validate_kokoro(recipe: &VoiceRecipe) -> Result<(), VoiceRecipeError> {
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
    if recipe.engine.id != KOKORO_ENGINE_ID || recipe.engine.version != KOKORO_ENGINE_VERSION {
        return invalid(format!(
            "engine must be {KOKORO_ENGINE_ID} {KOKORO_ENGINE_VERSION} or {PARLER_ENGINE_ID} {PARLER_ENGINE_VERSION}, not {} {}",
            recipe.engine.id, recipe.engine.version
        ));
    }
    if recipe.parler.is_some() {
        return invalid(format!("parler needs the engine {PARLER_ENGINE_ID}"));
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
    Ok(())
}

/// The rules of a Parler-TTS recipe: version 3, English, no blend and a voice whose steps are
/// from -3 to 3.
fn validate_parler(recipe: &VoiceRecipe) -> Result<(), VoiceRecipeError> {
    let invalid = |message: String| Err(VoiceRecipeError::Invalid(message));
    if recipe.format != VOICE_RECIPE_FORMAT_V3 {
        return invalid(format!(
            "the engine {PARLER_ENGINE_ID} needs the format {VOICE_RECIPE_FORMAT_V3}"
        ));
    }
    if recipe.engine.version != PARLER_ENGINE_VERSION {
        return invalid(format!(
            "the {PARLER_ENGINE_ID} version must be {PARLER_ENGINE_VERSION}, not {}",
            recipe.engine.version
        ));
    }
    if !recipe.blend.is_empty() {
        return invalid(format!("the engine {PARLER_ENGINE_ID} has no blend"));
    }
    if !matches!(
        recipe.language,
        Language::BritishEnglish | Language::AmericanEnglish
    ) {
        return invalid(format!("the engine {PARLER_ENGINE_ID} speaks only English"));
    }
    let Some(voice) = &recipe.parler else {
        return invalid(format!("the engine {PARLER_ENGINE_ID} needs parler"));
    };
    if let Some(speaker) = &voice.speaker {
        if !PARLER_SPEAKERS.contains(&speaker.as_str()) {
            return invalid(format!("parler.speaker {speaker:?} is not a known speaker"));
        }
    }
    for (name, step) in [
        ("pitch", voice.pitch),
        ("rate", voice.rate),
        ("expressiveness", voice.expressiveness),
        ("reverberation", voice.reverberation),
        ("clarity", voice.clarity),
    ] {
        if !(-3..=3).contains(&step) {
            return invalid(format!("parler.{name} must be from -3 to 3, not {step}"));
        }
    }
    Ok(())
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
    if let Some(melody) = &t.melody {
        checks.extend(melody_checks(melody)?);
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

/// The range checks of a melody, after the fields that its source needs.
fn melody_checks(melody: &Melody) -> Result<Vec<(&'static str, f64, f64, f64)>, VoiceRecipeError> {
    let need =
        |name: &str| VoiceRecipeError::Invalid(format!("transformers.melody.{name} is missing"));
    let mut checks = vec![
        ("transformers.melody.amount", melody.amount, 0.0, 100.0),
        ("transformers.melody.glideMs", melody.glide_ms, 0.0, 200.0),
    ];
    match melody.source {
        MelodySource::Notes => {
            melody.seed.ok_or_else(|| need("seed"))?;
            melody.scale.ok_or_else(|| need("scale"))?;
            let range = melody
                .range_semitones
                .ok_or_else(|| need("rangeSemitones"))?;
            let rate = melody
                .notes_per_second
                .ok_or_else(|| need("notesPerSecond"))?;
            checks.push(("transformers.melody.rangeSemitones", range, 1.0, 24.0));
            checks.push(("transformers.melody.notesPerSecond", rate, 0.5, 12.0));
        }
        MelodySource::Voice => {
            let voice = melody.voice.as_deref().ok_or_else(|| need("voice"))?;
            if voice.trim().is_empty() {
                return Err(need("voice"));
            }
            let depth = melody.depth.ok_or_else(|| need("depth"))?;
            checks.push(("transformers.melody.depth", depth, 0.0, 300.0));
        }
    }
    Ok(checks)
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

    const PARLER: &str = r#"{
      "format": "voigic.voice/3", "name": "storyteller",
      "engine": { "id": "parler-tts", "version": "mini-1",
        "modelSha256": "7d5df8ecf7d4b1878015a32686053fd0eebe2bc377234608764cc0ef3636a6c5" },
      "language": "en-us", "speed": 1.0,
      "parler": { "speaker": "Jon", "pitch": 0, "rate": 1, "expressiveness": -1,
        "reverberation": 3, "clarity": 3, "seed": 7 } }"#;

    #[test]
    fn accepts_a_parler_voice_and_refuses_its_broken_rules() {
        assert!(parse_voice_recipe(PARLER).is_ok());
        for (from, to) in [
            ("voigic.voice/3", "voigic.voice/2"),
            ("\"mini-1\"", "\"large-1\""),
            ("\"Jon\"", "\"Nobody\""),
            ("\"rate\": 1", "\"rate\": 4"),
            ("\"en-us\"", "\"fr-fr\""),
            (
                "\"speed\": 1.0,",
                "\"speed\": 1.0, \"blend\": [ { \"voice\": \"bf_emma\", \"weight\": 1 } ],",
            ),
        ] {
            assert!(
                parse_voice_recipe(&PARLER.replace(from, to)).is_err(),
                "{from} -> {to}"
            );
        }
        let without_voice = PARLER
            .split(",\n      \"parler\"")
            .next()
            .unwrap()
            .to_owned()
            + " }";
        assert!(parse_voice_recipe(&without_voice).is_err());
        let kokoro_with_parler = GOOD.replace("\"speed\": 1.0,", "\"speed\": 1.0, \"parler\": { \"pitch\": 0, \"rate\": 0, \"expressiveness\": 0, \"reverberation\": 0, \"clarity\": 0, \"seed\": 1 },");
        assert!(parse_voice_recipe(&kokoro_with_parler).is_err());
    }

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
            ("\"en-gb\"", "\"de-de\""),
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

    #[test]
    fn accepts_a_melody_with_the_fields_of_its_source() {
        let with = |melody: &str| {
            GOOD.replace("voigic.voice/1", "voigic.voice/2").replace(
                "\"pitchSemitones\": 0",
                &format!("\"transformers\": {{ \"melody\": {melody} }}"),
            )
        };
        let notes = r#"{ "source": "notes", "amount": 100, "glideMs": 30, "seed": 7, "scale": "pentatonic", "rangeSemitones": 12, "notesPerSecond": 4 }"#;
        let voice = r#"{ "source": "voice", "amount": 80, "glideMs": 0, "voice": "am_michael", "depth": 150 }"#;
        assert!(parse_voice_recipe(&with(notes)).is_ok());
        assert!(parse_voice_recipe(&with(voice)).is_ok());
        for broken in [
            notes.replace("\"seed\": 7, ", ""),
            notes.replace("\"pentatonic\"", "\"dorian\""),
            notes.replace("\"notesPerSecond\": 4", "\"notesPerSecond\": 20"),
            voice.replace("\"am_michael\"", "\" \""),
            voice.replace("\"depth\": 150", "\"depth\": 400"),
            voice.replace("\"amount\": 80", "\"amount\": 120"),
        ] {
            assert!(parse_voice_recipe(&with(&broken)).is_err(), "{broken}");
        }
    }
}
