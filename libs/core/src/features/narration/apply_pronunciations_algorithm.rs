use super::pronunciation_contract::PronunciationList;

/// One piece of text after the pronunciation list: text for espeak-ng, or IPA to say as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SayPiece {
    /// Text that espeak-ng turns into phonemes.
    Text(String),
    /// IPA from the pronunciation list.
    Phonemes(String),
}

/// Applies the pronunciation list to a text. A respelling replaces the word in the text; IPA
/// splits the text so that the IPA goes to the model as it is. The match ignores case, takes
/// whole words only, and prefers the longest entry.
///
/// # Parameters
///
/// - `text`: the text to say.
/// - `list`: the pronunciation list.
///
/// # Returns
///
/// The pieces, in order. Neighbouring text is joined into one piece.
pub fn apply_pronunciations(text: &str, list: &PronunciationList) -> Vec<SayPiece> {
    let chars: Vec<char> = text.chars().collect();
    let mut entries: Vec<(Vec<char>, &str, Option<&str>)> = list
        .entries
        .iter()
        .map(|entry| {
            (
                entry.word.trim().chars().collect(),
                entry.say.trim(),
                entry.ipa(),
            )
        })
        .filter(|(word, _, _): &(Vec<char>, _, _)| !word.is_empty())
        .collect();
    entries.sort_by_key(|(word, _, _)| std::cmp::Reverse(word.len()));
    let mut pieces: Vec<SayPiece> = Vec::new();
    let mut text_piece = String::new();
    let mut index = 0;
    while index < chars.len() {
        let at_word_start = index == 0 || !chars[index - 1].is_alphanumeric();
        let found = at_word_start
            .then(|| {
                entries
                    .iter()
                    .find(|(word, _, _)| matches_at(&chars, index, word))
            })
            .flatten();
        match found {
            Some((word, say, ipa)) => {
                match ipa {
                    Some(ipa) => {
                        if !text_piece.trim().is_empty() {
                            pieces.push(SayPiece::Text(text_piece.trim().to_owned()));
                        }
                        text_piece.clear();
                        pieces.push(SayPiece::Phonemes((*ipa).to_owned()));
                    }
                    None => text_piece.push_str(say),
                }
                index += word.len();
            }
            None => {
                text_piece.push(chars[index]);
                index += 1;
            }
        }
    }
    if !text_piece.trim().is_empty() {
        pieces.push(SayPiece::Text(text_piece.trim().to_owned()));
    }
    pieces
}

/// True when `word` is at `index` of `chars`, ignoring case, and ends a word there.
fn matches_at(chars: &[char], index: usize, word: &[char]) -> bool {
    let end = index + word.len();
    if end > chars.len() {
        return false;
    }
    let same = chars[index..end]
        .iter()
        .zip(word)
        .all(|(a, b)| a.to_lowercase().eq(b.to_lowercase()));
    same && chars.get(end).is_none_or(|c| !c.is_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::narration::Pronunciation;

    fn list(entries: &[(&str, &str)]) -> PronunciationList {
        PronunciationList {
            entries: entries
                .iter()
                .map(|(word, say)| Pronunciation {
                    word: (*word).to_owned(),
                    say: (*say).to_owned(),
                })
                .collect(),
            ..PronunciationList::default()
        }
    }

    #[test]
    fn leaves_text_alone_without_a_match() {
        assert_eq!(
            apply_pronunciations("Hello, pargicx.", &list(&[("pargic", "/ˈpɑːdʒɪk/")])),
            [SayPiece::Text("Hello, pargicx.".to_owned())]
        );
    }

    #[test]
    fn splits_around_ipa_and_ignores_case() {
        assert_eq!(
            apply_pronunciations("Open Pargic today.", &list(&[("pargic", "/ˈpɑːdʒɪk/")])),
            [
                SayPiece::Text("Open".to_owned()),
                SayPiece::Phonemes("ˈpɑːdʒɪk".to_owned()),
                SayPiece::Text("today.".to_owned()),
            ]
        );
    }

    #[test]
    fn replaces_respellings_and_prefers_the_longest_entry() {
        assert_eq!(
            apply_pronunciations(
                "voigic studio and voigic.",
                &list(&[
                    ("voigic", "voy jick"),
                    ("voigic studio", "voy jick studio one")
                ])
            ),
            [SayPiece::Text(
                "voy jick studio one and voy jick.".to_owned()
            )]
        );
    }
}
