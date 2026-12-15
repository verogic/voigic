use pinyin::ToPinyin;

use super::chinese_numbers_mapper::chinese_numbers;
use super::pinyin_ipa_mapper::pinyin_ipa;
use super::word_readings_store::word_reading;
use super::word_splitter_store::word_splitter;

/// Chinese punctuation and brackets, and the Latin text that misaki puts for each.
const PUNCTUATION: [(&str, &str); 18] = [
    ("、", ", "),
    ("，", ", "),
    ("。", ". "),
    ("．", ". "),
    ("！", "! "),
    ("：", ": "),
    ("；", "; "),
    ("？", "? "),
    ("«", " “"),
    ("»", "” "),
    ("《", " “"),
    ("》", "” "),
    ("「", " “"),
    ("」", "” "),
    ("【", " “"),
    ("】", "” "),
    ("（", " ("),
    ("）", ") "),
];

fn is_han(c: char) -> bool {
    ('\u{4E00}'..='\u{9FFF}').contains(&c)
}

/// Turns Mandarin text into Kokoro phonemes: each word of Chinese characters becomes its pinyin
/// in IPA, the words are joined with spaces, and other text stays as it is.
///
/// # Parameters
///
/// - `text`: Mandarin text in simplified or traditional characters.
///
/// # Returns
///
/// The phonemes, with punctuation.
pub fn mandarin_phonemes(text: &str) -> String {
    let mut text = chinese_numbers(text);
    for (from, to) in PUNCTUATION {
        text = text.replace(from, to);
    }
    let text = text.trim();
    let mut out = String::new();
    let mut run = String::new();
    let mut han = false;
    for c in text.chars().chain(std::iter::once('\0')) {
        let next_han = is_han(c);
        if next_han != han || c == '\0' {
            if han {
                out.push_str(&han_phonemes(&run));
            } else {
                out.push_str(&run);
            }
            run.clear();
            han = next_han;
        }
        if c != '\0' {
            run.push(c);
        }
    }
    out
}

/// The phonemes of a run of Chinese characters: jieba's words, joined with spaces. A word's own
/// reading comes first, then each character's reading.
fn han_phonemes(run: &str) -> String {
    word_splitter()
        .cut(run, true)
        .iter()
        .map(|token| match word_reading(token.word) {
            Some(syllables) => syllables.iter().filter_map(|py| pinyin_ipa(py)).collect(),
            None => token
                .word
                .to_pinyin()
                .flatten()
                .filter_map(|pinyin| pinyin_ipa(pinyin.with_tone_num_end()))
                .collect::<String>(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaks_a_sentence_with_words_tones_and_punctuation() {
        assert_eq!(mandarin_phonemes("你好，世界。"), "ni↓xau↓, ʂɨ↘ʨje↘.");
        assert_eq!(mandarin_phonemes("我有3本书"), "wo↓ jou↓ sa→n pə↓nʂu→");
    }

    #[test]
    fn reads_whole_words_as_misaki_does() {
        // Expected values from misaki 0.7.4 with pypinyin.
        assert_eq!(mandarin_phonemes("银行在哪里？"), "i↗nxa↗ŋ ʦai↘ na↓li↓?");
        assert_eq!(
            mandarin_phonemes("我们一起去学校吧！"),
            "wo↓mən i↘ʨʰi↓ ʨʰy↘ ɕɥe↗ɕjau↘ pa!"
        );
        assert_eq!(mandarin_phonemes("音乐"), "i→nɥe↘");
    }
}
