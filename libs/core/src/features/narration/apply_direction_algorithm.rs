use crate::features::voice_recipe::{
    Melody, MelodySource, VoiceRecipe, VoiceTransformers, VOICE_RECIPE_FORMAT_V2,
};

use super::direction_contract::{Direction, MelodyDirection};

/// The largest volume change of a direction, in decibels.
const MAX_GAIN_DB: f64 = 12.0;

/// The highest peak after a volume change, as the transformers keep it.
const PEAK: f32 = 0.99;

/// The recipe that speaks one directed sentence: the speed times the direction's factor, the
/// direction's values added to the transformers, every value kept inside the recipe's limits.
///
/// # Parameters
///
/// - `recipe`: the voice.
/// - `direction`: the sentence's direction.
///
/// # Returns
///
/// The recipe for the sentence; version 2 when it has transformers.
pub fn directed_recipe(recipe: &VoiceRecipe, direction: &Direction) -> VoiceRecipe {
    let base = recipe.transformers.clone().unwrap_or_default();
    let mut equaliser_db = base.equaliser_db;
    for (gain, change) in equaliser_db.iter_mut().zip(direction.equaliser_db) {
        *gain = (*gain + change).clamp(-12.0, 12.0);
    }
    let melody = match &direction.melody {
        MelodyDirection::Keep => base.melody.clone(),
        MelodyDirection::Off => None,
        MelodyDirection::Notes {
            scale,
            range_semitones,
            notes_per_second,
            amount,
            glide_ms,
            seed,
        } => Some(Melody {
            source: MelodySource::Notes,
            amount: amount.clamp(0.0, 100.0),
            glide_ms: glide_ms.clamp(0.0, 200.0),
            seed: Some(*seed),
            scale: Some(*scale),
            range_semitones: Some(range_semitones.clamp(1.0, 24.0)),
            notes_per_second: Some(notes_per_second.clamp(0.5, 12.0)),
            voice: None,
            depth: None,
        }),
    };
    let transformers = VoiceTransformers {
        pitch_semitones: (base.pitch_semitones + direction.pitch_semitones).clamp(-12.0, 12.0),
        formant_semitones: (base.formant_semitones + direction.formant_semitones).clamp(-6.0, 6.0),
        equaliser_db,
        attack: (base.attack + direction.attack).clamp(-100.0, 100.0),
        sustain: (base.sustain + direction.sustain).clamp(-100.0, 100.0),
        compression: (base.compression + direction.compression).clamp(0.0, 100.0),
        melody,
    };
    let mut directed = recipe.clone();
    directed.speed = (recipe.speed * direction.speed).clamp(0.5, 2.0);
    if transformers.is_neutral() {
        directed.transformers = None;
    } else {
        directed.transformers = Some(transformers);
        directed.format = VOICE_RECIPE_FORMAT_V2.to_string();
    }
    directed
}

/// Changes the volume of a sentence by `gain_db`, at most 12 dB either way, and lowers it again
/// when the loudest sample would pass the peak limit.
///
/// # Parameters
///
/// - `samples`: the sentence's audio, changed in place.
/// - `gain_db`: the volume change in decibels.
pub fn apply_gain(samples: &mut [f32], gain_db: f64) {
    if gain_db == 0.0 {
        return;
    }
    let mut factor = 10_f64.powf(gain_db.clamp(-MAX_GAIN_DB, MAX_GAIN_DB) / 20.0) as f32;
    let peak = samples.iter().fold(0.0_f32, |peak, s| peak.max(s.abs()));
    if peak * factor > PEAK && peak > 0.0 {
        factor = PEAK / peak;
    }
    for sample in samples {
        *sample *= factor;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::voice_recipe::{parse_voice_recipe, validate_voice_recipe};

    fn recipe() -> VoiceRecipe {
        parse_voice_recipe(
            r#"{"format":"voigic.voice/2","name":"t","engine":{"id":"kokoro","version":"1.0","modelSha256":"0000000000000000000000000000000000000000000000000000000000000000"},"blend":[{"voice":"bf_emma","weight":1}],"language":"en-gb","speed":1.8,"transformers":{"attack":90,"equaliserDb":[0,0,0,10,0]}}"#,
        )
        .unwrap()
    }

    #[test]
    fn adds_the_direction_and_stays_valid() {
        let direction = Direction::parse("speed=1.5 attack=+30 eq4000=+4 pitch=-2").unwrap();
        let directed = directed_recipe(&recipe(), &direction);
        assert_eq!(directed.speed, 2.0);
        let t = directed.transformers.as_ref().unwrap();
        assert_eq!(
            (t.attack, t.equaliser_db[3], t.pitch_semitones),
            (100.0, 12.0, -2.0)
        );
        assert!(validate_voice_recipe(&directed).is_ok());
    }

    #[test]
    fn makes_louder_without_passing_the_peak() {
        let mut quiet = vec![0.1, -0.2];
        apply_gain(&mut quiet, 6.0);
        assert!((quiet[1] + 0.399).abs() < 0.01);
        let mut loud = vec![0.8, -0.9];
        apply_gain(&mut loud, 6.0);
        assert!((loud[1] + 0.99).abs() < 1e-6);
    }
}
