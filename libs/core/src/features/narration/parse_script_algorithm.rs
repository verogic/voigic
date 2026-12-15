use super::direction_contract::Direction;
use super::script_contract::{Block, Script, Sentence, SentencePart};

/// What kind of file a script is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptKind {
    /// Plain text: every character is said.
    Text,
    /// Markdown: headings, list marks, emphasis, code marks and link addresses are not said.
    Markdown,
}

/// Abbreviations that end with a full stop but do not end a sentence (lower case).
const ABBREVIATIONS: &[&str] = &[
    "mr", "mrs", "ms", "dr", "st", "prof", "sr", "jr", "vs", "etc", "e.g", "i.e", "no", "fig",
];

/// Splits a script into blocks (paragraphs), sentences and pause tags.
///
/// A blank line ends a paragraph. A sentence ends at `.`, `!`, `?` or `…` before a space or
/// the end, except after a known abbreviation. A tag such as `[0.5s]` or `[2 s]` is a pause; any
/// other bracket text is said. A pause tag after the last sentence of a paragraph stays with that
/// sentence.
///
/// # Parameters
///
/// - `text`: the script.
/// - `kind`: plain text or Markdown.
///
/// # Returns
///
/// The script. Paragraphs with no text to say are left out.
pub fn parse_script(text: &str, kind: ScriptKind) -> Script {
    let text = text.replace("\r\n", "\n");
    let mut blocks = Vec::new();
    let mut paragraph: Vec<String> = Vec::new();
    let mut in_code = false;
    for line in text.lines().chain(std::iter::once("")) {
        let trimmed = line.trim();
        if kind == ScriptKind::Markdown && trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        if trimmed.is_empty() {
            if !paragraph.is_empty() {
                let block = parse_paragraph(&paragraph.join(" "));
                if !block.sentences.is_empty() {
                    blocks.push(block);
                }
                paragraph.clear();
            }
            continue;
        }
        let line = match kind {
            ScriptKind::Text => trimmed.to_owned(),
            ScriptKind::Markdown => markdown_line(trimmed),
        };
        if !line.is_empty() {
            paragraph.push(line);
        }
    }
    Script { blocks }
}

/// Removes the Markdown marks of one line that a reader does not say.
fn markdown_line(line: &str) -> String {
    let mut line = line.trim_start_matches('#').trim_start();
    line = line.trim_start_matches('>').trim_start();
    for mark in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(mark) {
            line = rest;
        }
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && line[digits..].starts_with(". ") {
        line = &line[digits + 2..];
    }
    let mut out = String::with_capacity(line.len());
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let c = chars[index];
        if c == '[' {
            // A link: keep the text, drop the address. A pause tag stays as it is.
            if let Some(close) = chars[index..].iter().position(|&c| c == ']') {
                let close = index + close;
                if chars.get(close + 1) == Some(&'(') {
                    if let Some(end) = chars[close..].iter().position(|&c| c == ')') {
                        out.extend(&chars[index + 1..close]);
                        index = close + end + 1;
                        continue;
                    }
                }
            }
        }
        if c == '*' || c == '`' || (c == '_' && is_emphasis_underscore(&chars, index)) {
            index += 1;
            continue;
        }
        out.push(c);
        index += 1;
    }
    out.trim().to_owned()
}

/// True when an underscore is an emphasis mark, not part of a word such as `bf_emma`.
fn is_emphasis_underscore(chars: &[char], index: usize) -> bool {
    let before = index.checked_sub(1).and_then(|i| chars.get(i));
    let after = chars.get(index + 1);
    !(before.is_some_and(|c| c.is_alphanumeric()) && after.is_some_and(|c| c.is_alphanumeric()))
}

