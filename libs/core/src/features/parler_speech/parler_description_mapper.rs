use crate::features::voice_recipe::{ParlerGender, ParlerVoice};

/// The degree words of the steps -3 to 3, as the Parler-TTS training descriptions use them.
const DEGREES: [&str; 3] = ["slightly", "quite", "very"];

/// A step with a degree word: `-2` with `low` and `high` gives `quite low`.
fn degree(step: i8, below: &str, above: &str, middle: &str) -> String {
    let index = usize::from(step.unsigned_abs().clamp(1, 3)) - 1;
    match step {
        0 => middle.to_string(),
        s if s < 0 => format!("{} {below}", DEGREES[index]),
        _ => format!("{} {above}", DEGREES[index]),
    }
}

/// Writes the description of a Parler-TTS voice, with the words that the model learned for each
/// feature. The same voice always gives the same text.
///
/// # Parameters
///
/// - `voice`: the voice.
///
/// # Returns
///
/// The description, such as `Jon speaks slightly fast, with a moderate pitch and a quite
/// monotone delivery. The recording is very confined sounding, with very clear audio.`
pub fn parler_description(voice: &ParlerVoice) -> String {
    let subject = match (&voice.speaker, voice.gender) {
        (Some(name), _) => name.clone(),
        (None, Some(ParlerGender::Female)) => "A female speaker".to_string(),
        (None, Some(ParlerGender::Male)) => "A male speaker".to_string(),
        (None, None) => "A speaker".to_string(),
    };
    let rate = match voice.rate {
        0 => "at a moderate speed".to_string(),
        step => degree(step, "slowly", "fast", ""),
    };
    let pitch = format!("a {} pitch", degree(voice.pitch, "low", "high", "moderate"));
    let delivery = match voice.expressiveness {
        0 => "moderate intonation".to_string(),
        step => format!("a {} delivery", degree(step, "monotone", "expressive", "")),
    };
    let room = degree(
        voice.reverberation,
        "roomy sounding",
        "confined sounding",
        "of moderate reverberation",
    );
    let audio = match voice.clarity {
        0 => "moderate ambient sound".to_string(),
        step => format!("{} audio", degree(step, "noisy", "clear", "")),
    };
    format!("{subject} speaks {rate}, with {pitch} and {delivery}. The recording is {room}, with {audio}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice() -> ParlerVoice {
        ParlerVoice {
            speaker: Some("Jon".into()),
            gender: None,
            pitch: 0,
            rate: 1,
            expressiveness: -2,
            reverberation: 3,
            clarity: 3,
            seed: 1,
        }
    }

    #[test]
    fn writes_the_learned_words_of_each_step() {
        assert_eq!(
            parler_description(&voice()),
            "Jon speaks slightly fast, with a moderate pitch and a quite monotone delivery. The recording is very confined sounding, with very clear audio."
        );
        let other = ParlerVoice {
            speaker: None,
            gender: Some(ParlerGender::Female),
            pitch: -3,
            rate: 0,
            expressiveness: 0,
            reverberation: 0,
            clarity: -1,
            ..voice()
        };
        assert_eq!(
            parler_description(&other),
            "A female speaker speaks at a moderate speed, with a very low pitch and moderate intonation. The recording is of moderate reverberation, with slightly noisy audio."
        );
    }
}
