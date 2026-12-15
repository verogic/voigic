//! The punctuation rules of phonemizer 3.6 (`preserve_punctuation=True`), which kokoro-onnx
//! uses: the text is cut at the marks, each chunk is phonemized alone, and the marks go back
//! between the phonemized chunks. Chunks joined by quotes or brackets only are also phonemized
//! together, so their words keep their context.

/// The punctuation marks of phonemizer.
const MARKS: &str = ";:,.!?¡¿—…\"«»“”(){}[]";
/// The marks that are also decimal separators: not a mark between two digits.
const DECIMAL_SEPARATORS: &str = ",.";
/// The marks that do not end an utterance: quotes and brackets.
const INLINE_MARKS: &str = "\"«»“”‘’„‹›()[]{}";

/// A part of a line: the index of a chunk of text, or a run of marks with its spaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinePart {
    /// The index of a chunk in the chunk list.
    Chunk(usize),
    /// Marks with the spaces around them.
    Mark(String),
}

fn is_mark(chars: &[char], at: usize) -> bool {
    let c = chars[at];
    if !MARKS.contains(c) {
        return false;
    }
    if !DECIMAL_SEPARATORS.contains(c) {
        return true;
    }
    let digit_before = at > 0 && chars[at - 1].is_ascii_digit();
    let digit_after = chars.get(at + 1).is_some_and(char::is_ascii_digit);
    !(digit_before && digit_after)
}

/// Cuts a line at its punctuation: each run of marks and spaces that holds a mark is a part.
///
/// # Parameters
///
/// - `line`: one line of text.
///
/// # Returns
///
/// The chunks of text between the marks, and the parts of the line in order.
pub fn split_at_marks(line: &str) -> (Vec<String>, Vec<LinePart>) {
    let chars: Vec<char> = line.chars().collect();
    let mut chunks = Vec::new();
    let mut parts = Vec::new();
    let mut cursor = 0;
    let mut at = 0;
    while at < chars.len() {
        if !(chars[at].is_whitespace() || is_mark(&chars, at)) {
            at += 1;
            continue;
        }
        let start = at;
        let mut end = at;
        let mut has_mark = false;
        while end < chars.len() && (chars[end].is_whitespace() || is_mark(&chars, end)) {
            has_mark |= is_mark(&chars, end);
            end += 1;
        }
        if has_mark {
            if cursor < start {
                parts.push(LinePart::Chunk(chunks.len()));
                chunks.push(chars[cursor..start].iter().collect());
            }
            parts.push(LinePart::Mark(chars[start..end].iter().collect()));
            cursor = end;
        }
        at = end;
    }
    if cursor < chars.len() {
        parts.push(LinePart::Chunk(chunks.len()));
        chunks.push(chars[cursor..].iter().collect());
    }
    (chunks, parts)
}

/// Says whether a run of marks keeps the words on both sides together.
///
/// # Parameters
///
/// - `mark`: a run of marks and spaces.
///
/// # Returns
///
/// True when every mark in it is a quote or a bracket.
pub fn is_inline(mark: &str) -> bool {
    let marks: Vec<char> = mark.chars().filter(|c| !c.is_whitespace()).collect();
    !marks.is_empty() && marks.iter().all(|c| INLINE_MARKS.contains(*c))
}

/// Finds the groups of chunks that only inline marks separate.
///
/// # Parameters
///
/// - `parts`: the parts of a line.
///
/// # Returns
///
/// Each group of two or more chunk indices.
pub fn inline_groups(parts: &[LinePart]) -> Vec<Vec<usize>> {
    let mut groups = Vec::new();
    let mut group: Vec<usize> = Vec::new();
    for (num, part) in parts.iter().enumerate() {
        let LinePart::Chunk(chunk) = part else {
            continue;
        };
        let joined = num >= 2
            && group
                .last()
                .is_some_and(|last| parts[num - 2] == LinePart::Chunk(*last))
            && matches!(&parts[num - 1], LinePart::Mark(mark) if is_inline(mark));
        if joined {
            group.push(*chunk);
        } else {
            if group.len() > 1 {
                groups.push(std::mem::take(&mut group));
            }
            group = vec![*chunk];
        }
    }
    if group.len() > 1 {
        groups.push(group);
    }
    groups
}

