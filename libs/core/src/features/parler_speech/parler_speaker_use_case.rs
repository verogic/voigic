use std::path::{Path, PathBuf};

use crate::features::speak::{Speech, SAMPLE_RATE};
use crate::features::voice_recipe::{ParlerVoice, VoiceRecipe};
use crate::features::voice_transform::transform_voice;
use crate::integrations::hf_tokenizer::TextTokenizer;
use crate::integrations::onnx_runtime::{
    ParlerDevice, ParlerModel, PARLER_CODEBOOKS, PARLER_SAMPLE_RATE, PARLER_VOCABULARY,
};

use super::parler_description_mapper::parler_description;
use super::parler_error::ParlerError;
use super::parler_length_policy::{longest_seconds, plausible_length};
use super::parler_sampling_algorithm::{SentenceCodes, SplitMix64};
use super::speech_rate_algorithm::downsample;

/// The sampling temperature. 1.0 (the model default) breaks sentences up more often.
const TEMPERATURE: f32 = 0.7;
/// The most decoder steps of one sentence: about 30 seconds.
const MAX_STEPS: usize = 2580;
/// The audio frames in one second of speech.
const FRAMES_PER_SECOND: f64 = 86.0;
/// How many times voigic makes a sentence again when its length is not plausible.
const RETRIES: u32 = 2;
/// The loudness of every sentence, as root mean square.
const TARGET_RMS: f32 = 0.08;
/// The highest peak after the loudness change.
const PEAK: f32 = 0.99;

/// How much faster one speaking rate step is: a recipe or direction speed becomes rate steps.
const RATE_STEP: f64 = 1.15;

/// The voice of a recipe with its speed turned into speaking rate steps, because Parler-TTS
/// takes the speed from its description.
///
/// # Parameters
///
/// - `recipe`: a valid Parler-TTS recipe.
///
/// # Returns
///
/// The voice, or `None` when the recipe has no Parler-TTS voice.
pub fn recipe_voice(recipe: &VoiceRecipe) -> Option<ParlerVoice> {
    let mut voice = recipe.parler.clone()?;
    let steps = (recipe.speed.ln() / RATE_STEP.ln()).round() as i8;
    voice.rate = voice.rate.saturating_add(steps).clamp(-3, 3);
    Some(voice)
}

/// The files a Parler-TTS speaker needs.
#[derive(Debug, Clone)]
pub struct ParlerSpeakerFiles {
    /// The folder of the model files.
    pub folder: PathBuf,
    /// The ONNX Runtime library file: the DirectML build runs on the graphics card.
    pub onnx_runtime: PathBuf,
}

/// One sentence to speak and its voice.
#[derive(Debug, Clone)]
pub struct ParlerLine {
    /// The text.
    pub text: String,
    /// The voice.
    pub voice: ParlerVoice,
}

/// Parler-TTS, loaded once, ready to speak sentences in batches.
pub struct ParlerSpeaker {
    model: ParlerModel,
    tokenizer: TextTokenizer,
    model_sha256: String,
}

/// The seed of one sentence: the voice seed, the text and the attempt, so the same sentence of
/// the same voice always gets the same random choices.
fn line_seed(line: &ParlerLine, attempt: u32) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in line.text.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    let mut random = SplitMix64(hash ^ u64::from(line.voice.seed) ^ (u64::from(attempt) << 40));
    (random.next_unit() * (1_u64 << 53) as f64) as u64
}

/// Sets the loudness of a sentence, then lowers it again when its peak would pass [`PEAK`].
fn level(samples: &mut [f32]) {
    let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt();
    let peak = samples.iter().fold(0.0_f32, |p, s| p.max(s.abs()));
    if rms <= 0.0 || peak <= 0.0 {
        return;
    }
    let factor = (TARGET_RMS / rms).min(PEAK / peak);
    for sample in samples {
        *sample *= factor;
    }
}

impl ParlerSpeaker {
    /// Loads the tokenizer and the model.
    ///
    /// # Parameters
    ///
    /// - `files`: the model folder and the ONNX Runtime library.
    ///
    /// # Returns
    ///
    /// The speaker.
    ///
    /// # Errors
    ///
    /// Returns [`ParlerError::Missing`] when the folder has no model, or another
    /// [`ParlerError`] when a file does not load.
    pub fn open(files: &ParlerSpeakerFiles) -> Result<Self, ParlerError> {
        let model_sha256 = parler_model_sha256(&files.folder)?;
        let tokenizer = TextTokenizer::open(&files.folder.join("tokenizer.json"))
            .map_err(|e| ParlerError::Tokenizer(e.to_string()))?;
        let model = ParlerModel::load(&files.onnx_runtime, &files.folder)
            .map_err(|e| ParlerError::Model(e.to_string()))?;
        Ok(Self {
            model,
            tokenizer,
            model_sha256,
        })
    }

