//! Mandarin text to Kokoro phonemes, as misaki's `ZHG2P` (the legacy path that Kokoro v1.0
//! uses) makes them: Arabic numbers in Chinese words, Chinese punctuation as Latin, jieba word
//! splitting, pinyin with tone numbers, and pinyin to IPA with tone arrows.
//!
//! The pinyin comes from one reading for each character. pypinyin, which misaki uses, also
//! knows the reading of whole words, so a character with several readings can differ.

mod chinese_numbers_mapper;
mod mandarin_phonemes_algorithm;
mod pinyin_ipa_mapper;
mod word_splitter_store;

pub use mandarin_phonemes_algorithm::mandarin_phonemes;
