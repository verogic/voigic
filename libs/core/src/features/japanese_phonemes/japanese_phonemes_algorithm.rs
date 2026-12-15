//! misaki's `JAG2P` (misaki 0.7.4, the cutlet-based Japanese path that Kokoro v1.0 uses), from
//! normalised text and the dictionary's words to Kokoro phonemes.

use unicode_normalization::UnicodeNormalization;

use super::japanese_dictionary_client::AnalysedWord;
use super::japanese_numbers_mapper::number_kana;
use super::kana_phonemes_mapper::{kana_phonemes, table};
use super::word_list_store::is_word;

/// MeCab's character kind of misaki's words: 3 is a symbol, 6 a word to read as kana.
const SYMBOL: u8 = 3;
const KANA: u8 = 6;

/// misaki's `Katakana_Phonetic_Extensions`: the small katakana for Ainu, as full katakana.
const PHONETIC_EXTENSIONS: [(char, char); 16] = [
    ('ㇰ', 'ク'),
    ('ㇱ', 'シ'),
    ('ㇲ', 'ス'),
    ('ㇳ', 'ト'),
    ('ㇴ', 'ヌ'),
    ('ㇵ', 'ハ'),
    ('ㇶ', 'ヒ'),
    ('ㇷ', 'フ'),
    ('ㇸ', 'ヘ'),
    ('ㇹ', 'ホ'),
    ('ㇺ', 'ム'),
    ('ㇻ', 'ラ'),
    ('ㇼ', 'リ'),
    ('ㇽ', 'ル'),
    ('ㇾ', 'レ'),
    ('ㇿ', 'ロ'),
];

/// Text as misaki's `_normalize_text` makes it before the dictionary reads it: a wave dash
/// before a number is から, Unicode NFKC (full-width Latin to half-width, half-width katakana
/// to full-width), and each number in kana after a space.
///
/// # Parameters
///
/// - `text`: one line of Japanese text.
///
/// # Returns
///
/// The normalised text.
pub(super) fn normalise(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut dashed = String::with_capacity(text.len());
    for (index, c) in chars.iter().enumerate() {
        let before_number = chars.get(index + 1).is_some_and(|next| next.is_numeric());
        match c {
            '〜' | '～' if before_number => dashed.push_str("から"),
            _ => dashed.push(
                PHONETIC_EXTENSIONS
                    .iter()
                    .find(|(small, _)| small == c)
                    .map_or(*c, |(_, full)| *full),
            ),
        }
    }
    let normal: String = dashed.nfkc().collect();
    let mut out = String::with_capacity(normal.len());
    let mut number = String::new();
    for c in normal.chars().chain(std::iter::once('\0')) {
        if c.is_ascii_digit() {
            number.push(c);
            continue;
        }
        if !number.is_empty() {
            out.push(' ');
            out.push_str(&number_kana(&number));
            number.clear();
        }
        if c != '\0' {
            out.push(c);
        }
    }
    out
}

/// One word for misaki: its text, its reading in hiragana and its character kind.
#[derive(Debug, Clone)]
struct Word {
    surface: String,
    kana: String,
    kind: u8,
}

/// Katakana to hiragana, as jaconv's `kata2hira`.
fn hiragana(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
            'ヽ' => 'ゝ',
            'ヾ' => 'ゞ',
            _ => c,
        })
        .collect()
}

/// MeCab's character kind (UniDic's `char.def`) of a word the dictionary does not know, from
/// its first character.
fn unknown_kind(surface: &str) -> u8 {
    match surface.chars().next().unwrap_or(' ') {
        'ぁ'..='ゟ' => KANA,
        'ァ'..='ヿ' | 'ㇰ'..='ㇿ' | 'ｦ'..='ﾟ' => KANA,
        '一'..='鿿' | '㐀'..='䶿' | '豈'..='﫿' | '々' => 2,
        c if c.is_numeric() => 4,
        c if c.is_alphabetic() => 5,
        _ => SYMBOL,
    }
}

impl Word {
    fn from_analysis(word: &AnalysedWord) -> Self {
        Self {
            surface: word.surface.clone(),
            kana: hiragana(
                word.pronunciation
                    .as_deref()
                    .filter(|pron| !pron.is_empty())
                    .unwrap_or(&word.surface),
            ),
            kind: if word.unknown {
                unknown_kind(&word.surface)
            } else {
                KANA
            },
        }
    }
}

/// Neighbour words joined as misaki does: the longest run of the same kind that its word list
/// knows.
fn grouped(words: &[Word]) -> Vec<Word> {
    let mut groups = Vec::new();
    let mut start = 0;
    while start < words.len() {
        let kind = words[start].kind;
        let end = (start + 1..words.len())
            .find(|index| words[*index].kind != kind)
            .unwrap_or(words.len());
        let known = (start + 1..=end).rev().find(|stop| {
            let joined: String = words[start..*stop]
                .iter()
                .map(|w| w.surface.as_str())
                .collect();
            is_word(&joined)
        });
        let stop = known.unwrap_or(start + 1);
        let group = &words[start..stop];
        groups.push(Word {
            surface: group.iter().map(|w| w.surface.as_str()).collect(),
            kana: group.iter().map(|w| w.kana.as_str()).collect(),
            kind,
        });
        start = stop;
    }
    groups
}