    /// The sha256 of the model's manifest, which names the sha256 of every model file.
    ///
    /// # Returns
    ///
    /// The sha256 in lower-case hex.
    pub fn model_sha256(&self) -> &str {
        &self.model_sha256
    }

    /// Where the model runs.
    ///
    /// # Returns
    ///
    /// The graphics card or the processor.
    pub fn device(&self) -> ParlerDevice {
        self.model.device()
    }

    /// How many sentences one batch holds: many on a graphics card, few on the processor.
    ///
    /// # Returns
    ///
    /// The batch size.
    pub fn batch_size(&self) -> usize {
        match self.device() {
            ParlerDevice::Gpu | ParlerDevice::CoreMl => 16,
            ParlerDevice::Cpu => 4,
        }
    }

    /// Speaks sentences in batches. A sentence whose length does not fit its words is made
    /// again with another seed, at most [`RETRIES`] times.
    ///
    /// # Parameters
    ///
    /// - `lines`: the sentences and their voices.
    /// - `progress`: called with the number of sentences done.
    ///
    /// # Returns
    ///
    /// The speech of each sentence, in order: mono `f32` samples at
    /// [`crate::features::speak::SAMPLE_RATE`], all at the same loudness.
    ///
    /// # Errors
    ///
    /// Returns [`ParlerError`] when the model fails.
    pub fn speak(
        &mut self,
        lines: &[ParlerLine],
        progress: &mut dyn FnMut(usize),
    ) -> Result<Vec<Vec<f32>>, ParlerError> {
        let mut speech: Vec<Option<Vec<f32>>> = vec![None; lines.len()];
        let mut waiting: Vec<usize> = (0..lines.len()).collect();
        for attempt in 0..=RETRIES {
            // Sentences of similar length share a batch, so that few steps are wasted.
            waiting.sort_by_key(|&i| lines[i].text.len());
            let mut again = Vec::new();
            for group in waiting.chunks(self.batch_size()) {
                let made = self.speak_batch(lines, group, attempt)?;
                for (&index, samples) in group.iter().zip(made) {
                    let seconds = samples.len() as f64 / f64::from(SAMPLE_RATE);
                    let line = &lines[index];
                    if !plausible_length(&line.text, seconds, line.voice.rate) && attempt < RETRIES
                    {
                        again.push(index);
                    }
                    speech[index] = Some(samples);
                }
                progress(speech.iter().filter(|s| s.is_some()).count() - again.len());
            }
            if again.is_empty() {
                break;
            }
            waiting = again;
        }
        Ok(speech.into_iter().map(Option::unwrap_or_default).collect())
    }

