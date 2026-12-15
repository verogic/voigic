//! Runs FFmpeg as a separate program, to write MP3.
//!
//! voigic does not install FFmpeg: it finds it, or the window shows the install command.

mod ffmpeg_client;
mod ffmpeg_error;

pub use ffmpeg_client::{Ffmpeg, FFMPEG_ENV};
pub use ffmpeg_error::FfmpegError;
