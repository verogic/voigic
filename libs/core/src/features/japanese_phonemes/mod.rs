//! Japanese text to Kokoro phonemes, as misaki's `JAG2P` (misaki 0.7.4, which Kokoro v1.0 uses)
//! makes them: text normalised, numbers read in kana, words and their pronunciation from
//! UniDic, neighbour words joined by misaki's word list, and kana to phonemes by misaki's table.
//!
//! misaki reads UniDic through MeCab (fugashi with unidic-lite). voigic reads the same UniDic
//! 2.1.2 through Lindera, from a dictionary that the user installs apart (about 46 MB to
//! download), because it is too large for the installer.

mod japanese_dictionary_client;
mod japanese_error;
mod japanese_numbers_mapper;
mod japanese_phonemes_algorithm;
mod japanese_phonemes_use_case;
mod kana_phonemes_mapper;
mod word_list_store;

pub use japanese_error::JapaneseError;
pub use japanese_phonemes_use_case::{
    japanese_dictionary_folder, japanese_phonemes, JAPANESE_DICTIONARY_RUNTIME,
};
