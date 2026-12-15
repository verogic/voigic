use serde::{Deserialize, Serialize};

/// The format id that every voice recipe of this version carries.
pub const VOICE_RECIPE_FORMAT: &str = "voigic.voice/1";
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
    /// The pitch shift in semitones. Version 1 accepts only 0.
    #[serde(default)]
    pub pitch_semitones: f64,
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
