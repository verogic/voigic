use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use super::npy_mapper::f32_array_from_npy;
use super::voice_blend_error::VoiceBlendError;
use super::voice_table_model::{VoiceTable, STYLE_WIDTH};

/// The voices of a Kokoro voice file (`voices-v1.0.bin`, a numpy `.npz` archive).
#[derive(Debug, Clone)]
pub struct VoicePack {
    voices: BTreeMap<String, VoiceTable>,
}

impl VoicePack {
    /// Reads every voice of a voice file.
    ///
    /// # Parameters
    ///
    /// - `path`: the voice file.
    ///
    /// # Returns
    ///
    /// The voices by name.
    ///
    /// # Errors
    ///
    /// Returns [`VoiceBlendError`] when the file cannot be read or a voice has the wrong shape.
    pub fn open(path: &Path) -> Result<Self, VoiceBlendError> {
        let read_error = |message: String| VoiceBlendError::Read {
            path: path.to_path_buf(),
            message,
        };
        let file = std::fs::File::open(path).map_err(|e| read_error(e.to_string()))?;
        let mut archive = zip::ZipArchive::new(file).map_err(|e| read_error(e.to_string()))?;
        let mut voices = BTreeMap::new();
        for index in 0..archive.len() {
            let mut entry = archive
                .by_index(index)
                .map_err(|e| read_error(e.to_string()))?;
            let Some(voice) = entry.name().strip_suffix(".npy").map(str::to_owned) else {
                continue;
            };
            let mut bytes = Vec::with_capacity(entry.size() as usize);
            entry
                .read_to_end(&mut bytes)
                .map_err(|e| read_error(e.to_string()))?;
            let shape_error = |message: String| VoiceBlendError::Shape {
                voice: voice.clone(),
                message,
            };
            let (shape, values) = f32_array_from_npy(&bytes).map_err(shape_error)?;
            if shape.last() != Some(&STYLE_WIDTH) {
                return Err(shape_error(format!(
                    "shape {shape:?} does not end in {STYLE_WIDTH}"
                )));
            }
            let table =
                VoiceTable::from_values(values).ok_or_else(|| shape_error("no rows".into()))?;
            voices.insert(voice, table);
        }
        Ok(Self { voices })
    }

    /// Finds a voice by name.
    ///
    /// # Parameters
    ///
    /// - `name`: the voice name, such as `bf_emma`.
    ///
    /// # Returns
    ///
    /// The voice table.
    ///
    /// # Errors
    ///
    /// Returns [`VoiceBlendError::UnknownVoice`] when the file has no such voice.
    pub fn voice(&self, name: &str) -> Result<&VoiceTable, VoiceBlendError> {
        self.voices
            .get(name)
            .ok_or_else(|| VoiceBlendError::UnknownVoice(name.to_owned()))
    }

    /// The names of all voices, in alphabetical order.
    ///
    /// # Returns
    ///
    /// The names.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.voices.keys().map(String::as_str)
    }
}
