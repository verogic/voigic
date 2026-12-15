use std::path::PathBuf;

use serde_json::{json, Value};

/// Where voigic found a runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The user named it (a command-line option or a setting).
    Named,
    /// An environment variable named it.
    Environment,
    /// `voigic install` put it in `~/.voigic/runtimes`.
    Managed,
    /// It was on the computer already: the PATH, the usual install folder, or beside voigic.
    System,
}

impl Origin {
    /// The origin's name for JSON and text.
    ///
    /// # Returns
    ///
    /// A lower-case word.
    pub fn name(self) -> &'static str {
        match self {
            Origin::Named => "named",
            Origin::Environment => "environment",
            Origin::Managed => "managed",
            Origin::System => "system",
        }
    }
}

/// What voigic knows about one runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeStatus {
    /// `kokoro`, `onnxruntime` or `espeak-ng`, as `voigic install` names it.
    pub runtime: String,
    /// The name to show.
    pub title: String,
    /// The file or folder that voigic uses, when found.
    pub path: Option<PathBuf>,
    /// Where it was found.
    pub origin: Option<Origin>,
    /// The version, when voigic installed it.
    pub version: Option<String>,
}

impl RuntimeStatus {
    /// Whether voigic found it.
    ///
    /// # Returns
    ///
    /// `true` when there is a path.
    pub fn found(&self) -> bool {
        self.path.is_some()
    }

    /// The status as JSON.
    ///
    /// # Returns
    ///
    /// An object with camelCase keys.
    pub fn to_value(&self) -> Value {
        json!({
            "runtime": self.runtime,
            "title": self.title,
            "found": self.found(),
            "path": self.path,
            "origin": self.origin.map(Origin::name),
            "version": self.version,
            "command": format!("voigic install {} --yes", self.runtime),
        })
    }
}

/// What voigic found on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorReport {
    /// One status for each runtime, in the order of the first-start wizard.
    pub runtimes: Vec<RuntimeStatus>,
}

impl DoctorReport {
    /// The runtimes that are missing.
    ///
    /// # Returns
    ///
    /// Their names.
    pub fn missing(&self) -> Vec<String> {
        self.runtimes
            .iter()
            .filter(|status| !status.found())
            .map(|status| status.runtime.clone())
            .collect()
    }

    /// Whether every runtime is there.
    ///
    /// # Returns
    ///
    /// `true` when nothing is missing.
    pub fn ready(&self) -> bool {
        self.missing().is_empty()
    }

    /// The report as JSON.
    ///
    /// # Returns
    ///
    /// An object with `ready`, `missing` and `runtimes`.
    pub fn to_value(&self) -> Value {
        json!({
            "ready": self.ready(),
            "missing": self.missing(),
            "runtimes": self.runtimes.iter().map(RuntimeStatus::to_value).collect::<Vec<_>>(),
        })
    }
}

/// The result of the device check.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceCheck {
    /// The sentence that voigic spoke.
    pub sentence: String,
    /// The length of the audio.
    pub seconds: f64,
    /// The largest sample, from 0 to 1.
    pub peak: f32,
    /// The time from the start of the check to the audio, in milliseconds. It includes the model
    /// load.
    pub first_sound_ms: u128,
    /// Whether the audio counts as silent.
    pub silent: bool,
}

impl DeviceCheck {
    /// Whether the check passed.
    ///
    /// # Returns
    ///
    /// `true` when the audio is not silent.
    pub fn passed(&self) -> bool {
        !self.silent
    }

    /// What to try when the check failed.
    ///
    /// # Returns
    ///
    /// Advice for a person, or `None` when the check passed.
    pub fn advice(&self) -> Option<&'static str> {
        self.silent.then_some(
            "The test sentence came out silent. Run `voigic install onnxruntime --yes` and \
             `voigic install kokoro --yes` to get the pinned files, then run the check again. \
             If it stays silent, report it with the output of `voigic doctor --json`.",
        )
    }

    /// The result as JSON.
    ///
    /// # Returns
    ///
    /// An object with camelCase keys.
    pub fn to_value(&self) -> Value {
        json!({
            "passed": self.passed(),
            "sentence": self.sentence,
            "seconds": self.seconds,
            "peak": self.peak,
            "firstSoundMs": self.first_sound_ms,
            "silent": self.silent,
            "advice": self.advice(),
        })
    }
}
