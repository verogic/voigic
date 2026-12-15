use std::path::PathBuf;

use serde::Deserialize;
use serde_json::{json, Value};

/// The licence of what is installed, and whether the user must accept its text first.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LicenceInfo {
    /// The SPDX id, such as `Apache-2.0`.
    pub id: String,
    /// The page with the licence text.
    pub url: String,
    /// The user must accept the text before the download.
    #[serde(rename = "requiresAcceptance")]
    pub requires_acceptance: bool,
}

/// One file to fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFile {
    /// The official address.
    pub url: String,
    /// The pinned sha256, in lower-case hex.
    pub sha256: String,
    /// The pinned size.
    pub size_bytes: u64,
    /// What to do with the file: `file` (keep it), `zip` (extract it) or `msi` (extract it with
    /// `msiexec /a`, which needs no administrator rights).
    pub archive: String,
}

impl PlannedFile {
    /// The file name: the last part of the address.
    ///
    /// # Returns
    ///
    /// The name, such as `kokoro-v1.0.onnx`.
    pub fn name(&self) -> &str {
        self.url.rsplit('/').next().unwrap_or(&self.url)
    }
}

/// What installing a runtime would do on this computer. voigic shows it before anything is
/// downloaded, so that a person can agree to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPlan {
    /// `kokoro`, `espeak-ng` or `onnxruntime`.
    pub runtime: String,
    /// The name to show.
    pub title: String,
    /// The pinned version.
    pub version: String,
    /// The licence.
    pub licence: LicenceInfo,
    /// The page that the files come from.
    pub source: String,
    /// The files to fetch.
    pub files: Vec<PlannedFile>,
    /// The main file inside the installed folder, relative to it. Its presence means "installed".
    pub program: String,
    /// Other ways to install it, for a person who prefers to type a command.
    pub other_commands: Vec<String>,
    /// `<os>-<arch>`, as in the downloads list.
    pub platform: String,
    /// Where it goes: `<home>/.voigic/runtimes/<runtime>/<version>`.
    pub folder: PathBuf,
    /// The system packages that install it instead of the files, on a system with no official
    /// download (espeak-ng on macOS and Linux). Empty when the files install it.
    pub packages: Vec<SystemPackage>,
}

/// A package of the system's package manager that installs a runtime.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SystemPackage {
    /// The package manager's program: `brew`, `apt-get`, `dnf`, `pacman` or `zypper`.
    pub manager: String,
    /// The package's name.
    pub name: String,
    /// The program that the package installs, such as `espeak-ng`.
    pub program: String,
}

impl SystemPackage {
    /// Whether the manager needs the administrator: every Linux manager does, Homebrew does not.
    ///
    /// # Returns
    ///
    /// `true` unless the manager is `brew`.
    pub fn needs_admin(&self) -> bool {
        self.manager != "brew"
    }

    /// The arguments that install the package without questions.
    ///
    /// # Returns
    ///
    /// For example `["install", "-y", "espeak-ng"]` for `apt-get`.
    pub fn install_args(&self) -> Vec<String> {
        let quiet: &[&str] = match self.manager.as_str() {
            "apt-get" | "dnf" => &["install", "-y"],
            "pacman" => &["-S", "--noconfirm"],
            "zypper" => &["--non-interactive", "install"],
            _ => &["install"],
        };
        quiet
            .iter()
            .map(ToString::to_string)
            .chain([self.name.clone()])
            .collect()
    }

    /// The command that a person types to install the package.
    ///
    /// # Returns
    ///
    /// For example `sudo apt-get install -y espeak-ng`.
    pub fn command(&self) -> String {
        let admin = if self.needs_admin() { "sudo " } else { "" };
        format!("{admin}{} {}", self.manager, self.install_args().join(" "))
    }
}

impl InstallPlan {
    /// The size of all the files.
    ///
    /// # Returns
    ///
    /// The sum of the pinned sizes, in bytes.
    pub fn size_bytes(&self) -> u64 {
        self.files.iter().map(|file| file.size_bytes).sum()
    }

    /// The command that installs it with voigic.
    ///
    /// # Returns
    ///
    /// `voigic install <runtime> --yes`.
    pub fn command(&self) -> String {
        format!("voigic install {} --yes", self.runtime)
    }

    /// The plan as JSON, for a program that shows it.
    ///
    /// # Returns
    ///
    /// An object with camelCase keys.
    pub fn to_value(&self) -> Value {
        json!({
            "runtime": self.runtime,
            "title": self.title,
            "version": self.version,
            "licence": self.licence.id,
            "licenceUrl": self.licence.url,
            "requiresAcceptance": self.licence.requires_acceptance,
            "source": self.source,
            "files": self.files.iter().map(|file| json!({
                "name": file.name(),
                "url": file.url,
                "sha256": file.sha256,
                "sizeBytes": file.size_bytes,
            })).collect::<Vec<_>>(),
            "sizeBytes": self.size_bytes(),
            "platform": self.platform,
            "folder": self.folder,
            "command": self.command(),
            "otherCommands": self.other_commands,
            "needsAdmin": self.packages.iter().any(SystemPackage::needs_admin),
            "packageCommands": self.packages.iter().map(SystemPackage::command).collect::<Vec<_>>(),
        })
    }
}

/// Where the files come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallSource {
    /// The official addresses in the plan.
    Download,
    /// A folder that already holds the files, with the same names. voigic checks their sha256
    /// as for a download. This is the "I have it already" choice.
    LocalFolder(PathBuf),
}

/// A step of an installation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallStep {
    /// A file comes from the official address.
    Downloading,
    /// A file comes from a local folder.
    Copying,
    /// voigic compares the sha256 with the pin.
    Verifying,
    /// voigic extracts an archive.
    Extracting,
    /// The system's package manager installs it.
    Installing,
}

impl InstallStep {
    /// The step's name for JSON and logs.
    ///
    /// # Returns
    ///
    /// A lower-case word.
    pub fn name(self) -> &'static str {
        match self {
            InstallStep::Downloading => "downloading",
            InstallStep::Copying => "copying",
            InstallStep::Verifying => "verifying",
            InstallStep::Extracting => "extracting",
            InstallStep::Installing => "installing",
        }
    }
}

/// Where an installation is, for whoever shows the progress.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallProgress {
    /// The step.
    pub step: InstallStep,
    /// The file's name.
    pub file: String,
    /// The file's position, from 1.
    pub file_number: usize,
    /// How many files the plan has.
    pub file_count: usize,
    /// The bytes of this file that are done.
    pub done_bytes: u64,
    /// The pinned size of this file.
    pub total_bytes: u64,
}

impl InstallProgress {
    /// The progress as JSON.
    ///
    /// # Returns
    ///
    /// An object with camelCase keys.
    pub fn to_value(&self) -> Value {
        json!({
            "step": self.step.name(),
            "file": self.file,
            "fileNumber": self.file_number,
            "fileCount": self.file_count,
            "doneBytes": self.done_bytes,
            "totalBytes": self.total_bytes,
        })
    }
}
