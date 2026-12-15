use std::path::{Path, PathBuf};

use crate::shared::background_process::background_command;

use super::ffmpeg_error::FfmpegError;

/// The environment variable that names the FFmpeg program.
pub const FFMPEG_ENV: &str = "VOIGIC_FFMPEG";

/// The FFmpeg program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ffmpeg {
    program: PathBuf,
}

impl Ffmpeg {
    /// Finds FFmpeg: the given program, then [`FFMPEG_ENV`], then the PATH.
    ///
    /// # Parameters
    ///
    /// - `explicit`: a program the user named, if any.
    ///
    /// # Returns
    ///
    /// FFmpeg.
    ///
    /// # Errors
    ///
    /// Returns [`FfmpegError::NotFound`] when none of them is a file.
    pub fn find(explicit: Option<&Path>) -> Result<Self, FfmpegError> {
        let named = explicit
            .map(Path::to_path_buf)
            .or_else(|| std::env::var_os(FFMPEG_ENV).map(PathBuf::from));
        if let Some(program) = named {
            return program
                .is_file()
                .then_some(Self { program })
                .ok_or(FfmpegError::NotFound);
        }
        let name = if cfg!(windows) {
            "ffmpeg.exe"
        } else {
            "ffmpeg"
        };
        std::env::var_os("PATH")
            .and_then(|paths| {
                std::env::split_paths(&paths)
                    .map(|folder| folder.join(name))
                    .find(|program| program.is_file())
            })
            .map(|program| Self { program })
            .ok_or(FfmpegError::NotFound)
    }

    /// The program path.
    ///
    /// # Returns
    ///
    /// The path.
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// Encodes a WAV file as MP3 with LAME, variable bit rate quality 2 (about 190 kbit/s).
    ///
    /// # Parameters
    ///
    /// - `wav`: the WAV file.
    /// - `mp3`: the MP3 file to write. An existing file is replaced.
    ///
    /// # Errors
    ///
    /// Returns [`FfmpegError`] when FFmpeg does not start or fails.
    pub fn encode_mp3(&self, wav: &Path, mp3: &Path) -> Result<(), FfmpegError> {
        let output = background_command(&self.program)
            .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
            .arg(wav)
            .args(["-codec:a", "libmp3lame", "-q:a", "2"])
            .arg(mp3)
            .output()?;
        if output.status.success() {
            Ok(())
        } else {
            Err(FfmpegError::Failed(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ))
        }
    }
}
