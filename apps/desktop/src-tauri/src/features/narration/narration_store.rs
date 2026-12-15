use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use voigic_core::features::narration::{BlockAudio, Narration};

/// The most blocks the cache keeps. Past it, the cache starts again empty.
const MAX_CACHED_BLOCKS: usize = 400;

/// The narration state of the window: the block cache, the last narration and the stop flag.
#[derive(Default)]
pub struct NarrationStore {
    cache: Mutex<HashMap<String, BlockAudio>>,
    last: Mutex<Option<Narration>>,
    /// Set to stop the narration that runs.
    pub stop: AtomicBool,
}

impl NarrationStore {
    /// The cached audio of a block.
    ///
    /// # Parameters
    ///
    /// - `key`: the block's key (recipe, block and pronunciation list).
    ///
    /// # Returns
    ///
    /// A copy of the audio, or `None`.
    pub fn cached(&self, key: &str) -> Option<BlockAudio> {
        self.cache.lock().ok()?.get(key).cloned()
    }

    /// Keeps the audio of a block.
    ///
    /// # Parameters
    ///
    /// - `key`: the block's key.
    /// - `audio`: the audio.
    pub fn keep(&self, key: String, audio: BlockAudio) {
        if let Ok(mut cache) = self.cache.lock() {
            if cache.len() >= MAX_CACHED_BLOCKS {
                cache.clear();
            }
            cache.insert(key, audio);
        }
    }

    /// Keeps the last narration, for playback and export.
    ///
    /// # Parameters
    ///
    /// - `narration`: the narration.
    pub fn set_last(&self, narration: Narration) {
        if let Ok(mut last) = self.last.lock() {
            *last = Some(narration);
        }
    }

    /// Runs work with the last narration.
    ///
    /// # Parameters
    ///
    /// - `work`: what to do with it.
    ///
    /// # Returns
    ///
    /// What `work` returns.
    ///
    /// # Errors
    ///
    /// Returns a message when there is no narration yet, or `work` fails.
    pub fn with_last<T>(
        &self,
        work: impl FnOnce(&Narration) -> Result<T, String>,
    ) -> Result<T, String> {
        let last = self
            .last
            .lock()
            .map_err(|_| "the narration stopped after an error".to_string())?;
        work(last.as_ref().ok_or("narrate the script first")?)
    }
}
