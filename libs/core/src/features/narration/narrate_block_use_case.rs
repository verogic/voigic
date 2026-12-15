use std::collections::HashMap;

use crate::features::parler_speech::ParlerSpeaker;
use crate::features::speak::{Speaker, MAX_PHONEMES};
use crate::features::voice_recipe::VoiceRecipe;

use super::apply_direction_algorithm::{apply_gain, directed_recipe};
use super::apply_pronunciations_algorithm::{apply_pronunciations, SayPiece};
use super::assemble_narration_algorithm::assemble_narration;
use super::narration_contract::{BlockAudio, Narration, SentenceTiming};
use super::narration_error::NarrationError;
use super::parse_script_algorithm::split_clauses;
use super::pause_policy::{pause_samples, CLAUSE_PAUSE_SECONDS, SENTENCE_PAUSE_SECONDS};
use super::pronunciation_contract::{Pronunciation, PronunciationList};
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
    narrate_block_with(&mut Kokoro(speaker), recipe, block, list, number)
}

/// The speech of every piece of text of some blocks, made by Parler-TTS in batches before the
/// blocks are put together.
#[derive(Debug, Default)]
pub struct ParlerTakes {
    speech: HashMap<String, Vec<f32>>,
}

/// The key of one piece of text and its recipe in [`ParlerTakes`].
fn take_key(recipe: &VoiceRecipe, text: &str) -> String {
    format!(
        "{}\u{0}{text}",
        serde_json::to_string(recipe).unwrap_or_default()
    )
}

/// The text that Parler-TTS says for a piece of a sentence: the respellings of the pronunciation
/// list apply; IPA entries do not, because Parler-TTS reads text, not phonemes.
fn parler_text(text: &str, list: &PronunciationList) -> String {
    let respellings = PronunciationList {
        entries: list
            .entries
            .iter()
            .filter(|entry| entry.ipa().is_none())
            .cloned()
            .collect::<Vec<Pronunciation>>(),
        ..list.clone()
    };
    apply_pronunciations(text, &respellings)
        .into_iter()
        .filter_map(|piece| match piece {
            SayPiece::Text(text) => Some(text),
            SayPiece::Phonemes(_) => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Speaks every piece of text of some blocks with Parler-TTS, in batches across sentences and
/// blocks. Each sentence uses the recipe with its direction.
///
/// # Parameters
///
/// - `speaker`: the loaded Parler-TTS speaker.
/// - `recipe`: a valid Parler-TTS recipe.
/// - `blocks`: the blocks to speak.
/// - `list`: the pronunciation list; only its respellings apply.
/// - `progress`: called with the pieces done and the piece count.
///
/// # Returns
///
/// The takes, for [`narrate_block_from_takes`].
///
/// # Errors
///
/// Returns [`NarrationError::Speak`] when the model fails.
pub fn speak_parler_takes(
    speaker: &mut ParlerSpeaker,
    recipe: &VoiceRecipe,
    blocks: &[&Block],
    list: &PronunciationList,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<ParlerTakes, NarrationError> {
    let mut items: Vec<(String, VoiceRecipe)> = Vec::new();
    let mut keys = Vec::new();
    for block in blocks {
        for sentence in &block.sentences {
            let voice = sentence
                .direction
                .as_ref()
                .map_or_else(|| recipe.clone(), |d| directed_recipe(recipe, d));
            for part in &sentence.parts {
                if let SentencePart::Say(text) = part {
                    let text = parler_text(text, list);
                    let key = take_key(&voice, &text);
                    if !text.is_empty() && !keys.contains(&key) {
                        keys.push(key);
                        items.push((text, voice.clone()));
                    }
                }
            }
        }
    }
    let count = items.len();
    let speech = speaker
        .speak_recipes(&items, &mut |done| progress(done, count))
        .map_err(|e| NarrationError::Speak {
            block: 1,
            sentence: 1,
            message: e.to_string(),
        })?;
    Ok(ParlerTakes {
        speech: keys
            .into_iter()
            .zip(speech)
            .map(|(key, speech)| (key, speech.samples))
            .collect(),
    })
}

/// Puts one block together from takes that [`speak_parler_takes`] made, with the pause tags and
/// the sentence pauses, as [`narrate_block`] does.
///
/// # Parameters
///
/// - `takes`: the takes of the block's text.
/// - `recipe`: the recipe the takes were made with.
/// - `block`: the block.
/// - `list`: the pronunciation list the takes were made with.
/// - `number`: the block number, from 1, for the error messages.
///
/// # Returns
///
/// The audio of the block, with the time of each sentence.
///
/// # Errors
///
/// Returns [`NarrationError::Speak`] when a take is missing.
pub fn narrate_block_from_takes(
    takes: &ParlerTakes,
    recipe: &VoiceRecipe,
    block: &Block,
    list: &PronunciationList,
    number: usize,
) -> Result<BlockAudio, NarrationError> {
    narrate_block_with(&mut Takes(takes), recipe, block, list, number)
}

/// What says one piece of text in a block.
trait SaySource {
    /// The speech of a piece of text with a recipe.
    fn say(
        &mut self,
        recipe: &VoiceRecipe,
        text: &str,
        list: &PronunciationList,
    ) -> Result<Vec<f32>, SayFailure>;
}

/// Kokoro, which speaks each piece when the block needs it.
struct Kokoro<'a>(&'a mut Speaker);

impl SaySource for Kokoro<'_> {
    fn say(
        &mut self,
        recipe: &VoiceRecipe,
        text: &str,
        list: &PronunciationList,
    ) -> Result<Vec<f32>, SayFailure> {
        say(self.0, recipe, text, list)
    }
}

/// Parler-TTS takes made before.
struct Takes<'a>(&'a ParlerTakes);

impl SaySource for Takes<'_> {
    fn say(
        &mut self,
        recipe: &VoiceRecipe,
        text: &str,
        list: &PronunciationList,
    ) -> Result<Vec<f32>, SayFailure> {
        let text = parler_text(text, list);
        if text.is_empty() {
            return Ok(Vec::new());
        }
        self.0
            .speech
            .get(&take_key(recipe, &text))
            .cloned()
            .ok_or_else(|| SayFailure::Speak(format!("no Parler-TTS take for {text:?}")))
    }
}

