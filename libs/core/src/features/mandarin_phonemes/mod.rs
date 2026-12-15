//! Mandarin text to Kokoro phonemes, as misaki's `ZHG2P` (the legacy path that Kokoro v1.0
//! uses) makes them: Arabic numbers in Chinese words, Chinese punctuation as Latin, jieba word
//! splitting, pinyin with tone numbers, and pinyin to IPA with tone arrows.
//!
//! The pinyin of a word comes from pypinyin's word readings where they differ from the
//! characters' own readings (`word_readings.tsv`, made by `tools/make_mandarin_readings.py`),
//! and otherwise from the `pinyin` crate, one character at a time.

mod chinese_numbers_mapper;
mod mandarin_phonemes_algorithm;
mod pinyin_ipa_mapper;
mod word_readings_store;
mod word_splitter_store;

pub use mandarin_phonemes_algorithm::mandarin_phonemes;
