//! `voigic speak`: one block of text to a WAV file, or a batch of sentences (`--jobs`), with a
//! voice recipe.

mod parse_speak_arguments_algorithm;
mod speak_arguments_contract;
mod speak_handler;
mod speak_jobs_mapper;

pub use speak_handler::run;
