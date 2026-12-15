//! Writes the audio and caption files: 16-bit PCM WAV, MP3 through FFmpeg, WebVTT, SRT, the
//! plain transcript and the timing JSON.

mod captions_mapper;
mod pcm16_mapper;
mod write_narration_use_case;
mod write_wav_use_case;

pub use captions_mapper::{srt, timing_json, transcript, webvtt};
pub use pcm16_mapper::pcm16_samples;
pub use write_narration_use_case::write_narration;
pub use write_wav_use_case::{wav_bytes, write_wav};
