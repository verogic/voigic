use thiserror::Error;

/// Why FFmpeg did not write a file.
#[derive(Debug, Error)]
pub enum FfmpegError {
    /// FFmpeg is not on this computer.
    #[error("FFmpeg is not on this computer: install it (winget install Gyan.FFmpeg) or set VOIGIC_FFMPEG")]
    NotFound,
    /// FFmpeg did not start.
    #[error("FFmpeg did not start: {0}")]
    Start(#[from] std::io::Error),
    /// FFmpeg stopped with an error.
    #[error("FFmpeg failed: {0}")]
    Failed(String),
}
