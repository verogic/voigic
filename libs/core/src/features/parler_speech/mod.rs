//! Parler-TTS, the experimental second engine: it makes a voice from a written description
//! (speaker, pitch, speaking rate, room and noise), and speaks sentences in batches.

mod locate_parler_use_case;
mod parler_description_mapper;
mod parler_error;
mod parler_length_policy;
mod parler_sampling_algorithm;
mod parler_speaker_use_case;
mod speech_rate_algorithm;

pub use locate_parler_use_case::locate_parler;
pub use parler_description_mapper::parler_description;
pub use parler_error::ParlerError;
pub use parler_speaker_use_case::{
    is_parler_folder, parler_model_sha256, recipe_voice, ParlerLine, ParlerSpeaker,
    ParlerSpeakerFiles,
};
