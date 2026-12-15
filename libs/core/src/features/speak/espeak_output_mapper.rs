/// Shapes the IPA that espeak-ng wrote for one chunk as phonemizer shapes one line: the clauses
/// on one line, the words split on single spaces, each word followed by one space.
///
/// phonemizer asks espeak-ng for phonemes separated by `_`, then removes the separators; the
/// command line here asks for no separator, which gives the same words.
///
/// # Parameters
///
/// - `raw`: what espeak-ng wrote, one clause a line.
///
/// # Returns
///
/// The words, each followed by a space, or an empty text when espeak-ng wrote nothing.
pub fn chunk_phonemes(raw: &str) -> String {
    let line = raw
        .trim()
        .replace('\r', "")
        .replace('\n', " ")
        .replace("  ", " ")
        .replace('_', "");
    if line.is_empty() {
        return String::new();
    }
    let mut out = line.split(' ').map(str::trim).collect::<Vec<_>>().join(" ");
    out.push(' ');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_the_clause_lines_with_one_trailing_space() {
        assert_eq!(chunk_phonemes(" həlˈəʊ\n wˈɜːld\n"), "həlˈəʊ wˈɜːld ");
        assert_eq!(chunk_phonemes("\n"), "");
    }
}