/// Speaks one block with a source of speech.
fn narrate_block_with(
    source: &mut dyn SaySource,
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
                        source
                            .say(voice, text, list)
                            .map_err(|failure| match failure {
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

/// Speaks a whole script with Parler-TTS: every sentence in batches first, then block by block.
///
/// # Parameters
///
/// - `speaker`: the loaded Parler-TTS speaker.
/// - `recipe`: a valid Parler-TTS recipe.
/// - `script`: the script.
/// - `list`: the pronunciation list; only its respellings apply.
/// - `progress`: called with the pieces done and the piece count.
///
/// # Returns
///
/// The narration.
///
/// # Errors
///
/// Returns [`NarrationError::Empty`] for a script with nothing to say, or the error of the model.
pub fn narrate_script_parler(
    speaker: &mut ParlerSpeaker,
    recipe: &VoiceRecipe,
    script: &Script,
    list: &PronunciationList,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<Narration, NarrationError> {
    if script.blocks.is_empty() {
        return Err(NarrationError::Empty);
    }
    let blocks: Vec<&Block> = script.blocks.iter().collect();
    let takes = speak_parler_takes(speaker, recipe, &blocks, list, progress)?;
    let audio = blocks
        .iter()
        .enumerate()
        .map(|(index, block)| narrate_block_from_takes(&takes, recipe, block, list, index + 1))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(assemble_narration(
        &audio,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::narration::parse_script_algorithm::{parse_script, ScriptKind};

    fn recipe() -> VoiceRecipe {
        serde_json::from_str(
            r#"{ "format": "voigic.voice/3", "name": "n",
              "engine": { "id": "parler-tts", "version": "mini-1", "modelSha256": "x" },
              "language": "en-gb", "speed": 1.0,
              "parler": { "pitch": 0, "rate": 0, "expressiveness": 0, "reverberation": 0,
                "clarity": 0, "seed": 1 } }"#,
        )
        .unwrap()
    }

    #[test]
    fn says_respellings_but_not_ipa_to_parler() {
        let list: PronunciationList = serde_json::from_str(
            r#"{ "format": "voigic.pronunciations/1", "entries": [
              { "word": "pargic", "say": "/ˈpɑːdʒɪk/" }, { "word": "voigic", "say": "voy jick" } ] }"#,
        )
        .unwrap();
        assert_eq!(
            parler_text("Open pargic and voigic.", &list),
            "Open pargic and voy jick."
        );
    }

    #[test]
    fn builds_a_block_from_takes_with_its_pauses() {
        let script = parse_script("One. [1s] Two.", ScriptKind::Text);
        let block = &script.blocks[0];
        let list = PronunciationList::default();
        let mut takes = ParlerTakes::default();
        for text in ["One.", "Two."] {
            takes
                .speech
                .insert(take_key(&recipe(), text), vec![0.5; 100]);
        }
        let audio = narrate_block_from_takes(&takes, &recipe(), block, &list, 1).unwrap();
        assert_eq!(audio.sentences.len(), 2);
        assert!(audio.samples.len() > 200 + 24_000);
        let missing = narrate_block_from_takes(&ParlerTakes::default(), &recipe(), block, &list, 1);
        assert!(missing.is_err());
    }
}