    /// Speaks sentences, each with its own recipe: the speed of a recipe becomes speaking rate
    /// steps, and its transformers apply after the model.
    ///
    /// # Parameters
    ///
    /// - `items`: the text of each sentence and its valid Parler-TTS recipe.
    /// - `progress`: called with the number of sentences done.
    ///
    /// # Returns
    ///
    /// The speech of each sentence, in order.
    ///
    /// # Errors
    ///
    /// Returns [`ParlerError::Model`] when a recipe has no Parler-TTS voice or the model fails.
    pub fn speak_recipes(
        &mut self,
        items: &[(String, VoiceRecipe)],
        progress: &mut dyn FnMut(usize),
    ) -> Result<Vec<Speech>, ParlerError> {
        let lines = items
            .iter()
            .map(|(text, recipe)| {
                recipe_voice(recipe)
                    .map(|voice| ParlerLine {
                        text: text.clone(),
                        voice,
                    })
                    .ok_or_else(|| {
                        ParlerError::Model(format!(
                            "the recipe {} has no Parler-TTS voice",
                            recipe.name
                        ))
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let speech = self.speak(&lines, progress)?;
        Ok(speech
            .into_iter()
            .zip(items)
            .map(|(samples, (_, recipe))| {
                let samples = match &recipe.transformers {
                    Some(t) => transform_voice(&samples, SAMPLE_RATE, t, None),
                    None => samples,
                };
                Speech {
                    samples,
                    sample_rate: SAMPLE_RATE,
                    phonemes: String::new(),
                }
            })
            .collect())
    }

    /// Speaks one batch of sentences.
    fn speak_batch(
        &mut self,
        lines: &[ParlerLine],
        group: &[usize],
        attempt: u32,
    ) -> Result<Vec<Vec<f32>>, ParlerError> {
        let model_error = |e: crate::integrations::onnx_runtime::OnnxRuntimeError| {
            ParlerError::Model(e.to_string())
        };
        let mut descriptions = Vec::with_capacity(group.len());
        let mut prompts = Vec::with_capacity(group.len());
        for &index in group {
            let line = &lines[index];
            let ids = |text: &str| {
                self.tokenizer
                    .ids(text)
                    .map_err(|e| ParlerError::Tokenizer(e.to_string()))
            };
            descriptions.push(ids(&parler_description(&line.voice))?);
            prompts.push(ids(&line.text)?);
        }
        let limit = |index: usize| {
            let line = &lines[index];
            ((longest_seconds(&line.text, line.voice.rate) * FRAMES_PER_SECOND) as usize
                + PARLER_CODEBOOKS)
                .min(MAX_STEPS)
        };
        let mut sentences: Vec<SentenceCodes> = group
            .iter()
            .map(|&index| SentenceCodes::new(line_seed(&lines[index], attempt), limit(index)))
            .collect();
        let width = PARLER_CODEBOOKS * PARLER_VOCABULARY;
        let mut scores = self
            .model
            .begin(&descriptions, &prompts)
            .map_err(model_error)?;
        // Each sentence ends at its own limit, so a sentence that rambles does not hold the batch.
        for _ in 0..MAX_STEPS {
            let codes: Vec<i64> = sentences
                .iter_mut()
                .enumerate()
                .flat_map(|(i, sentence)| {
                    sentence.choose(&scores[i * width..(i + 1) * width], TEMPERATURE)
                })
                .collect();
            if sentences.iter().all(SentenceCodes::done) {
                break;
            }
            scores = self.model.next(&codes).map_err(model_error)?;
        }
        self.model.finish();
        sentences
            .iter()
            .map(|sentence| {
                let (codes, frames) = sentence.audio_codes();
                if frames == 0 {
                    return Ok(Vec::new());
                }
                let audio = self.model.decode(&codes, frames).map_err(model_error)?;
                let mut samples = downsample(&audio, PARLER_SAMPLE_RATE, SAMPLE_RATE);
                level(&mut samples);
                Ok(samples)
            })
            .collect()
    }
}

/// The sha256 that a recipe names for a Parler-TTS model: the sha256 of its manifest, which
/// names the sha256 of every model file. Reading it does not load the model.
///
/// # Parameters
///
/// - `folder`: the model folder.
///
/// # Returns
///
/// The sha256 in lower-case hex.
///
/// # Errors
///
/// Returns [`ParlerError::Missing`] when the folder has no manifest.
pub fn parler_model_sha256(folder: &Path) -> Result<String, ParlerError> {
    use sha2::{Digest, Sha256};
    let bytes = std::fs::read(folder.join("manifest.json")).map_err(|_| ParlerError::Missing)?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

/// The folder of an installed Parler-TTS model, if it holds a manifest.
///
/// # Parameters
///
/// - `folder`: the folder to check.
///
/// # Returns
///
/// Whether the folder holds a model.
pub fn is_parler_folder(folder: &Path) -> bool {
    folder.join("manifest.json").is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, seed: u32) -> ParlerLine {
        ParlerLine {
            text: text.into(),
            voice: ParlerVoice {
                speaker: Some("Jon".into()),
                gender: None,
                pitch: 0,
                rate: 0,
                expressiveness: 0,
                reverberation: 0,
                clarity: 3,
                seed,
            },
        }
    }

    #[test]
    fn gives_each_sentence_and_attempt_its_own_repeatable_seed() {
        let a = line("Hello there.", 7);
        assert_eq!(line_seed(&a, 0), line_seed(&a, 0));
        assert_ne!(line_seed(&a, 0), line_seed(&a, 1));
        assert_ne!(line_seed(&a, 0), line_seed(&line("Hello there!", 7), 0));
        assert_ne!(line_seed(&a, 0), line_seed(&line("Hello there.", 8), 0));
    }

    #[test]
    fn turns_the_recipe_speed_into_rate_steps() {
        let recipe: VoiceRecipe = serde_json::from_str(
            r#"{ "format": "voigic.voice/3", "name": "n",
              "engine": { "id": "parler-tts", "version": "mini-1", "modelSha256": "x" },
              "language": "en-gb", "speed": 1.32, "pitchSemitones": 0,
              "parler": { "pitch": 0, "rate": 2, "expressiveness": 0, "reverberation": 0,
                "clarity": 0, "seed": 1 } }"#,
        )
        .unwrap();
        assert_eq!(recipe_voice(&recipe).unwrap().rate, 3);
        let slow = VoiceRecipe {
            speed: 0.76,
            ..recipe
        };
        assert_eq!(recipe_voice(&slow).unwrap().rate, 0);
    }

    #[test]
    fn levels_every_sentence_and_keeps_the_peak() {
        let mut quiet: Vec<f32> = (0..1000).map(|n| (n as f32 * 0.1).sin() * 0.01).collect();
        level(&mut quiet);
        let rms = (quiet.iter().map(|s| s * s).sum::<f32>() / 1000.0).sqrt();
        assert!((rms - TARGET_RMS).abs() < 0.005);
        let mut spiky = vec![0.0_f32; 1000];
        spiky[10] = 0.5;
        level(&mut spiky);
        assert!((spiky[10] - PEAK).abs() < 1e-6);
    }
}
