use std::path::{Path, PathBuf};

/// Why a tokenizer did not load or did not encode a text.
#[derive(Debug, thiserror::Error)]
pub enum TokenizerError {
    /// The tokenizer file does not load.
    #[error("the tokenizer {path} does not load: {message}")]
    Load {
        /// The tokenizer file.
        path: PathBuf,
        /// What went wrong.
        message: String,
    },
    /// A text does not encode.
    #[error("the text does not encode: {0}")]
    Encode(String),
}

/// A tokenizer from a `tokenizer.json` file.
pub struct TextTokenizer {
    tokenizer: tokenizers::Tokenizer,
}

impl TextTokenizer {
    /// Loads a tokenizer.
    ///
    /// # Parameters
    ///
    /// - `path`: the `tokenizer.json` file.
    ///
    /// # Returns
    ///
    /// The tokenizer.
    ///
    /// # Errors
    ///
    /// Returns [`TokenizerError::Load`] when the file does not load.
    pub fn open(path: &Path) -> Result<Self, TokenizerError> {
        let tokenizer =
            tokenizers::Tokenizer::from_file(path).map_err(|e| TokenizerError::Load {
                path: path.to_path_buf(),
                message: e.to_string(),
            })?;
        Ok(Self { tokenizer })
    }

    /// The token ids of a text, with the special tokens that the tokenizer adds.
    ///
    /// # Parameters
    ///
    /// - `text`: the text.
    ///
    /// # Returns
    ///
    /// The token ids.
    ///
    /// # Errors
    ///
    /// Returns [`TokenizerError::Encode`] when the text does not encode.
    pub fn ids(&self, text: &str) -> Result<Vec<i64>, TokenizerError> {
        let encoding = self
            .tokenizer
            .encode(text, true)
            .map_err(|e| TokenizerError::Encode(e.to_string()))?;
        Ok(encoding.get_ids().iter().map(|&id| i64::from(id)).collect())
    }
}