/// misaki's `_romaji_word`.
fn word_phonemes(word: &Word) -> String {
    if word.surface.is_ascii() {
        return word.surface.clone();
    }
    if word.kind == SYMBOL {
        return word
            .surface
            .chars()
            .map(|c| table(c.encode_utf8(&mut [0; 4])).map_or(c.to_string(), str::to_string))
            .collect();
    }
    if word.kind != KANA {
        return String::new();
    }
    let kana: Vec<char> = word.kana.chars().collect();
    (0..kana.len())
        .map(|index| {
            let before = index.checked_sub(1).map(|i| kana[i]);
            kana_phonemes(before, kana[index], kana.get(index + 1).copied())
        })
        .collect()
}

/// Removes the space before ʔ (unless punctuation comes before it) and after ʔ (unless a quote
/// comes after it), as misaki's last regular expression.
fn glottal_spacing(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    chars
        .iter()
        .enumerate()
        .filter(|(index, c)| {
            if **c != ' ' {
                return true;
            }
            let before = index.checked_sub(1).map(|i| chars[i]);
            let after = chars.get(index + 1).copied();
            let drop_before =
                after == Some('ʔ') && !before.is_some_and(|b| "!\",.:;?»—…”".contains(b));
            let drop_after = before == Some('ʔ') && !after.is_some_and(|a| "\"«“".contains(a));
            !(drop_before || drop_after)
        })
        .map(|(_, c)| *c)
        .collect()
}

/// Neighbour words of Latin letters as one unknown word. MeCab keeps a run of Latin letters
/// together as one unknown word (`AI`), where Lindera can pick UniDic's single letters (`A`,
/// `I`).
fn latin_runs_joined(words: &[AnalysedWord]) -> Vec<AnalysedWord> {
    let latin = |word: &AnalysedWord| word.surface.chars().all(|c| c.is_ascii_alphabetic());
    let mut joined: Vec<AnalysedWord> = Vec::with_capacity(words.len());
    for word in words {
        match joined.last_mut() {
            Some(last) if latin(last) && latin(word) => {
                last.surface.push_str(&word.surface);
                last.pronunciation = None;
                last.unknown = true;
            }
            _ => joined.push(word.clone()),
        }
    }
    joined
}

/// The phonemes of normalised text from the dictionary's words, as misaki's `JAG2P`.
///
/// # Parameters
///
/// - `words`: the dictionary's words of the normalised text.
///
/// # Returns
///
/// Kokoro phonemes, words joined with spaces.
pub(super) fn phonemes_of_words(words: &[AnalysedWord]) -> String {
    let words: Vec<Word> = latin_runs_joined(words)
        .iter()
        .map(Word::from_analysis)
        .collect();
    let mut tokens: Vec<(String, bool)> = Vec::new();
    for word in grouped(&words) {
        let phonemes = word_phonemes(&word);
        let surface = word.surface.as_str();
        // misaki tests these with Python's `in` on strings: a part of the string also matches,
        // the empty string included.
        let space = if "「『«".contains(surface) || "([".contains(phonemes.as_str()) {
            if let Some(last) = tokens.last_mut() {
                last.1 = true;
            }
            false
        } else if "」』»".contains(surface) || "]).,?!:".contains(phonemes.as_str()) {
            if let Some(last) = tokens.last_mut() {
                last.1 = false;
            }
            true
        } else {
            phonemes != " "
        };
        tokens.push((phonemes, space));
    }
    let joined: String = tokens
        .iter()
        .map(|(phonemes, space)| {
            let phonemes = phonemes.replace('っ', "");
            if *space {
                phonemes + " "
            } else {
                phonemes
            }
        })
        .collect();
    let spaced = joined.split_whitespace().collect::<Vec<_>>().join(" ");
    glottal_spacing(&spaced.replace('(', "«").replace(')', "»"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(surface: &str, pronunciation: Option<&str>) -> AnalysedWord {
        AnalysedWord {
            surface: surface.to_string(),
            pronunciation: pronunciation.map(str::to_string),
            unknown: pronunciation.is_none(),
        }
    }

    #[test]
    fn normalises_numbers_and_width() {
        assert_eq!(normalise("ＡＢＣ２０"), "ABC にじゅう");
        assert_eq!(normalise("3〜5"), " さんから ご");
        assert_eq!(normalise("ｶﾀｶﾅ"), "カタカナ");
    }

    #[test]
    fn makes_phonemes_from_words() {
        let words = [
            word("ちょっと", Some("チョット")),
            word("待っ", Some("マッ")),
            word("て", Some("テ")),
            word("！", Some("")),
        ];
        assert_eq!(phonemes_of_words(&words), "ʨoʔto maʔte!");
    }

    #[test]
    fn keeps_latin_letters_together() {
        let words = [
            word("A", Some("エー")),
            word("I", Some("アイ")),
            word("の", Some("ノ")),
        ];
        assert_eq!(phonemes_of_words(&words), "AI no");
    }

    #[test]
    fn reads_unknown_katakana_and_drops_unknown_kanji() {
        let words = [word("ボカロ", None), word("龘", None), word("。", Some(""))];
        // misaki keeps the space of the dropped word before the full stop.
        assert_eq!(phonemes_of_words(&words), "bokaɾo .");
    }
}
