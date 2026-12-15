use crate::features::speak::{Speaker, MAX_PHONEMES};
use crate::features::voice_recipe::VoiceRecipe;

use super::apply_direction_algorithm::{apply_gain, directed_recipe};
use super::apply_pronunciations_algorithm::{apply_pronunciations, SayPiece};
use super::assemble_narration_algorithm::assemble_narration;
use super::narration_contract::{BlockAudio, Narration, SentenceTiming};
use super::narration_error::NarrationError;
use super::parse_script_algorithm::split_clauses;
use super::pause_policy::{pause_samples, CLAUSE_PAUSE_SECONDS, SENTENCE_PAUSE_SECONDS};
use super::pronunciation_contract::PronunciationList;
use super::script_contract::{Block, Script, SentencePart};

/// Speaks one block: each sentence with the recipe and the pronunciation list, the pause tags,
/// and a sentence pause after each sentence except the last.
///
/// # Parameters
///
/// - `speaker`: the loaded speaker.
/// - `recipe`: a valid recipe.
/// - `block`: the block.
/// - `list`: the pronunciation list.
/// - `number`: the block number, from 1, for the error messages.
///
/// # Returns
///
/// The audio of the block, with the time of each sentence.
///
/// # Errors
///
/// Returns [`NarrationError`] when a sentence is too long even at its commas, or speaking fails.
pub fn narrate_block(
    speaker: &mut Speaker,
    recipe: &VoiceRecipe,
    block: &Block,
    list: &PronunciationList,
    number: usize,
) -> Result<BlockAudio, NarrationError> {
    let sample_rate = crate::features::speak::SAMPLE_RATE;
    let mut samples: Vec<f32> = Vec::new();
    let mut sentences = Vec::with_capacity(block.sentences.len());
    for (index, sentence) in block.sentences.iter().enumerate() {
        if index > 0 {
            samples.resize(
                samples.len() + pause_samples(SENTENCE_PAUSE_SECONDS, sample_rate),
                0.0,
            );
        }
        let directed = sentence
            .direction
            .as_ref()
            .map(|direction| directed_recipe(recipe, direction));
        let voice = directed.as_ref().unwrap_or(recipe);
        let gain_db = sentence.direction.as_ref().map_or(0.0, |d| d.gain_db);
        let mut start = None;
        let mut end = samples.len();
        for part in &sentence.parts {
            match part {
                SentencePart::Pause(seconds) => {
                    samples.resize(samples.len() + pause_samples(*seconds, sample_rate), 0.0);
                }
                SentencePart::Say(text) => {
                    let mut audio =
                        say(speaker, voice, text, list).map_err(|failure| match failure {
                            SayFailure::TooLong => NarrationError::SentenceTooLong {
                                block: number,
                                sentence: index + 1,
                            },
                            SayFailure::Speak(message) => NarrationError::Speak {
                                block: number,
                                sentence: index + 1,
                                message,
                            },
                        })?;
                    apply_gain(&mut audio, gain_db);
                    start.get_or_insert(samples.len());
                    samples.extend_from_slice(&audio);
                    end = samples.len();
                }
            }
        }
        let start = start.unwrap_or(end);
        sentences.push(SentenceTiming {
            text: sentence.text(),
            start,
            end,
        });
    }
    Ok(BlockAudio {
        samples,
        sample_rate,
        sentences,
    })
}

/// Speaks a whole script, block by block.
///
/// # Parameters
///
/// - `speaker`: the loaded speaker.
/// - `recipe`: a valid recipe.
/// - `script`: the script.
/// - `list`: the pronunciation list.
/// - `on_block`: called before each block with its number (from 1) and the block count; it
///   returns `false` to stop.
///
/// # Returns
///
/// The narration.
///
/// # Errors
///
/// Returns [`NarrationError::Empty`] for a script with nothing to say,
/// [`NarrationError::Cancelled`] when `on_block` stops it, or the error of a block.
pub fn narrate_script(
    speaker: &mut Speaker,
    recipe: &VoiceRecipe,
    script: &Script,
    list: &PronunciationList,
    on_block: &mut dyn FnMut(usize, usize) -> bool,
) -> Result<Narration, NarrationError> {
    if script.blocks.is_empty() {
        return Err(NarrationError::Empty);
    }
    let count = script.blocks.len();
    let mut blocks = Vec::with_capacity(count);
    for (index, block) in script.blocks.iter().enumerate() {
        if !on_block(index + 1, count) {
            return Err(NarrationError::Cancelled);
        }
        blocks.push(narrate_block(speaker, recipe, block, list, index + 1)?);
    }
    Ok(assemble_narration(
        &blocks,
        crate::features::speak::SAMPLE_RATE,
    ))
}

/// Why one piece of text was not said.
enum SayFailure {
    TooLong,
    Speak(String),
}

/// Speaks one piece of text. A text too long for one model run is split at its clauses.
fn say(
    speaker: &mut Speaker,
    recipe: &VoiceRecipe,
    text: &str,
    list: &PronunciationList,
) -> Result<Vec<f32>, SayFailure> {
    let phonemes = phonemes_for(speaker, recipe, text, list)?;
    if phonemes.chars().count() <= MAX_PHONEMES {
        return speak(speaker, recipe, &phonemes);
    }
    let clauses = split_clauses(text);
    if clauses.len() < 2 {
        return Err(SayFailure::TooLong);
    }
    let gap = pause_samples(CLAUSE_PAUSE_SECONDS, crate::features::speak::SAMPLE_RATE);
    let mut samples = Vec::new();
    for (index, clause) in clauses.iter().enumerate() {
        let phonemes = phonemes_for(speaker, recipe, clause, list)?;
        if phonemes.chars().count() > MAX_PHONEMES {
            return Err(SayFailure::TooLong);
        }
        if index > 0 {
            samples.resize(samples.len() + gap, 0.0);
        }
        samples.extend(speak(speaker, recipe, &phonemes)?);
    }
    Ok(samples)
}

/// The phonemes of a text, with the pronunciation list applied, with single spaces.
fn phonemes_for(
    speaker: &Speaker,
    recipe: &VoiceRecipe,
    text: &str,
    list: &PronunciationList,
) -> Result<String, SayFailure> {
    let mut parts = Vec::new();
    for piece in apply_pronunciations(text, list) {
        match piece {
            SayPiece::Text(text) => parts.push(
                speaker
                    .phonemize(&text, recipe.language)
                    .map_err(|e| SayFailure::Speak(e.to_string()))?,
            ),
            SayPiece::Phonemes(ipa) => parts.push(ipa),
        }
    }
    Ok(parts
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" "))
}

/// Speaks phonemes with the recipe.
fn speak(
    speaker: &mut Speaker,
    recipe: &VoiceRecipe,
    phonemes: &str,
) -> Result<Vec<f32>, SayFailure> {
    speaker
        .speak_recipe_phonemes(phonemes, recipe)
        .map(|speech| speech.samples)
        .map_err(|e| SayFailure::Speak(e.to_string()))
}
