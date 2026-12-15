//! Reads, validates and normalises a voice recipe (`voigic.voice/1`, `voigic.voice/2` with
//! voice transformers).
//!
//! Saving a recipe comes with the voice designer (milestone 3).

mod normalise_blend_algorithm;
mod read_voice_recipe_use_case;
mod voice_recipe_contract;
mod voice_recipe_error;
mod voice_recipe_validator;

pub use normalise_blend_algorithm::normalise_blend;
pub use read_voice_recipe_use_case::{parse_voice_recipe, read_voice_recipe};
pub use voice_recipe_contract::{
    BlendEntry, EngineRef, Language, Melody, MelodySource, MusicalScale, ParlerGender, ParlerVoice,
    VoiceRecipe, VoiceTransformers, EQUALISER_BANDS_HZ, KOKORO_ENGINE_ID, KOKORO_ENGINE_VERSION,
    PARLER_ENGINE_ID, PARLER_ENGINE_VERSION, PARLER_SPEAKERS, VOICE_RECIPE_FORMAT,
    VOICE_RECIPE_FORMAT_V2, VOICE_RECIPE_FORMAT_V3,
};
pub use voice_recipe_error::VoiceRecipeError;
pub use voice_recipe_validator::validate_voice_recipe;
