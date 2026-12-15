use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use lindera::dictionary::load_fs_dictionary_with_options;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

use super::japanese_error::JapaneseError;

/// The field of a UniDic entry that holds its pronunciation (`pron`), counted after the cost.
const PRONUNCIATION_FIELD: usize = 9;

/// One word as the dictionary analysed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AnalysedWord {
    /// The text of the word.
    pub surface: String,
    /// Its pronunciation in katakana, when the dictionary knows the word.
    pub pronunciation: Option<String>,
    /// `true` when the dictionary does not know the word.
    pub unknown: bool,
}

/// Splits Japanese text into words with Lindera and the UniDic dictionary that voigic installs,
/// as MeCab does with UniDic for misaki.
pub(super) struct JapaneseDictionary {
    segmenter: Segmenter,
}

impl JapaneseDictionary {
    /// The dictionary in `folder`, loaded once and kept: loading it takes a moment.
    ///
    /// # Parameters
    ///
    /// - `folder`: the folder with Lindera's `metadata.json` and dictionary files.
    ///
    /// # Returns
    ///
    /// The dictionary.
    ///
    /// # Errors
    ///
    /// Returns [`JapaneseError::DictionaryUnreadable`] when the files cannot be read.
    pub(super) fn open(folder: &Path) -> Result<Arc<Self>, JapaneseError> {
        static LOADED: Mutex<Option<(PathBuf, Arc<JapaneseDictionary>)>> = Mutex::new(None);
        let mut loaded = LOADED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((path, dictionary)) = loaded.as_ref() {
            if path == folder {
                return Ok(Arc::clone(dictionary));
            }
        }
        let dictionary = load_fs_dictionary_with_options(folder, true)
            .map_err(|error| JapaneseError::DictionaryUnreadable(error.to_string()))?;
        let opened = Arc::new(Self {
            segmenter: Segmenter::new(Mode::Normal, dictionary, None),
        });
        *loaded = Some((folder.to_path_buf(), Arc::clone(&opened)));
        Ok(opened)
    }

    /// The words of `text`, in order. Spaces are left out, as MeCab does.
    ///
    /// # Parameters
    ///
    /// - `text`: normalised Japanese text.
    ///
    /// # Returns
    ///
    /// The words.
    ///
    /// # Errors
    ///
    /// Returns [`JapaneseError::DictionaryUnreadable`] when Lindera fails.
    pub(super) fn words(&self, text: &str) -> Result<Vec<AnalysedWord>, JapaneseError> {
        let tokens = self
            .segmenter
            .segment(Cow::Borrowed(text))
            .map_err(|error| JapaneseError::DictionaryUnreadable(error.to_string()))?;
        Ok(tokens
            .into_iter()
            .map(|mut token| {
                let unknown = token.word_id.is_unknown();
                let pronunciation = if unknown {
                    None
                } else {
                    token
                        .get_detail(PRONUNCIATION_FIELD)
                        .filter(|pron| !pron.is_empty() && *pron != "*")
                        .map(str::to_string)
                };
                AnalysedWord {
                    surface: token.surface.to_string(),
                    pronunciation,
                    unknown,
                }
            })
            .collect())
    }
}
