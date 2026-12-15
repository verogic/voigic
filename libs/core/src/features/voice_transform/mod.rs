//! The voice transformers: signal processing that turns a Kokoro blend into a different voice.
//!
//! Every step is a pure computation on the samples, so the same recipe gives the same sound
//! each time. The order is fixed: pitch, formants and melody, equaliser, envelope, compressor.

mod compressor_algorithm;
mod envelope_algorithm;
mod equaliser_algorithm;
mod melody_contour_algorithm;
mod pitch_shift_algorithm;
mod pitch_track_algorithm;
mod resample_algorithm;
mod transform_voice_algorithm;

pub use transform_voice_algorithm::transform_voice;
