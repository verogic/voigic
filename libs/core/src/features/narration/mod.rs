//! Script to blocks: the pauses, the pronunciation list and the timing.
//!
//! A script is plain text or Markdown. Each paragraph is a block, each block holds sentences, and
//! a sentence holds the text to say and the pause tags (`[0.5s]`). The pronunciation list changes
//! how a word is said, with a respelling or with IPA between slashes. The timing comes from the
//! length of the audio of each sentence, so it is exact for each sentence.

mod apply_pronunciations_algorithm;
mod assemble_narration_algorithm;
mod narrate_block_use_case;
mod narration_contract;
mod narration_error;
mod parse_script_algorithm;
mod pause_policy;
mod pronunciation_contract;
mod script_contract;

pub use apply_pronunciations_algorithm::{apply_pronunciations, SayPiece};
pub use assemble_narration_algorithm::assemble_narration;
pub use narrate_block_use_case::{narrate_block, narrate_script};
pub use narration_contract::{BlockAudio, BlockTiming, Narration, SentenceTiming};
pub use narration_error::NarrationError;
pub use parse_script_algorithm::{parse_script, ScriptKind};
pub use pause_policy::{MAX_PAUSE_SECONDS, PARAGRAPH_PAUSE_SECONDS, SENTENCE_PAUSE_SECONDS};
pub use pronunciation_contract::{Pronunciation, PronunciationList, PRONUNCIATIONS_FORMAT};
pub use script_contract::{Block, Script, Sentence, SentencePart};
