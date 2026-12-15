use serde::{Deserialize, Serialize};

/// The format id of a recipe with no voice transformers. Every voigic version reads it.
pub const VOICE_RECIPE_FORMAT: &str = "voigic.voice/1";
/// The format id of a recipe with voice transformers. A voigic version that cannot apply them
/// refuses the file, so it never speaks the voice with a different sound.
pub const VOICE_RECIPE_FORMAT_V2: &str = "voigic.voice/2";
/// The format id of a recipe that speaks with Parler-TTS. Older voigic versions refuse it.
pub const VOICE_RECIPE_FORMAT_V3: &str = "voigic.voice/3";
/// The centre frequencies of the equaliser bands, in hertz: a low shelf, three peaks and a high
/// shelf.
pub const EQUALISER_BANDS_HZ: [f64; 5] = [120.0, 500.0, 1500.0, 4000.0, 9000.0];
/// The engine id of Kokoro.
pub const KOKORO_ENGINE_ID: &str = "kokoro";
/// The only Kokoro version that voigic speaks with.
pub const KOKORO_ENGINE_VERSION: &str = "1.0";
/// The engine id of Parler-TTS, an experimental engine that makes a voice from a description.
pub const PARLER_ENGINE_ID: &str = "parler-tts";
/// The only Parler-TTS model that voigic speaks with: parler-tts-mini-v1.
pub const PARLER_ENGINE_VERSION: &str = "mini-1";
/// The named speakers that parler-tts-mini-v1 learned. A named speaker keeps the voice the same
/// from one sentence to the next.
pub const PARLER_SPEAKERS: [&str; 34] = [
    "Laura", "Gary", "Jon", "Lea", "Karen", "Rick", "Brenda", "David", "Eileen", "Jordan", "Mike",
    "Yann", "Joy", "James", "Eric", "Lauren", "Rose", "Will", "Jason", "Aaron", "Naomie", "Alisa",
    "Patrick", "Jerry", "Tina", "Jenna", "Bill", "Tom", "Carol", "Barbara", "Rebecca", "Anna",
    "Bruce", "Emily",
];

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
    /// Empty for Parler-TTS.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blend: Vec<BlendEntry>,
    /// The pronunciation.
    pub language: Language,
    /// The speed, from 0.5 to 2.0.
    pub speed: f64,
    /// A field of version 1 that must be 0. Pitch is in [`VoiceRecipe::transformers`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub pitch_semitones: f64,
    /// The voice transformers, applied to the speech in a fixed order. Versions 2 and 3 have them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transformers: Option<VoiceTransformers>,
    /// The Parler-TTS voice. Only version 3, with the Parler-TTS engine, has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parler: Option<ParlerVoice>,
}

/// A Parler-TTS voice: the words of its description, as steps. voigic writes the description
/// from these steps, so the same recipe always gives the same description.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ParlerVoice {
    /// One of [`PARLER_SPEAKERS`], or none for a voice from the description only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    /// The gender of a voice without a named speaker. A named speaker has their own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<ParlerGender>,
    /// The pitch, from -3 (very low) to 3 (very high).
    pub pitch: i8,
    /// The speaking rate, from -3 (very slowly) to 3 (very fast).
    pub rate: i8,
    /// The intonation, from -3 (very monotone) to 3 (very expressive).
    pub expressiveness: i8,
    /// The room, from -3 (very roomy) to 3 (very confined).
    pub reverberation: i8,
    /// The audio, from -3 (very noisy) to 3 (very clear).
    pub clarity: i8,
    /// The seed of the random choices, so the same text gives the same speech.
    pub seed: u32,
}

/// The gender of a Parler-TTS voice without a named speaker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParlerGender {
    /// A female voice.
    Female,
    /// A male voice.
    Male,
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
    /// A melody that the pitch follows, applied with the pitch shift.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub melody: Option<Melody>,
}

/// A melody that the pitch of the voice follows: notes from a seed, or the pitch line of
/// another voice that speaks the same text. The notes are relative to the voice's own middle
/// pitch, so the voice keeps its register.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Melody {
    /// Where the melody comes from.
    pub source: MelodySource,
    /// How far the pitch moves to the melody, from 0 (not at all) to 100 (exactly on it).
    pub amount: f64,
    /// The time that the pitch takes to slide to a new note, from 0 to 200 ms.
    pub glide_ms: f64,
    /// Notes only: the seed of the note sequence. The same seed gives the same notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u32>,
    /// Notes only: the scale of the notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<MusicalScale>,
    /// Notes only: the span of the notes in semitones, from 1 to 24, centred on the voice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range_semitones: Option<f64>,
    /// Notes only: how many notes come each second, from 0.5 to 12.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_per_second: Option<f64>,
    /// Voice only: the Kokoro voice whose pitch line the melody takes, such as `am_michael`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Voice only: how much of that pitch line's movement the melody keeps, from 0 to 300 %.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<f64>,
}

/// Where a melody comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MelodySource {
    /// Notes chosen from a scale with a seed.
    Notes,
    /// The pitch line of another voice that speaks the same text.
    Voice,
}

/// The scales that melody notes come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MusicalScale {
    /// All twelve semitones.
    Chromatic,
    /// The major scale.
    Major,
    /// The natural minor scale.
    Minor,
    /// The major pentatonic scale.
    Pentatonic,
    /// The blues scale.
    Blues,
}

impl MusicalScale {
    /// The steps of the scale in semitones above its root, within one octave.
    ///
    /// # Returns
    ///
    /// The steps, from 0.
    pub fn steps(self) -> &'static [i32] {
        match self {
            MusicalScale::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            MusicalScale::Major => &[0, 2, 4, 5, 7, 9, 11],
            MusicalScale::Minor => &[0, 2, 3, 5, 7, 8, 10],
            MusicalScale::Pentatonic => &[0, 2, 4, 7, 9],
            MusicalScale::Blues => &[0, 3, 5, 6, 7, 10],
        }
    }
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
    /// Spanish.
    #[serde(rename = "es")]
    Spanish,
    /// French.
    #[serde(rename = "fr-fr")]
    French,
    /// Italian.
    #[serde(rename = "it")]
    Italian,
    /// Hindi.
    #[serde(rename = "hi")]
    Hindi,
    /// Mandarin Chinese.
    #[serde(rename = "zh")]
    Mandarin,
    /// Japanese.
    #[serde(rename = "ja")]
    Japanese,
}

impl Language {
    /// The language code, which is also the espeak-ng voice name for the languages that
    /// espeak-ng phonemizes.
    ///
    /// # Returns
    ///
    /// `en-gb`, `en-us`, `pt-br`, `es`, `fr-fr`, `it`, `hi`, `zh` or `ja`.
    pub fn code(self) -> &'static str {
        match self {
            Language::BritishEnglish => "en-gb",
            Language::AmericanEnglish => "en-us",
            Language::BrazilianPortuguese => "pt-br",
            Language::Spanish => "es",
            Language::French => "fr-fr",
            Language::Italian => "it",
            Language::Hindi => "hi",
            Language::Mandarin => "zh",
            Language::Japanese => "ja",
        }
    }
}
