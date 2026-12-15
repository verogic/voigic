//! Runs espeak-ng as a separate program: text in, IPA out.
//!
//! voigic never links espeak-ng (GPL-3.0) and never ships it. See ADR 0007.

mod espeak_ng_client;
mod espeak_ng_error;

pub use espeak_ng_client::{EspeakNg, ESPEAK_NG_ENV};
pub use espeak_ng_error::EspeakNgError;
