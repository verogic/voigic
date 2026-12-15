use std::collections::HashMap;
use std::sync::OnceLock;

/// The words of jieba's dictionary whose pypinyin reading differs from the reading of their
/// characters one by one, made by `tools/make_mandarin_readings.py`.
const WORD_READINGS: &str = include_str!("word_readings.tsv");

/// The reading of a whole word, when it differs from its characters' readings.
///
/// # Parameters
///
/// - `word`: a word of Chinese characters.
///
/// # Returns
///
/// One pinyin syllable with a tone number for each character, or `None`.
pub(super) fn word_reading(word: &str) -> Option<&'static [&'static str]> {
    static READINGS: OnceLock<HashMap<&'static str, Vec<&'static str>>> = OnceLock::new();
    READINGS
        .get_or_init(|| {
            WORD_READINGS
                .lines()
                .filter_map(|line| line.split_once('\t'))
                .map(|(word, reading)| (word, reading.split(' ').collect()))
                .collect()
        })
        .get(word)
        .map(Vec::as_slice)
}
