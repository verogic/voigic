//! Turns a voice recipe into one voice table: the weighted sum of the voice tables of the blend.

mod blend_voices_algorithm;
mod npy_mapper;
mod voice_blend_error;
mod voice_pack_repository;
mod voice_table_model;

pub use blend_voices_algorithm::{blend_recipe, blend_voices};
pub use voice_blend_error::VoiceBlendError;
pub use voice_pack_repository::VoicePack;
pub use voice_table_model::{VoiceTable, STYLE_WIDTH};