/// Reads a pause tag at the start of `chars`.
///
/// # Returns
///
/// The seconds and the length of the tag in characters, or `None` when it is not a pause tag.
fn pause_tag(chars: &[char]) -> Option<(f32, usize)> {
    if chars.first() != Some(&'[') {
        return None;
    }
    let close = chars.iter().position(|&c| c == ']')?;
    let inside: String = chars[1..close].iter().collect();
    let number = inside.trim().strip_suffix('s')?.trim();
    if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let seconds: f32 = number.parse().ok()?;
    Some((seconds, close + 1))
}

/// Reads a direction tag, such as `[speed=1.2 gain=+3]`, at the start of `chars`.
///
/// # Returns
///
/// The direction and the length of the tag in characters, or `None` when it is not one.
fn direction_tag(chars: &[char]) -> Option<(Direction, usize)> {
    if chars.first() != Some(&'[') {
        return None;
    }
    let close = chars.iter().position(|&c| c == ']')?;
    let inside: String = chars[1..close].iter().collect();
    Direction::parse(&inside).map(|direction| (direction, close + 1))
}

/// True when the text before a full stop ends with a known abbreviation.
fn ends_with_abbreviation(text: &str) -> bool {
    let word = text
        .rsplit(|c: char| c.is_whitespace() || c == '(')
        .next()
        .unwrap_or("")
        .to_lowercase();
    ABBREVIATIONS.contains(&word.as_str())
}

/// Splits one paragraph into sentences and pauses.
fn parse_paragraph(paragraph: &str) -> Block {
    let chars: Vec<char> = paragraph.chars().collect();
    let mut sentences: Vec<Sentence> = Vec::new();
    let mut current = Sentence::default();
    let mut buffer = String::new();
    let mut index = 0;
    let flush = |buffer: &mut String, current: &mut Sentence| {
        let text = buffer.split_whitespace().collect::<Vec<_>>().join(" ");
        if !text.is_empty() {
            current.parts.push(SentencePart::Say(text));
        }
        buffer.clear();
    };
    while index < chars.len() {
        if let Some((direction, length)) = direction_tag(&chars[index..]) {
            flush(&mut buffer, &mut current);
            current.direction = Some(direction);
            index += length;
            continue;
        }
        if let Some((seconds, length)) = pause_tag(&chars[index..]) {
            flush(&mut buffer, &mut current);
            current.parts.push(SentencePart::Pause(seconds));
            index += length;
            continue;
        }
        let c = chars[index];
        buffer.push(c);
        index += 1;
        if matches!(c, '.' | '!' | '?' | '…') {
            // Closing quotes and brackets stay with the sentence.
            while index < chars.len() && matches!(chars[index], '"' | '\'' | '”' | '’' | ')') {
                buffer.push(chars[index]);
                index += 1;
            }
            let at_end = index >= chars.len() || chars[index].is_whitespace();
            let abbreviation = c == '.' && ends_with_abbreviation(buffer.trim_end_matches('.'));
            if at_end && !abbreviation {
                flush(&mut buffer, &mut current);
                if current
                    .parts
                    .iter()
                    .any(|p| matches!(p, SentencePart::Say(_)))
                {
                    sentences.push(std::mem::take(&mut current));
                }
            }
        }
    }
    flush(&mut buffer, &mut current);
    if current
        .parts
        .iter()
        .any(|p| matches!(p, SentencePart::Say(_)))
    {
        sentences.push(current);
    } else if !current.parts.is_empty() {
        // Trailing pauses belong to the last sentence.
        if let Some(last) = sentences.last_mut() {
            last.parts.append(&mut current.parts);
        }
    }
    Block { sentences }
}

/// Splits a sentence's text at its commas, semicolons, colons and dashes, for a sentence that is
/// too long for one run of the model.
///
/// # Parameters
///
/// - `text`: the text.
///
/// # Returns
///
/// The clauses, each with its punctuation, in order.
pub(super) fn split_clauses(text: &str) -> Vec<String> {
    let mut clauses = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        current.push(c);
        if matches!(c, ',' | ';' | ':' | '—' | '–') {
            let clause = current.trim().to_owned();
            if !clause.is_empty() {
                clauses.push(clause);
            }
            current.clear();
        }
    }
    let rest = current.trim();
    if !rest.is_empty() {
        clauses.push(rest.to_owned());
    }
    clauses
}

