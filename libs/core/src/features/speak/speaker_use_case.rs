use std::path::PathBuf;

use crate::features::voice_blend::{blend_recipe, VoicePack, VoiceTable};
use crate::features::voice_recipe::{BlendEntry, Language, Melody, MelodySource, VoiceRecipe};
use crate::features::voice_transform::transform_voice;
use crate::integrations::espeak_ng::EspeakNg;
use crate::integrations::onnx_runtime::KokoroModel;

use super::model_checksum_use_case::file_sha256;
use super::phonemize_use_case::phonemize;
use super::speak_error::SpeakError;
use super::speech_contract::{Speech, SAMPLE_RATE};
use super::tokenize_phonemes_algorithm::tokenize_phonemes;
use super::trim_silence_algorithm::trim_silence;

/// The most phonemes that Kokoro v1.0 takes in one run.
pub const MAX_PHONEMES: usize = 510;

/// The files and programs a speaker needs.
#[derive(Debug, Clone)]
pub struct SpeakerFiles {
    /// The model file (`kokoro-v1.0.onnx`).
    pub model: PathBuf,
    /// The voice file (`voices-v1.0.bin`).
    pub voices: PathBuf,
    /// The ONNX Runtime library file.
    pub onnx_runtime: PathBuf,
    /// The espeak-ng program.
    pub espeak: EspeakNg,
}

/// Kokoro, loaded once, ready to speak blocks.
pub struct Speaker {
    model: KokoroModel,
    voices: VoicePack,
    espeak: EspeakNg,
    model_sha256: String,
}

impl Speaker {
    /// Loads the model and the voices, and computes the sha256 of the model file.
    ///
    /// # Parameters
    ///
    /// - `files`: the files and programs.
    ///
    /// # Returns
    ///
    /// The speaker.
    ///
    /// # Errors
    ///
    /// Returns [`SpeakError`] when a file does not load.
    pub fn open(files: SpeakerFiles) -> Result<Self, SpeakError> {
        let model_sha256 = file_sha256(&files.model).map_err(SpeakError::ModelRead)?;
        let voices = VoicePack::open(&files.voices)?;
        let model = KokoroModel::load(&files.onnx_runtime, &files.model)
            .map_err(|e| SpeakError::Model(e.to_string()))?;
        Ok(Self {
            model,
            voices,
            espeak: files.espeak,
            model_sha256,
        })
    }

    /// The sha256 of the loaded model file.
    ///
    /// # Returns
    ///
    /// The sha256 in lower-case hex.
    pub fn model_sha256(&self) -> &str {
        &self.model_sha256
    }

    /// The voices of the voice file.
    ///
    /// # Returns
    ///
    /// The voice pack.
    pub fn voices(&self) -> &VoicePack {
        &self.voices
    }

    /// Speaks one block of text with a recipe, as kokoro-onnx's `create` with the blend, the
    /// language, the speed and the silence trim.
    ///
    /// # Parameters
    ///
    /// - `text`: the block, at most [`MAX_PHONEMES`] phonemes long.
    /// - `recipe`: a valid recipe.
    ///
    /// # Returns
    ///
    /// The speech.
    ///
    /// # Errors
    ///
    /// Returns [`SpeakError`] when the model is not the recipe's, a voice is missing, espeak-ng
    /// fails, the block is too long or the model fails.
    pub fn speak(&mut self, text: &str, recipe: &VoiceRecipe) -> Result<Speech, SpeakError> {
        let phonemes = self.phonemize(text, recipe.language)?;
        self.speak_recipe_phonemes(&phonemes, recipe)
    }

    /// Turns text into Kokoro phonemes with espeak-ng, as [`Speaker::speak`] does.
    ///
    /// # Parameters
    ///
    /// - `text`: the text.
    /// - `language`: the pronunciation.
    ///
    /// # Returns
    ///
    /// The phonemes.
    ///
    /// # Errors
    ///
    /// Returns [`SpeakError::Phonemes`] when espeak-ng fails or the Japanese dictionary is missing.
    pub fn phonemize(&self, text: &str, language: Language) -> Result<String, SpeakError> {
        phonemize(&self.espeak, text, language).map_err(|e| SpeakError::Phonemes(e.to_string()))
    }

