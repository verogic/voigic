//! The Hugging Face `tokenizers` crate: turns text into the token ids of a `tokenizer.json`.
//!
//! Only this slice uses `tokenizers`.

mod text_tokenizer_client;

pub use text_tokenizer_client::{TextTokenizer, TokenizerError};
