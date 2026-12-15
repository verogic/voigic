//! Writes the audio files. Milestone 1 writes 16-bit PCM WAV; MP3, WebVTT, SRT, the transcript
//! and the timing JSON come with narration (milestone 4).

mod pcm16_mapper;
mod write_wav_use_case;

pub use pcm16_mapper::pcm16_samples;
pub use write_wav_use_case::{wav_bytes, write_wav};