#[cfg(test)]
mod tests {
    use super::*;

    fn say(text: &str) -> SentencePart {
        SentencePart::Say(text.to_owned())
    }

    #[test]
    fn gives_a_direction_to_its_sentence_only() {
        let script = parse_script(
            "Calm start. [speed=1.2 gain=+3] Now louder! Back to normal.",
            ScriptKind::Text,
        );
        let sentences = &script.blocks[0].sentences;
        assert_eq!(sentences.len(), 3);
        assert_eq!(sentences[0].direction, None);
        let direction = sentences[1].direction.as_ref().unwrap();
        assert_eq!((direction.speed, direction.gain_db), (1.2, 3.0));
        assert_eq!(sentences[1].text(), "Now louder!");
        assert_eq!(sentences[2].direction, None);
        assert_eq!(sentences[2].text(), "Back to normal.");
    }

    #[test]
    fn splits_paragraphs_and_sentences() {
        let script = parse_script(
            "Hello there. How are you?\nFine!\n\n\nSecond paragraph…",
            ScriptKind::Text,
        );
        assert_eq!(script.blocks.len(), 2);
        let texts: Vec<String> = script.blocks[0]
            .sentences
            .iter()
            .map(Sentence::text)
            .collect();
        assert_eq!(texts, ["Hello there.", "How are you?", "Fine!"]);
        assert_eq!(script.blocks[1].text(), "Second paragraph…");
    }

    #[test]
    fn keeps_abbreviations_decimals_and_closing_quotes_in_the_sentence() {
        let script = parse_script(
            "Dr. Smith paid 3.5 pounds, e.g. for tea. \"Done.\" Next.",
            ScriptKind::Text,
        );
        let texts: Vec<String> = script.blocks[0]
            .sentences
            .iter()
            .map(Sentence::text)
            .collect();
        assert_eq!(
            texts,
            [
                "Dr. Smith paid 3.5 pounds, e.g. for tea.",
                "\"Done.\"",
                "Next."
            ]
        );
    }

    #[test]
    fn reads_pause_tags_and_says_other_brackets() {
        let script = parse_script(
            "Wait [0.5s] for it. [2 s] Now [note] go. [1s]",
            ScriptKind::Text,
        );
        let sentences = &script.blocks[0].sentences;
        assert_eq!(
            sentences[0].parts,
            [say("Wait"), SentencePart::Pause(0.5), say("for it.")]
        );
        assert_eq!(
            sentences[1].parts,
            [
                SentencePart::Pause(2.0),
                say("Now [note] go."),
                SentencePart::Pause(1.0)
            ]
        );
    }

    #[test]
    fn leaves_out_paragraphs_with_only_pauses() {
        let script = parse_script("[1s]\n\nText.", ScriptKind::Text);
        assert_eq!(script.blocks.len(), 1);
    }

    #[test]
    fn removes_markdown_marks() {
        let script = parse_script(
            "# Title\n\n- **Bold** and _soft_ `code`, see [the docs](https://x.y).\n1. bf_emma speaks.\n\n```\nnot said\n```",
            ScriptKind::Markdown,
        );
        assert_eq!(script.blocks.len(), 2);
        assert_eq!(script.blocks[0].text(), "Title");
        assert_eq!(
            script.blocks[1].text(),
            "Bold and soft code, see the docs. bf_emma speaks."
        );
    }

    #[test]
    fn splits_clauses_at_commas_and_dashes() {
        assert_eq!(
            split_clauses("One, two; three — four"),
            ["One,", "two;", "three —", "four"]
        );
    }
}
