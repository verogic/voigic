//! `voigic speak`: one block of text to a WAV file, with a voice recipe.

mod parse_speak_arguments_algorithm;
mod speak_arguments_contract;
mod speak_handler;

pub use speak_handler::run;
