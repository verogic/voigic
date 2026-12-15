//! `voigic narrate`: a script to a narration with captions, with a voice recipe.

mod narrate_arguments_contract;
mod narrate_handler;
mod parse_narrate_arguments_algorithm;

pub use narrate_handler::run;
