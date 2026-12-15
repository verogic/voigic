use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::install_error::InstallError;
use super::install_plan_contract::{InstallPlan, LicenceInfo, PlannedFile};
use super::managed_runtime_store::runtime_folder;

const DOWNLOADS: &str = include_str!("runtime_downloads.json");

/// The platform key of a download that works everywhere (the model and the voices).
const ANY_PLATFORM: &str = "any";

#[derive(Deserialize)]
struct Downloads {
    runtimes: BTreeMap<String, RuntimeEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeEntry {
    title: String,
    version: String,
    licence: LicenceInfo,
    source: String,
    program: String,
    other_commands: Vec<String>,
    downloads: BTreeMap<String, Vec<Download>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Download {
    url: String,
    sha256: String,
    size_bytes: u64,
    archive: String,
    /// The main file for this platform, when it differs from the runtime's.
    program: Option<String>,
}

/// `<os>-<arch>` of this computer, as the downloads list names it.
///
/// # Returns
///
/// For example `windows-x86_64`.
pub fn this_platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH).replace("darwin", "macos")
}

/// The runtimes that voigic knows how to install.
///
/// # Returns
///
/// Their names, sorted.
pub fn installable_runtimes() -> Vec<String> {
    parse().runtimes.keys().cloned().collect()
}

fn parse() -> Downloads {
    serde_json::from_str(DOWNLOADS).expect("runtime_downloads.json is part of the program")
}

/// What installing `runtime` on `platform` would do, with the files under `home`. Nothing is
/// downloaded or written.
///
/// # Parameters
///
/// - `runtime`: `kokoro`, `espeak-ng` or `onnxruntime`.
/// - `platform`: `<os>-<arch>`, usually [`this_platform`].
/// - `home`: the user's home folder.
///
/// # Returns
///
/// The plan.
///
/// # Errors
///
/// Returns [`InstallError::UnknownRuntime`] or [`InstallError::NoDownloadFor`].
pub fn plan_install(
    runtime: &str,
    platform: &str,
    home: &Path,
) -> Result<InstallPlan, InstallError> {
    let mut downloads = parse();
    let entry = downloads
        .runtimes
        .remove(runtime)
        .ok_or_else(|| InstallError::UnknownRuntime(runtime.to_string()))?;
    let files = entry
        .downloads
        .get(platform)
        .or_else(|| entry.downloads.get(ANY_PLATFORM))
        .ok_or_else(|| InstallError::NoDownloadFor {
            runtime: runtime.to_string(),
            platform: platform.to_string(),
        })?;
    let program = files
        .iter()
        .find_map(|file| file.program.clone())
        .unwrap_or(entry.program);
    Ok(InstallPlan {
        runtime: runtime.to_string(),
        title: entry.title,
        folder: runtime_folder(home, runtime).join(&entry.version),
        version: entry.version,
        licence: entry.licence,
        source: entry.source,
        files: files
            .iter()
            .map(|file| PlannedFile {
                url: file.url.clone(),
                sha256: file.sha256.clone(),
                size_bytes: file.size_bytes,
                archive: file.archive.clone(),
            })
            .collect(),
        program,
        other_commands: entry.other_commands,
        platform: platform.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_runtime_has_a_pinned_download_on_windows() {
        assert_eq!(
            installable_runtimes(),
            ["espeak-ng", "kokoro", "onnxruntime"]
        );
        for runtime in installable_runtimes() {
            for platform in ["windows-x86_64", "windows-aarch64"] {
                let plan = plan_install(&runtime, platform, Path::new("home")).unwrap();
                assert!(!plan.files.is_empty());
                for file in &plan.files {
                    assert!(file.url.starts_with("https://"), "{runtime} {platform}");
                    assert_eq!(file.sha256.len(), 64, "{runtime} {platform}");
                    assert!(file.size_bytes > 1_000_000);
                    assert!(["file", "zip", "msi"].contains(&file.archive.as_str()));
                }
                assert!(plan
                    .folder
                    .ends_with(format!(".voigic/runtimes/{runtime}/{}", plan.version)));
            }
        }
    }

    #[test]
    fn the_model_and_the_voices_go_in_the_folder_that_speak_reads() {
        let plan = plan_install("kokoro", "windows-x86_64", Path::new("home")).unwrap();
        assert!(plan.folder.ends_with(".voigic/runtimes/kokoro/1.0"));
        let names: Vec<&str> = plan.files.iter().map(PlannedFile::name).collect();
        assert_eq!(names, ["kokoro-v1.0.onnx", "voices-v1.0.bin"]);
        assert_eq!(plan.size_bytes(), 325_532_387 + 28_214_398);
    }

    #[test]
    fn a_platform_can_name_its_own_main_file() {
        let arm = plan_install("onnxruntime", "windows-aarch64", Path::new("h")).unwrap();
        assert!(arm.program.contains("win-arm64"));
        let x64 = plan_install("onnxruntime", "windows-x86_64", Path::new("h")).unwrap();
        assert!(x64.program.contains("win-x64"));
    }

    #[test]
    fn an_unknown_runtime_and_an_unknown_platform_are_refused() {
        assert!(matches!(
            plan_install("cobol", "windows-x86_64", Path::new("h")),
            Err(InstallError::UnknownRuntime(_))
        ));
        assert!(matches!(
            plan_install("espeak-ng", "plan9-mips", Path::new("h")),
            Err(InstallError::NoDownloadFor { .. })
        ));
    }
}
