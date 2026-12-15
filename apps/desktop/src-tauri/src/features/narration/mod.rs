//! The narration commands: speak a script block by block, play it, and export the files.
//!
//! Blocks keep their audio in a cache keyed on the recipe, the block and the pronunciation
//! list, so after an edit only the changed blocks are spoken again.

pub mod narration_handler;
mod narration_store;

pub use narration_store::NarrationStore;
