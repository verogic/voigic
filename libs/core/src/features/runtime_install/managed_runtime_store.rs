use std::path::{Path, PathBuf};

use serde_json::Value;

/// The user's home folder, where voigic keeps what it installs.
///
/// # Returns
///
/// `USERPROFILE`, else `HOME`, or `None` when neither is set.
pub fn home_folder() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

/// The folder that holds every installed version of a runtime.
pub(super) fn runtime_folder(home: &Path, runtime: &str) -> PathBuf {
    home.join(".voigic").join("runtimes").join(runtime)
}

fn numbers(version: &str) -> Vec<u64> {
    version
        .split('.')
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

/// The folder of the newest version of a runtime that voigic installed under `home`.
///
/// Installed versions stay side by side. The newest one with an `install.json` and its main
/// file is the one used.
///
/// # Parameters
///
/// - `home`: the user's home folder.
/// - `runtime`: `kokoro`, `espeak-ng` or `onnxruntime`.
///
/// # Returns
///
/// The version folder and its main file, or `None`.
pub fn managed_folder(home: &Path, runtime: &str) -> Option<(PathBuf, PathBuf)> {
    let mut found: Vec<(Vec<u64>, PathBuf, PathBuf)> =
        std::fs::read_dir(runtime_folder(home, runtime))
            .ok()?
            .flatten()
            .filter_map(|entry| {
                let version_folder = entry.path();
                let record: Value = serde_json::from_str(
                    &std::fs::read_to_string(version_folder.join("install.json")).ok()?,
                )
                .ok()?;
                let program = record["program"]
                    .as_str()?
                    .split('/')
                    .fold(version_folder.clone(), |path, part| path.join(part));
                let version = record["version"].as_str()?;
                program
                    .is_file()
                    .then(|| (numbers(version), version_folder, program))
            })
            .collect();
    found.sort();
    found.pop().map(|(_, folder, program)| (folder, program))
}

/// The main file of the newest version of a runtime that voigic installed under `home`.
///
/// # Parameters
///
/// - `home`: the user's home folder.
/// - `runtime`: `kokoro`, `espeak-ng` or `onnxruntime`.
///
/// # Returns
///
/// The file, or `None`.
pub fn managed_program(home: &Path, runtime: &str) -> Option<PathBuf> {
    managed_folder(home, runtime).map(|(_, program)| program)
}

/// Deletes every version of a runtime that voigic installed under `home`.
///
/// # Parameters
///
/// - `home`: the user's home folder.
/// - `runtime`: the runtime.
///
/// # Returns
///
/// `true` when there was something to delete.
///
/// # Errors
///
/// Returns the I/O error when the folder cannot be deleted.
pub fn remove_managed_runtime(home: &Path, runtime: &str) -> std::io::Result<bool> {
    let folder = runtime_folder(home, runtime);
    if !folder.is_dir() {
        return Ok(false);
    }
    std::fs::remove_dir_all(folder)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install(home: &Path, runtime: &str, version: &str) {
        let folder = runtime_folder(home, runtime).join(version);
        std::fs::create_dir_all(folder.join("bin")).unwrap();
        std::fs::write(folder.join("bin/tool"), b"x").unwrap();
        std::fs::write(
            folder.join("install.json"),
            format!(r#"{{ "version": "{version}", "program": "bin/tool" }}"#),
        )
        .unwrap();
    }

    #[test]
    fn the_newest_installed_version_is_the_one_found() {
        let home = std::env::temp_dir().join(format!("voigic-managed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(managed_program(&home, "espeak-ng"), None);
        install(&home, "espeak-ng", "1.51.1");
        install(&home, "espeak-ng", "1.52.0");
        install(&home, "espeak-ng", "1.9.0");
        let (folder, program) = managed_folder(&home, "espeak-ng").unwrap();
        assert!(folder.ends_with("1.52.0"));
        assert!(program.ends_with("bin/tool"));
        assert_eq!(managed_program(&home, "kokoro"), None);
        assert!(remove_managed_runtime(&home, "espeak-ng").unwrap());
        assert!(!remove_managed_runtime(&home, "espeak-ng").unwrap());
        assert_eq!(managed_program(&home, "espeak-ng"), None);
        let _ = std::fs::remove_dir_all(&home);
    }
}
