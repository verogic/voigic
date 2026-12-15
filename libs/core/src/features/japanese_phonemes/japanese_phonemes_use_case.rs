use std::path::PathBuf;

use crate::features::runtime_install::{home_folder, managed_program};

use super::japanese_dictionary_client::JapaneseDictionary;
use super::japanese_error::JapaneseError;
use super::japanese_phonemes_algorithm::{normalise, phonemes_of_words};

/// The runtime name of the Japanese dictionary in `runtime_downloads.json`.
pub const JAPANESE_DICTIONARY_RUNTIME: &str = "japanese-dictionary";

/// The folder of the installed Japanese dictionary, if any.
///
/// # Returns
///
/// The folder with Lindera's `metadata.json`, or `None`.
pub fn japanese_dictionary_folder() -> Option<PathBuf> {
    let program = managed_program(&home_folder()?, JAPANESE_DICTIONARY_RUNTIME)?;
    program.parent().map(PathBuf::from)
}

/// Turns one line of Japanese text into Kokoro phonemes, as misaki's `JAG2P` does with MeCab and
/// UniDic.
///
/// # Parameters
///
/// - `line`: one line of Japanese text.
///
/// # Returns
///
/// The phonemes.
///
/// # Errors
///
/// Returns [`JapaneseError`] when the Japanese dictionary is missing or cannot be read.
pub fn japanese_phonemes(line: &str) -> Result<String, JapaneseError> {
    let folder = japanese_dictionary_folder().ok_or(JapaneseError::DictionaryMissing)?;
    let dictionary = JapaneseDictionary::open(&folder)?;
    let text = normalise(line);
    Ok(phonemes_of_words(&dictionary.words(&text)?))
}
