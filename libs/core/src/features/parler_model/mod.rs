//! Builds the Parler-TTS model on the user's computer: voigic ships the graphs and a map of
//! where each weight comes from, downloads the official `model.safetensors` from Hugging Face,
//! and writes the float16 weight files from it.

mod build_parler_model_use_case;
mod half_float_algorithm;
mod safetensors_client;
mod weights_map_contract;

pub use build_parler_model_use_case::{build_parler_model, parler_source_sha256};