    /// Speaks phonemes with a recipe: its blend, its speed, the silence trim and its voice
    /// transformers. A voice melody speaks the phonemes a second time with its voice. Narration uses
    /// it to mix espeak-ng's phonemes with the IPA of a pronunciation list.
    ///
    /// # Parameters
    ///
    /// - `phonemes`: the phonemes, at most [`MAX_PHONEMES`] characters.
    /// - `recipe`: a valid recipe.
    ///
    /// # Returns
    ///
    /// The speech.
    ///
    /// # Errors
    ///
    /// Returns [`SpeakError`] when the model is not the recipe's, a voice is missing, the
    /// phonemes are too long or the model fails.
    pub fn speak_recipe_phonemes(
        &mut self,
        phonemes: &str,
        recipe: &VoiceRecipe,
    ) -> Result<Speech, SpeakError> {
        if recipe.engine.model_sha256 != self.model_sha256 {
            return Err(SpeakError::ModelMismatch {
                expected: recipe.engine.model_sha256.clone(),
                actual: self.model_sha256.clone(),
            });
        }
        let voice = blend_recipe(&self.voices, recipe)?;
        let mut speech = self.speak_phonemes(phonemes, &voice, recipe.speed as f32, true)?;
        if let Some(transformers) = &recipe.transformers {
            let mask = match &transformers.melody {
                Some(Melody {
                    source: MelodySource::Voice,
                    voice: Some(mask_voice),
                    ..
                }) => {
                    // The other voice speaks the same phonemes, and lends its pitch line.
                    let mask_recipe = VoiceRecipe {
                        blend: vec![BlendEntry {
                            voice: mask_voice.clone(),
                            weight: 1.0,
                        }],
                        transformers: None,
                        ..recipe.clone()
                    };
                    let mask_table = blend_recipe(&self.voices, &mask_recipe)?;
                    Some(self.speak_phonemes(phonemes, &mask_table, recipe.speed as f32, true)?)
                }
                _ => None,
            };
            speech.samples = transform_voice(
                &speech.samples,
                speech.sample_rate,
                transformers,
                mask.as_ref().map(|mask| mask.samples.as_slice()),
            );
        }
        Ok(speech)
    }

    /// Speaks phonemes with a voice table.
    ///
    /// # Parameters
    ///
    /// - `phonemes`: the phonemes, at most [`MAX_PHONEMES`] characters after the spaces are
    ///   made single.
    /// - `voice`: the voice table.
    /// - `speed`: the speed, from 0.5 to 2.0.
    /// - `trim`: true to remove the silence at both ends.
    ///
    /// # Returns
    ///
    /// The speech.
    ///
    /// # Errors
    ///
    /// Returns [`SpeakError`] when the block is too long, has no known phoneme, or the model
    /// fails.
    pub fn speak_phonemes(
        &mut self,
        phonemes: &str,
        voice: &VoiceTable,
        speed: f32,
        trim: bool,
    ) -> Result<Speech, SpeakError> {
        let phonemes = phonemes.split_whitespace().collect::<Vec<_>>().join(" ");
        let count = phonemes.chars().count();
        if count > MAX_PHONEMES {
            return Err(SpeakError::TooLong {
                count,
                max: MAX_PHONEMES,
            });
        }
        let tokens = tokenize_phonemes(&phonemes);
        if tokens.is_empty() {
            return Err(SpeakError::NoPhonemes);
        }
        let mut samples = self
            .model
            .infer(&tokens, voice.style_for(tokens.len()), speed)
            .map_err(|e| SpeakError::Model(e.to_string()))?;
        if trim {
            let (start, end) = trim_silence(&samples);
            samples.truncate(end);
            samples.drain(..start);
        }
        Ok(Speech {
            samples,
            sample_rate: SAMPLE_RATE,
            phonemes,
        })
    }
}
