use std::time::Instant;

use super::doctor_error::DoctorError;
use super::doctor_report_contract::DeviceCheck;
use super::locate_runtimes_use_case::LocatedRuntimes;
use super::silence_policy::is_silent;
use crate::features::speak::{Speaker, Speech};
use crate::features::voice_recipe::{
    BlendEntry, EngineRef, Language, VoiceRecipe, KOKORO_ENGINE_ID, KOKORO_ENGINE_VERSION,
    VOICE_RECIPE_FORMAT,
};

/// The test sentence: about one second of speech.
pub const DEVICE_CHECK_SENTENCE: &str = "voigic is ready.";

/// The voice of the test sentence.
pub const DEVICE_CHECK_VOICE: &str = "bf_emma";

/// Opens a speaker, speaks the test sentence and checks that the audio is not silent.
///
/// # Parameters
///
/// - `located`: the runtimes from `locate_runtimes`.
///
/// # Returns
///
/// The result. A silent result is not an error: [`DeviceCheck::passed`] says it.
///
/// # Errors
///
/// Returns [`DoctorError::Missing`] when a runtime is missing, and [`DoctorError::Speak`] when
/// the model does not load or does not run.
pub fn device_check(located: &LocatedRuntimes) -> Result<DeviceCheck, DoctorError> {
    let started = Instant::now();
    let mut speaker =
        Speaker::open(located.speaker_files()?).map_err(|e| DoctorError::Speak(e.to_string()))?;
    let (mut check, _) = check_speaker(&mut speaker)?;
    check.first_sound_ms = started.elapsed().as_millis();
    Ok(check)
}

/// Speaks the test sentence with a speaker that is open already, and checks the audio.
///
/// # Parameters
///
/// - `speaker`: the open speaker.
///
/// # Returns
///
/// The result, and the speech so that a window can play it. `first_sound_ms` counts the
/// speaking only.
///
/// # Errors
///
/// Returns [`DoctorError::Speak`] when the model does not run.
pub fn check_speaker(speaker: &mut Speaker) -> Result<(DeviceCheck, Speech), DoctorError> {
    let started = Instant::now();
    let recipe = VoiceRecipe {
        format: VOICE_RECIPE_FORMAT.to_string(),
        name: "device check".to_string(),
        engine: EngineRef {
            id: KOKORO_ENGINE_ID.to_string(),
            version: KOKORO_ENGINE_VERSION.to_string(),
            model_sha256: speaker.model_sha256().to_string(),
        },
        blend: vec![BlendEntry {
            voice: DEVICE_CHECK_VOICE.to_string(),
            weight: 1.0,
        }],
        language: Language::BritishEnglish,
        speed: 1.0,
        pitch_semitones: 0.0,
        transformers: None,
        parler: None,
    };
    let speech = speaker
        .speak(DEVICE_CHECK_SENTENCE, &recipe)
        .map_err(|e| DoctorError::Speak(e.to_string()))?;
    let check = DeviceCheck {
        sentence: DEVICE_CHECK_SENTENCE.to_string(),
        seconds: speech.samples.len() as f64 / f64::from(speech.sample_rate),
        peak: speech
            .samples
            .iter()
            .fold(0f32, |peak, sample| peak.max(sample.abs())),
        first_sound_ms: started.elapsed().as_millis(),
        silent: is_silent(&speech.samples),
    };
    Ok((check, speech))
}
