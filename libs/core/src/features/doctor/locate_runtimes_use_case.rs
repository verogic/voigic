use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::doctor_error::DoctorError;
use super::doctor_report_contract::{DoctorReport, Origin, RuntimeStatus};
use crate::features::runtime_install::{managed_folder, managed_program};
use crate::features::speak::SpeakerFiles;
use crate::integrations::espeak_ng::{EspeakNg, ESPEAK_NG_ENV};
use crate::integrations::onnx_runtime::{find_onnx_runtime, ONNX_RUNTIME_ENV};

/// The environment variable that names the model folder.
pub const MODEL_DIR_ENV: &str = "VOIGIC_MODEL_DIR";
/// The model file in the model folder.
pub const MODEL_FILE: &str = "kokoro-v1.0.onnx";
/// The voices file in the model folder.
pub const VOICES_FILE: &str = "voices-v1.0.bin";

/// Files and programs that the user named, which win over every other place.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuntimeOverrides {
    /// The folder with the model and the voices.
    pub model_folder: Option<PathBuf>,
    /// The ONNX Runtime library file.
    pub onnx_runtime: Option<PathBuf>,
    /// The espeak-ng program.
    pub espeak_ng: Option<PathBuf>,
}

/// What voigic found, ready to open a speaker.
#[derive(Debug, Clone)]
pub struct LocatedRuntimes {
    /// The folder with the model and the voices.
    pub model_folder: Option<PathBuf>,
    /// The ONNX Runtime library file.
    pub onnx_runtime: Option<PathBuf>,
    /// The espeak-ng program and its data folder.
    pub espeak: Option<EspeakNg>,
    /// The same, for a person.
    pub report: DoctorReport,
}

impl LocatedRuntimes {
    /// The files that a speaker needs.
    ///
    /// # Returns
    ///
    /// The files.
    ///
    /// # Errors
    ///
    /// Returns [`DoctorError::Missing`] with the missing runtimes.
    pub fn speaker_files(&self) -> Result<SpeakerFiles, DoctorError> {
        match (&self.model_folder, &self.onnx_runtime, &self.espeak) {
            (Some(model), Some(onnx_runtime), Some(espeak)) => Ok(SpeakerFiles {
                model: model.join(MODEL_FILE),
                voices: model.join(VOICES_FILE),
                onnx_runtime: onnx_runtime.clone(),
                espeak: espeak.clone(),
            }),
            _ => Err(DoctorError::Missing(self.report.missing())),
        }
    }
}

/// Finds the runtimes. For each one the order is: what the user named, then the environment
/// variable, then what `voigic install` put in `~/.voigic/runtimes`, then the computer's own copy.
///
/// # Parameters
///
/// - `home`: the user's home folder, or `None` to skip the installed runtimes.
/// - `overrides`: what the user named.
///
/// # Returns
///
/// What voigic found, with a report.
pub fn locate_runtimes(home: Option<&Path>, overrides: &RuntimeOverrides) -> LocatedRuntimes {
    locate_with(home, overrides, &|name| std::env::var_os(name))
}

