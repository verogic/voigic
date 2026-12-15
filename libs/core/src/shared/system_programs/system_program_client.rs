use std::path::{Path, PathBuf};

/// The folders where Homebrew and the Linux package managers put programs.
pub const PROGRAM_FOLDERS: [&str; 4] = ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"];

/// Finds a program in [`PROGRAM_FOLDERS`].
///
/// # Parameters
///
/// - `name`: the program's file name, such as `brew`.
///
/// # Returns
///
/// Its path, or `None` when no folder holds it (always `None` on Windows).
pub fn find_program(name: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        return None;
    }
    PROGRAM_FOLDERS
        .iter()
        .map(|folder| Path::new(folder).join(name))
        .find(|path| path.is_file())
}
