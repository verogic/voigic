use std::path::PathBuf;

/// Why espeak-ng gave no phonemes.
#[derive(Debug, thiserror::Error)]
pub enum EspeakNgError {
    /// No espeak-ng program was found.
    #[error("espeak-ng was not found: install it, put it on the PATH, or name it with --espeak-ng or {env}", env = super::ESPEAK_NG_ENV)]
    NotFound,
    /// The program could not start or did not finish.
    #[error("cannot run espeak-ng ({program}): {source}")]
    Run {
        /// The program.
        program: PathBuf,
        /// The cause.
        source: std::io::Error,
    },
    /// The program ended with an error.
    #[error("espeak-ng failed with {status}: {stderr}")]
    Failed {
        /// The exit status.
        status: String,
        /// What it wrote on standard error.
        stderr: String,
    },
    /// The output was not UTF-8.
    #[error("espeak-ng wrote phonemes that are not UTF-8")]
    Encoding,
}
