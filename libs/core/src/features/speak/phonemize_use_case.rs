use crate::features::mandarin_phonemes::mandarin_phonemes;
use crate::features::voice_recipe::Language;
use crate::integrations::espeak_ng::{EspeakNg, EspeakNgError};

use super::espeak_output_mapper::chunk_phonemes;
use super::punctuation_chunks_algorithm::{inline_groups, restore, split_at_marks, split_group};
use super::tokenize_phonemes_algorithm::known_phonemes;

/// Turns text into Kokoro phonemes as kokoro-onnx does with phonemizer: punctuation kept, stress
/// marks kept, only the characters Kokoro knows, and single spaces. Mandarin uses misaki's rules
/// in place of espeak-ng.
///
/// # Parameters
///
/// - `espeak`: the espeak-ng program.
/// - `text`: the text of one block.
/// - `language`: the pronunciation.
///
/// # Returns
///
/// The phonemes.
///
/// # Errors
///
/// Returns [`EspeakNgError`] when espeak-ng cannot run or fails.
pub fn phonemize(
    espeak: &EspeakNg,
    text: &str,
    language: Language,
) -> Result<String, EspeakNgError> {
    let text = text.trim().trim_matches(['\r', '\n']);
    let mut lines = Vec::new();
    for line in text.split('\n').map(|line| line.trim_end_matches('\r')) {
        lines.push(match language {
            Language::Mandarin => mandarin_phonemes(line),
            _ => phonemize_line(espeak, line, language.code())?,
        });
    }
    let phonemes = known_phonemes(&lines.join("\n"));
    Ok(phonemes.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn phonemize_line(espeak: &EspeakNg, line: &str, voice: &str) -> Result<String, EspeakNgError> {
    let (chunks, parts) = split_at_marks(line);
    let mut phonemes = chunks
        .iter()
        .map(|chunk| espeak.to_ipa(chunk, voice).map(|raw| chunk_phonemes(&raw)))
        .collect::<Result<Vec<_>, _>>()?;
    for group in inline_groups(&parts) {
        let whole: Vec<&str> = group.iter().map(|i| chunks[*i].as_str()).collect();
        let together = chunk_phonemes(&espeak.to_ipa(&whole.join(" "), voice)?);
        let alone: Vec<&str> = group.iter().map(|i| phonemes[*i].as_str()).collect();
        if let Some(split) = split_group(&alone, &together) {
            for (index, part) in group.iter().zip(split) {
                phonemes[*index] = part;
            }
        }
    }
    Ok(restore(&parts, &phonemes))
}
