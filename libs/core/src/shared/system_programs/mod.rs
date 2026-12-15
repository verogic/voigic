//! Finds programs that a package manager installed on macOS or Linux. A program started from the
//! Finder or a desktop menu does not get the shell's PATH, so voigic looks in the usual folders.

mod system_program_client;

pub use system_program_client::{find_program, PROGRAM_FOLDERS};
