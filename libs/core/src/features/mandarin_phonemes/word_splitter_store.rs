use std::sync::OnceLock;

use jieba_rs::Jieba;

/// jieba with its built-in dictionary, made once: loading the dictionary takes a moment.
///
/// # Returns
///
/// The word splitter.
pub(super) fn word_splitter() -> &'static Jieba {
    static SPLITTER: OnceLock<Jieba> = OnceLock::new();
    SPLITTER.get_or_init(Jieba::new)
}
