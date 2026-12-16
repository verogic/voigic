use std::sync::Mutex;

use voigic_core::features::doctor::{locate_runtimes, RuntimeOverrides};
use voigic_core::features::parler_speech::{locate_parler, ParlerSpeaker, ParlerSpeakerFiles};
use voigic_core::features::runtime_install::{home_folder, managed_program};
use voigic_core::features::speak::Speaker;

/// The ONNX Runtime library of this window. A process loads one, so Kokoro and Parler-TTS share
/// it: the DirectML build when it is installed (Parler-TTS on the graphics card, Kokoro on the
/// processor), otherwise the plain build.
fn shared_onnx_runtime() -> Option<std::path::PathBuf> {
    home_folder().and_then(|home| managed_program(&home, "onnxruntime-directml"))
}

/// Where the Parler-TTS model and the shared ONNX Runtime are, if Parler-TTS is installed.
///
/// # Returns
///
/// The files.
///
/// # Errors
///
/// Returns a message when the model or ONNX Runtime is not installed.
pub fn parler_files() -> Result<ParlerSpeakerFiles, String> {
    locate_parler(
        home_folder().as_deref(),
        None,
        shared_onnx_runtime().as_deref(),
    )
    .map_err(|error| error.to_string())
}

/// The window's speaker. Loading the model takes a few seconds, so it stays open between calls.
#[derive(Default)]
pub struct Engine {
    speaker: Mutex<Option<Speaker>>,
    parler: Mutex<Option<ParlerSpeaker>>,
}

impl Engine {
    /// Runs `work` with the speaker, and opens it first when it is not open.
    ///
    /// # Parameters
    ///
    /// - `work`: what to do with the speaker.
    ///
    /// # Returns
    ///
    /// What `work` returns.
    ///
    /// # Errors
    ///
    /// Returns a message when a runtime is missing, the model does not load, or `work` fails.
    pub fn with_speaker<T>(
        &self,
        work: impl FnOnce(&mut Speaker) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut guard = self
            .speaker
            .lock()
            .map_err(|_| "the speech engine stopped after an error; restart voigic".to_string())?;
        if guard.is_none() {
            let overrides = RuntimeOverrides {
                onnx_runtime: shared_onnx_runtime(),
                ..RuntimeOverrides::default()
            };
            let files = locate_runtimes(home_folder().as_deref(), &overrides)
                .speaker_files()
                .map_err(|error| error.to_string())?;
            *guard = Some(Speaker::open(files).map_err(|error| error.to_string())?);
        }
        let speaker = guard.as_mut().expect("the speaker was opened above");
        work(speaker)
    }

    /// Closes the speaker, so that the next call opens it again with newly installed files.
    /// Runs `work` with the Parler-TTS speaker, and opens it first when it is not open. Opening
    /// takes some seconds.
    ///
    /// # Parameters
    ///
    /// - `work`: what to do with the speaker.
    ///
    /// # Returns
    ///
    /// What `work` returns.
    ///
    /// # Errors
    ///
    /// Returns a message when Parler-TTS is not installed or does not open, or the error of
    /// `work`.
    pub fn with_parler<T>(
        &self,
        work: impl FnOnce(&mut ParlerSpeaker) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut guard = self
            .parler
            .lock()
            .map_err(|_| "Parler-TTS stopped after an error; restart voigic".to_string())?;
        if guard.is_none() {
            let files = parler_files()?;
            *guard = Some(ParlerSpeaker::open(&files).map_err(|error| error.to_string())?);
        }
        let speaker = guard.as_mut().expect("the speaker was opened above");
        work(speaker)
    }

    pub fn reset(&self) {
        if let Ok(mut guard) = self.speaker.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = self.parler.lock() {
            *guard = None;
        }
    }
}
