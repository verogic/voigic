use serde::{Deserialize, Serialize};

/// The format id of a recipe with no voice transformers. Every voigic version reads it.
pub const VOICE_RECIPE_FORMAT: &str = "voigic.voice/1";
/// The format id of a recipe with voice transformers. A voigic version that cannot apply them
/// refuses the file, so it never speaks the voice with a different sound.
pub const VOICE_RECIPE_FORMAT_V2: &str = "voigic.voice/2";
/// The centre frequencies of the equaliser bands, in hertz: a low shelf, three peaks and a high
/// shelf.
pub const EQUALISER_BANDS_HZ: [f64; 5] = [120.0, 500.0, 1500.0, 4000.0, 9000.0];
/// The engine id of Kokoro.
pub const KOKORO_ENGINE_ID: &str = "kokoro";
/// The only Kokoro version that voigic speaks with.
pub const KOKORO_ENGINE_VERSION: &str = "1.0";

/// A voice recipe: the JSON file that fixes a voice completely.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VoiceRecipe {
    /// Always [`VOICE_RECIPE_FORMAT`].
    pub format: String,
    /// The name a person gave the voice.
    pub name: String,
    /// The engine, its version and the sha256 of its model file.
    pub engine: EngineRef,
    /// The voices of the engine and their weights. voigic normalises the weights to a sum of 1.
    pub blend: Vec<BlendEntry>,
    /// The pronunciation.
    pub language: Language,
    /// The speed, from 0.5 to 2.0.
    pub speed: f64,
    /// A field of version 1 that must be 0. Pitch is in [`VoiceRecipe::transformers`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub pitch_semitones: f64,
    /// The voice transformers, applied to the speech in a fixed order. Only version 2 has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transformers: Option<VoiceTransformers>,
}

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

/// The voice transformers: signal processing that makes the blend a different voice. voigic
/// applies them in this order: pitch and formants, equaliser, envelope, compressor.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VoiceTransformers {
    /// The pitch shift in semitones, from -12 to 12. The formants and the speed do not change.
    #[serde(default)]
    pub pitch_semitones: f64,
    /// The formant shift in semitones, from -6 to 6: the size of the throat that the voice
    /// seems to come from. The pitch and the speed do not change.
    #[serde(default)]
    pub formant_semitones: f64,
    /// The gain of each band of [`EQUALISER_BANDS_HZ`] in decibels, from -12 to 12.
    #[serde(default)]
    pub equaliser_db: [f64; 5],
    /// The envelope attack, from -100 (soft consonants) to 100 (sharp consonants).
    #[serde(default)]
    pub attack: f64,
    /// The envelope sustain, from -100 (dry, short vowels) to 100 (full, long vowels).
    #[serde(default)]
    pub sustain: f64,
    /// The compression, from 0 (none) to 100 (loud and quiet syllables almost equal).
    #[serde(default)]
    pub compression: f64,
}

impl VoiceTransformers {
    /// Tells if the transformers leave the speech as it is.
    ///
    /// # Returns
    ///
    /// True when every value is 0.
    pub fn is_neutral(&self) -> bool {
        *self == VoiceTransformers::default()
    }
}

/// The engine that a recipe speaks with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EngineRef {
    /// The engine id, such as [`KOKORO_ENGINE_ID`].
    pub id: String,
    /// The engine version, such as [`KOKORO_ENGINE_VERSION`].
    pub version: String,
    /// The sha256 of the model file, in lower-case hex.
    pub model_sha256: String,
}

/// One voice of the blend and its weight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlendEntry {
    /// The voice name, such as `bf_emma`.
    pub voice: String,
    /// Its weight, more than 0.
    pub weight: f64,
}

/// The pronunciations of version 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    /// British English.
    #[serde(rename = "en-gb")]
    BritishEnglish,
    /// American English.
    #[serde(rename = "en-us")]
    AmericanEnglish,
    /// Brazilian Portuguese.
    #[serde(rename = "pt-br")]
    BrazilianPortuguese,
}

impl Language {
    /// The language code, which is also the espeak-ng voice name.
    ///
    /// # Returns
    ///
    /// `en-gb`, `en-us` or `pt-br`.
    pub fn code(self) -> &'static str {
        match self {
            Language::BritishEnglish => "en-gb",
            Language::AmericanEnglish => "en-us",
            Language::BrazilianPortuguese => "pt-br",
        }
    }
}
