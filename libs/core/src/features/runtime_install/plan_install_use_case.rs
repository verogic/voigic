use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::install_error::InstallError;
use super::install_plan_contract::{InstallPlan, LicenceInfo, PlannedFile, SystemPackage};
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
    /// System packages by operating system (`macos`, `linux`), for a system with no download.
    #[serde(default)]
    packages: BTreeMap<String, Vec<SystemPackage>>,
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
    /// The version for this platform, when it differs from the runtime's (the last ONNX Runtime
    /// built for Intel Macs is older).
    version: Option<String>,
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

/// The runtimes that `all` leaves out: the experimental Parler-TTS engine (a 3.5 GB download)
/// and the DirectML build of ONNX Runtime that runs it on the graphics card.
pub const EXPERIMENTAL_RUNTIMES: [&str; 2] = ["onnxruntime-directml", "parler-tts"];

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
    let os = platform.split('-').next().unwrap_or(platform);
    let downloads = entry
        .downloads
        .get(platform)
        .or_else(|| entry.downloads.get(ANY_PLATFORM));
    let packages = entry
        .packages
        .get(os)
        .filter(|_| downloads.is_none())
        .cloned()
        .unwrap_or_default();
    if downloads.is_none() && packages.is_empty() {
        return Err(InstallError::NoDownloadFor {
            runtime: runtime.to_string(),
            platform: platform.to_string(),
        });
    }
    let files = downloads.map(Vec::as_slice).unwrap_or_default();
    let program = files
        .iter()
        .find_map(|file| file.program.clone())
        .or_else(|| packages.first().map(|package| package.program.clone()))
        .unwrap_or(entry.program);
    let version = files
        .iter()
        .find_map(|file| file.version.clone())
        .unwrap_or(entry.version);
    let other_commands = if packages.is_empty() {
        entry.other_commands
    } else {
        packages.iter().map(SystemPackage::command).collect()
    };
    Ok(InstallPlan {
        runtime: runtime.to_string(),
        title: entry.title,
        folder: runtime_folder(home, runtime).join(&version),
        version,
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
        other_commands,
        platform: platform.to_string(),
        packages,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_runtime_has_a_pinned_download_on_windows() {
        assert_eq!(
            installable_runtimes(),
            [
                "espeak-ng",
                "japanese-dictionary",
                "kokoro",
                "onnxruntime",
                "onnxruntime-directml",
                "parler-tts"
            ]
        );
        // The DirectML build is pinned for x64 Windows only.
        assert!(plan_install("onnxruntime-directml", "windows-aarch64", Path::new("h")).is_err());
        for runtime in installable_runtimes() {
            let platforms: &[&str] = if runtime == "onnxruntime-directml" {
                &["windows-x86_64"]
            } else {
                &["windows-x86_64", "windows-aarch64"]
            };
            for &platform in platforms {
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
    fn onnx_runtime_has_a_pinned_archive_on_macos_and_linux() {
        for platform in [
            "macos-aarch64",
            "macos-x86_64",
            "linux-x86_64",
            "linux-aarch64",
        ] {
            let plan = plan_install("onnxruntime", platform, Path::new("h")).unwrap();
            assert_eq!(plan.files.len(), 1, "{platform}");
            assert_eq!(plan.files[0].archive, "tgz");
            assert_eq!(plan.files[0].sha256.len(), 64);
            assert!(plan.program.contains("/lib/libonnxruntime."), "{platform}");
            assert!(plan.packages.is_empty());
        }
    }

    #[test]
    fn the_intel_mac_gets_the_last_onnx_runtime_built_for_it() {
        let plan = plan_install("onnxruntime", "macos-x86_64", Path::new("h")).unwrap();
        assert_eq!(plan.version, "1.23.2");
        assert!(plan.folder.ends_with(".voigic/runtimes/onnxruntime/1.23.2"));
        assert!(plan.program.ends_with("libonnxruntime.1.23.2.dylib"));
    }

    #[test]
    fn espeak_ng_comes_from_the_package_manager_on_macos_and_linux() {
        let mac = plan_install("espeak-ng", "macos-aarch64", Path::new("h")).unwrap();
        assert!(mac.files.is_empty());
        assert_eq!(mac.packages[0].manager, "brew");
        assert_eq!(mac.program, "espeak-ng");
        assert_eq!(mac.other_commands, ["brew install espeak-ng"]);
        let linux = plan_install("espeak-ng", "linux-x86_64", Path::new("h")).unwrap();
        let managers: Vec<&str> = linux
            .packages
            .iter()
            .map(|package| package.manager.as_str())
            .collect();
        assert_eq!(managers, ["apt-get", "dnf", "pacman", "zypper"]);
        assert_eq!(linux.other_commands[0], "sudo apt-get install -y espeak-ng");
        assert_eq!(
            linux.other_commands[2],
            "sudo pacman -S --noconfirm espeak-ng"
        );
        assert!(linux.to_value()["needsAdmin"].as_bool().unwrap());
        assert!(!mac.to_value()["needsAdmin"].as_bool().unwrap());
        // Windows keeps the MSI and winget.
        let windows = plan_install("espeak-ng", "windows-x86_64", Path::new("h")).unwrap();
        assert!(windows.packages.is_empty());
        assert!(windows.other_commands[0].starts_with("winget"));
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