fn words(text: &str) -> usize {
    text.split(' ').filter(|word| !word.is_empty()).count()
}

/// Cuts the phonemes of a group, phonemized as a whole, back into one part for each chunk.
///
/// # Parameters
///
/// - `chunk_phonemes`: the phonemes of each chunk of the group, phonemized alone.
/// - `group_phonemes`: the phonemes of the whole group.
///
/// # Returns
///
/// One part for each chunk, or `None` when the word counts do not match and the marks cannot
/// be placed for sure.
pub fn split_group(chunk_phonemes: &[&str], group_phonemes: &str) -> Option<Vec<String>> {
    let counts: Vec<usize> = chunk_phonemes.iter().map(|p| words(p)).collect();
    if counts.contains(&0) || words(group_phonemes) != counts.iter().sum::<usize>() {
        return None;
    }
    let mut starts = std::collections::HashSet::new();
    let mut total = 0;
    for count in &counts[..counts.len() - 1] {
        total += count;
        starts.insert(total);
    }
    let pieces: Vec<&str> = group_phonemes.split(' ').collect();
    let mut cuts = vec![0];
    let mut seen = 0;
    for (num, piece) in pieces.iter().enumerate() {
        if !piece.is_empty() {
            if starts.contains(&seen) {
                cuts.push(num);
            }
            seen += 1;
        }
    }
    cuts.push(pieces.len());
    Some(
        cuts.windows(2)
            .map(|w| pieces[w[0]..w[1]].join(" "))
            .collect(),
    )
}

/// Puts the marks back between the phonemized chunks of a line.
///
/// # Parameters
///
/// - `parts`: the parts of the line.
/// - `chunks`: the phonemes of each chunk, each word followed by a space.
///
/// # Returns
///
/// The phonemes of the line with its punctuation.
pub fn restore(parts: &[LinePart], chunks: &[String]) -> String {
    let mut out = String::new();
    let mut last_mark: Option<&str> = None;
    for part in parts {
        match part {
            LinePart::Mark(mark) => {
                if out.ends_with(' ') {
                    out.pop();
                }
                out.push_str(mark);
                last_mark = Some(mark);
            }
            LinePart::Chunk(index) => {
                if !chunks[*index].is_empty() {
                    out.push_str(&chunks[*index]);
                    last_mark = None;
                }
            }
        }
    }
    if last_mark.is_some_and(|mark| !mark.ends_with(' ')) {
        out.push(' ');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuts_at_marks_but_not_in_decimals() {
        let (chunks, parts) = split_at_marks("hello, my world! It is 1,5 now.");
        assert_eq!(chunks, vec!["hello", "my world", "It is 1,5 now"]);
        assert_eq!(
            parts,
            vec![
                LinePart::Chunk(0),
                LinePart::Mark(", ".into()),
                LinePart::Chunk(1),
                LinePart::Mark("! ".into()),
                LinePart::Chunk(2),
                LinePart::Mark(".".into()),
            ]
        );
    }

    #[test]
    fn restores_the_marks() {
        let (_, parts) = split_at_marks("hello, world.");
        let out = restore(&parts, &["a ".into(), "b ".into()]);
        assert_eq!(out, "a, b. ");
    }

    #[test]
    fn groups_chunks_around_quotes() {
        let (_, parts) = split_at_marks("he said \"yes\" twice, then");
        assert_eq!(inline_groups(&parts), vec![vec![0, 1, 2]]);
        assert_eq!(
            split_group(&["a b ", "c ", "d "], "a b c d "),
            Some(vec!["a b".into(), "c".into(), "d ".into()])
        );
    }
}
