use serde::{Deserialize, Serialize};

/// The `format` value of a pronunciation list file.
pub const PRONUNCIATIONS_FORMAT: &str = "voigic.pronunciations/1";

/// How to say one word or phrase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pronunciation {
    /// The word or phrase as the script writes it. The match ignores case.
    pub word: String,
    /// A respelling, such as `par jick`, or IPA between slashes, such as `/ˈpɑːdʒɪk/`.
    pub say: String,
}

impl Pronunciation {
    /// The IPA of the entry, when `say` is between slashes.
    ///
    /// # Returns
    ///
    /// The IPA without the slashes, or `None` for a respelling.
    pub fn ipa(&self) -> Option<&str> {
        let say = self.say.trim();
        (say.len() > 2 && say.starts_with('/') && say.ends_with('/'))
            .then(|| say[1..say.len() - 1].trim())
    }
}

/// The pronunciation list of a project: a JSON file with [`PRONUNCIATIONS_FORMAT`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PronunciationList {
    /// Always [`PRONUNCIATIONS_FORMAT`].
    pub format: String,
    /// The entries.
    pub entries: Vec<Pronunciation>,
}

impl Default for PronunciationList {
    fn default() -> Self {
        Self {
            format: PRONUNCIATIONS_FORMAT.to_owned(),
            entries: Vec::new(),
        }
    }
}

impl PronunciationList {
    /// Reads a pronunciation list from JSON and checks it.
    ///
    /// # Parameters
    ///
    /// - `json`: the file content.
    ///
    /// # Returns
    ///
    /// The list.
    ///
    /// # Errors
    ///
    /// Returns a message when the JSON is not a list, the format is not
    /// [`PRONUNCIATIONS_FORMAT`], or an entry has an empty word or an empty `say`.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let list: Self = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if list.format != PRONUNCIATIONS_FORMAT {
            return Err(format!(
                "the format is {:?}, not {PRONUNCIATIONS_FORMAT:?}",
                list.format
            ));
        }
        for (index, entry) in list.entries.iter().enumerate() {
            if entry.word.trim().is_empty() || entry.say.trim().is_empty() {
                return Err(format!("entry {} has an empty word or say", index + 1));
            }
        }
        Ok(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_ipa_and_respellings() {
        let list = PronunciationList::from_json(
            r#"{"format":"voigic.pronunciations/1","entries":[{"word":"pargic","say":"/ˈpɑːdʒɪk/"},{"word":"voigic","say":"voy jick"}]}"#,
        )
        .unwrap();
        assert_eq!(list.entries[0].ipa(), Some("ˈpɑːdʒɪk"));
        assert_eq!(list.entries[1].ipa(), None);
    }

    #[test]
    fn refuses_other_formats_and_empty_entries() {
        assert!(PronunciationList::from_json(r#"{"format":"x","entries":[]}"#).is_err());
        assert!(PronunciationList::from_json(
            r#"{"format":"voigic.pronunciations/1","entries":[{"word":" ","say":"a"}]}"#
        )
        .is_err());
    }
}
