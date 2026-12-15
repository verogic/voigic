use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

/// Computes the sha256 of a file.
///
/// # Parameters
///
/// - `path`: the file.
///
/// # Returns
///
/// The sha256 in lower-case hex.
///
/// # Errors
///
/// Returns the I/O error when the file cannot be read.
pub fn file_sha256(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 1 << 20];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
