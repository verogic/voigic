use std::sync::Mutex;

use voigic_core::features::doctor::{locate_runtimes, RuntimeOverrides};
use voigic_core::features::runtime_install::home_folder;
use voigic_core::features::speak::Speaker;

/// The window's speaker. Loading the model takes a few seconds, so it stays open between calls.
#[derive(Default)]
pub struct Engine {
    speaker: Mutex<Option<Speaker>>,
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
            let files = locate_runtimes(home_folder().as_deref(), &RuntimeOverrides::default())
                .speaker_files()
                .map_err(|error| error.to_string())?;
            *guard = Some(Speaker::open(files).map_err(|error| error.to_string())?);
        }
        let speaker = guard.as_mut().expect("the speaker was opened above");
        work(speaker)
    }

    /// Closes the speaker, so that the next call opens it again with newly installed files.
    pub fn reset(&self) {
        if let Ok(mut guard) = self.speaker.lock() {
            *guard = None;
        }
    }
}
