//! The speech engines of the window: one Kokoro speaker and one Parler-TTS speaker, each opened
//! when first needed and kept.

mod engine_store;

pub use engine_store::{parler_files, Engine};
