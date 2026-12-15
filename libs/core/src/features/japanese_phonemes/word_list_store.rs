use std::collections::HashSet;
use std::sync::OnceLock;

/// misaki's `ja_words.txt` (misaki 0.7.4, Apache-2.0): the words that misaki keeps together
/// when the dictionary splits them.
const WORDS: &str = include_str!("ja_words.txt");

/// Whether misaki knows `text` as one word.
///
/// # Parameters
///
/// - `text`: the joined surfaces of neighbour words.
///
/// # Returns
///
/// `true` when the word list has it.
pub(super) fn is_word(text: &str) -> bool {
    static LIST: OnceLock<HashSet<&'static str>> = OnceLock::new();
    LIST.get_or_init(|| WORDS.lines().map(str::trim).collect())
        .contains(text)
}
