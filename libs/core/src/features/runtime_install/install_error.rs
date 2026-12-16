use thiserror::Error;

/// Why a runtime was not installed.
#[derive(Debug, Error)]
pub enum InstallError {
    /// voigic knows no download of this runtime.
    #[error("voigic cannot install {0:?} (it knows kokoro, espeak-ng, onnxruntime, japanese-dictionary, parler-tts and onnxruntime-directml)")]
    UnknownRuntime(String),
    /// There is no download for this operating system and processor.
    #[error("there is no download of {runtime} for {platform}")]
    NoDownloadFor {
        /// The runtime.
        runtime: String,
        /// `<os>-<arch>`.
        platform: String,
    },
    /// The user did not agree, or did not accept the licence.
    #[error("{0}")]
    NotAgreed(String),
    /// What was downloaded is not the file that voigic pins.
    #[error("{file} is not the file voigic expects (sha256 {found}, expected {expected}); nothing was installed")]
    ChecksumMismatch {
        /// The file name.
        file: String,
        /// The pinned sha256.
        expected: String,
        /// The sha256 of the file.
        found: String,
    },
    /// The user stopped the installation.
    #[error("the installation was stopped; nothing was installed")]
    Cancelled,
    /// A step failed: the download, the extraction or the files.
    #[error("{0}")]
    Failed(String),
}