fn locate_with(
    home: Option<&Path>,
    overrides: &RuntimeOverrides,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> LocatedRuntimes {
    let managed = |runtime: &str| home.and_then(|home| managed_folder(home, runtime));
    let version_of = |folder: &Path| {
        folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
    };

    // The model folder must hold both files.
    let complete =
        |folder: &PathBuf| folder.join(MODEL_FILE).is_file() && folder.join(VOICES_FILE).is_file();
    let managed_kokoro = managed("kokoro").map(|(folder, _)| folder);
    let model = [
        (overrides.model_folder.clone(), Origin::Named),
        (env(MODEL_DIR_ENV).map(PathBuf::from), Origin::Environment),
        (managed_kokoro.clone(), Origin::Managed),
    ]
    .into_iter()
    .find_map(|(folder, origin)| folder.filter(complete).map(|folder| (folder, origin)));

    // ONNX Runtime: the client knows the named file, the variable and the file beside voigic.
    let managed_ort = home.and_then(|home| managed_program(home, "onnxruntime"));
    let onnx_runtime = if overrides.onnx_runtime.is_some() || env(ONNX_RUNTIME_ENV).is_some() {
        find_onnx_runtime(overrides.onnx_runtime.as_deref()).ok()
    } else {
        managed_ort.clone().or_else(|| find_onnx_runtime(None).ok())
    };
    let ort_origin = |path: &PathBuf| {
        if overrides.onnx_runtime.as_ref() == Some(path) {
            Origin::Named
        } else if env(ONNX_RUNTIME_ENV).map(PathBuf::from).as_ref() == Some(path) {
            Origin::Environment
        } else if managed_ort.as_ref() == Some(path) {
            Origin::Managed
        } else {
            Origin::System
        }
    };

    // espeak-ng: the client knows the named program, the variable, the PATH and the install
    // folder. The managed copy comes before the PATH.
    let managed_espeak = home.and_then(|home| managed_program(home, "espeak-ng"));
    let espeak = if overrides.espeak_ng.is_some() || env(ESPEAK_NG_ENV).is_some() {
        EspeakNg::find(overrides.espeak_ng.as_deref()).ok()
    } else {
        EspeakNg::find(managed_espeak.as_deref()).ok()
    };
    let espeak_origin = |path: &Path| {
        if overrides.espeak_ng.as_deref() == Some(path) {
            Origin::Named
        } else if env(ESPEAK_NG_ENV).map(PathBuf::from).as_deref() == Some(path) {
            Origin::Environment
        } else if managed_espeak.as_deref() == Some(path) {
            Origin::Managed
        } else {
            Origin::System
        }
    };

    let managed_version = |runtime: &str, origin: Option<Origin>| {
        (origin == Some(Origin::Managed))
            .then(|| managed(runtime).and_then(|(folder, _)| version_of(&folder)))
            .flatten()
    };
    let model_origin = model.as_ref().map(|(_, origin)| *origin);
    let ort_found_origin = onnx_runtime.as_ref().map(ort_origin);
    let espeak_found_origin = espeak.as_ref().map(|found| espeak_origin(found.program()));
    let report = DoctorReport {
        runtimes: vec![
            RuntimeStatus {
                runtime: "kokoro".to_string(),
                title: "Kokoro v1.0 model and voices".to_string(),
                path: model.as_ref().map(|(folder, _)| folder.clone()),
                origin: model_origin,
                version: managed_version("kokoro", model_origin),
            },
            RuntimeStatus {
                runtime: "onnxruntime".to_string(),
                title: "ONNX Runtime".to_string(),
                path: onnx_runtime.clone(),
                origin: ort_found_origin,
                version: managed_version("onnxruntime", ort_found_origin),
            },
            RuntimeStatus {
                runtime: "espeak-ng".to_string(),
                title: "espeak-ng".to_string(),
                path: espeak.as_ref().map(|found| found.program().to_path_buf()),
                origin: espeak_found_origin,
                version: managed_version("espeak-ng", espeak_found_origin),
            },
        ],
    };
    LocatedRuntimes {
        model_folder: model.map(|(folder, _)| folder),
        onnx_runtime,
        espeak,
        report,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("voigic-locate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn install(home: &Path, runtime: &str, version: &str, files: &[&str], program: &str) {
        let folder = home.join(".voigic/runtimes").join(runtime).join(version);
        for file in files {
            let path = folder.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"x").unwrap();
        }
        std::fs::write(
            folder.join("install.json"),
            format!(r#"{{ "version": "{version}", "program": "{program}" }}"#),
        )
        .unwrap();
    }

    #[test]
    fn installed_runtimes_are_found_and_reported_as_managed() {
        let home = temp("managed");
        install(
            &home,
            "kokoro",
            "1.0",
            &[MODEL_FILE, VOICES_FILE],
            MODEL_FILE,
        );
        install(
            &home,
            "onnxruntime",
            "1.32.0",
            &["lib/onnxruntime.dll"],
            "lib/onnxruntime.dll",
        );
        install(
            &home,
            "espeak-ng",
            "1.52.0",
            &[
                "eSpeak NG/espeak-ng.exe",
                "eSpeak NG/espeak-ng-data/phontab",
            ],
            "eSpeak NG/espeak-ng.exe",
        );
        let located = locate_with(Some(&home), &RuntimeOverrides::default(), &|_| None);
        assert!(located.report.ready(), "{:?}", located.report);
        for status in &located.report.runtimes {
            assert_eq!(status.origin, Some(Origin::Managed), "{}", status.runtime);
        }
        assert_eq!(located.report.runtimes[0].version.as_deref(), Some("1.0"));
        assert!(located.speaker_files().is_ok());
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn a_named_model_folder_wins_and_an_incomplete_one_is_skipped() {
        let home = temp("named");
        install(
            &home,
            "kokoro",
            "1.0",
            &[MODEL_FILE, VOICES_FILE],
            MODEL_FILE,
        );
        let named = home.join("mine");
        std::fs::create_dir_all(&named).unwrap();
        std::fs::write(named.join(MODEL_FILE), b"x").unwrap();
        let overrides = RuntimeOverrides {
            model_folder: Some(named.clone()),
            ..RuntimeOverrides::default()
        };
        // Without the voices file, the named folder is incomplete.
        let located = locate_with(Some(&home), &overrides, &|_| None);
        assert_eq!(located.report.runtimes[0].origin, Some(Origin::Managed));
        std::fs::write(named.join(VOICES_FILE), b"x").unwrap();
        let located = locate_with(Some(&home), &overrides, &|_| None);
        assert_eq!(located.model_folder, Some(named));
        assert_eq!(located.report.runtimes[0].origin, Some(Origin::Named));
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn missing_runtimes_are_listed() {
        let home = temp("missing");
        let located = locate_with(Some(&home), &RuntimeOverrides::default(), &|_| None);
        assert!(located.report.missing().contains(&"kokoro".to_string()));
        let error = located.speaker_files().unwrap_err();
        assert!(error.to_string().contains("kokoro"));
        let _ = std::fs::remove_dir_all(home);
    }
}
