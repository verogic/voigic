use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde_json::json;
use sha2::{Digest, Sha256};

use super::consent_policy::{check_consent, Consent};
use super::download_client::download;
use super::install_error::InstallError;
use super::install_plan_contract::{
    InstallPlan, InstallProgress, InstallSource, InstallStep, PlannedFile,
};
use super::msi_client::extract_msi;
use super::package_manager_client::install_package;
use crate::features::parler_model::build_parler_model;

/// The runtime whose files voigic builds after the download: the official Parler-TTS weights
/// become the float16 weight files of voigic's graphs.
const PARLER_RUNTIME: &str = "parler-tts";

/// The block size for copying and hashing.
const BLOCK: usize = 1 << 20;

/// Installs the runtime of `plan`: fetches each file, checks it against its pin, and extracts it
/// into the plan's folder.
///
/// Nothing is left half-installed: the work happens in a folder beside the target, which moves
/// into place at the end. When the runtime is already installed, nothing is fetched.
///
/// # Parameters
///
/// - `plan`: what to install, from `plan_install`.
/// - `consent`: what the user agreed to.
/// - `source`: the official addresses, or a local folder that holds the same files.
/// - `on_progress`: receives each step. Returns `false` to stop the installation.
///
/// # Returns
///
/// The runtime's main file.
///
/// # Errors
///
/// Returns [`InstallError::NotAgreed`] without consent, [`InstallError::ChecksumMismatch`] when
/// a file is not the pinned one, [`InstallError::Cancelled`] when `on_progress` stops it, and
/// [`InstallError::Failed`] when a step fails.
pub fn install_runtime(
    plan: &InstallPlan,
    consent: &Consent,
    source: &InstallSource,
    on_progress: &dyn Fn(&InstallProgress) -> bool,
) -> Result<PathBuf, InstallError> {
    check_consent(plan, consent)?;
    if !plan.packages.is_empty() {
        // The package manager shows no progress that voigic can read, so one step covers it all.
        let step = InstallProgress {
            step: InstallStep::Installing,
            file: plan.packages[0].name.clone(),
            file_number: 1,
            file_count: 1,
            done_bytes: 0,
            total_bytes: 0,
        };
        if !on_progress(&step) {
            return Err(InstallError::Cancelled);
        }
        return install_package(&plan.packages);
    }
    let program = plan
        .program
        .split('/')
        .fold(plan.folder.clone(), |path, part| path.join(part));
    if plan.folder.join("install.json").is_file() && program.is_file() {
        return Ok(program);
    }
    let parent = plan
        .folder
        .parent()
        .ok_or_else(|| InstallError::Failed("the install folder has no parent".to_string()))?;
    let work = parent.join(format!(".installing-{}", plan.version));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(work.join("files")).map_err(failed)?;
    std::fs::create_dir_all(work.join("downloads")).map_err(failed)?;
    let result = fetch_all(plan, source, &work, on_progress)
        .and_then(|()| build_after_download(plan, &work.join("files"), on_progress))
        .and_then(|()| {
            let _ = std::fs::remove_dir_all(&plan.folder);
            std::fs::rename(work.join("files"), &plan.folder).map_err(failed)?;
            std::fs::write(
                plan.folder.join("install.json"),
                json!({
                    "runtime": plan.runtime,
                    "version": plan.version,
                    "program": plan.program,
                    "licence": plan.licence.id,
                    "source": plan.source,
                    "files": plan.files.iter().map(|file| json!({
                        "url": file.url,
                        "sha256": file.sha256,
                    })).collect::<Vec<_>>(),
                })
                .to_string(),
            )
            .map_err(failed)
        });
    let _ = std::fs::remove_dir_all(&work);
    result?;
    if program.is_file() {
        Ok(program)
    } else {
        Err(InstallError::Failed(format!(
            "{} was extracted but {} is not in it",
            plan.title, plan.program
        )))
    }
}

/// Builds the model of a runtime whose download is only its source: for Parler-TTS, the weight
/// files from `model.safetensors`, which is then deleted.
fn build_after_download(
    plan: &InstallPlan,
    files: &Path,
    on_progress: &dyn Fn(&InstallProgress) -> bool,
) -> Result<(), InstallError> {
    if plan.runtime != PARLER_RUNTIME {
        return Ok(());
    }
    let source = files.join("model.safetensors");
    let built = build_parler_model(
        &source,
        &files.join("tokenizer.json"),
        files,
        &|done, total| {
            on_progress(&InstallProgress {
                step: InstallStep::Extracting,
                file: "model.safetensors".to_string(),
                file_number: plan.files.len(),
                file_count: plan.files.len(),
                done_bytes: done,
                total_bytes: total,
            })
        },
    );
    let _ = std::fs::remove_file(&source);
    built.map_err(InstallError::Failed)
}

fn fetch_all(
    plan: &InstallPlan,
    source: &InstallSource,
    work: &Path,
    on_progress: &dyn Fn(&InstallProgress) -> bool,
) -> Result<(), InstallError> {
    let count = plan.files.len();
    for (index, file) in plan.files.iter().enumerate() {
        let report = |step: InstallStep, done_bytes: u64| {
            on_progress(&InstallProgress {
                step,
                file: file.name().to_string(),
                file_number: index + 1,
                file_count: count,
                done_bytes,
                total_bytes: file.size_bytes,
            })
        };
        let fetched = work.join("downloads").join(file.name());
        match source {
            InstallSource::Download => download(&file.url, &fetched, &|bytes| {
                report(InstallStep::Downloading, bytes)
            })?,
            InstallSource::LocalFolder(folder) => {
                copy_with_progress(&folder.join(file.name()), &fetched, &|bytes| {
                    report(InstallStep::Copying, bytes)
                })?
            }
        }
        let found = sha256_with_progress(&fetched, &|bytes| report(InstallStep::Verifying, bytes))?;
        if !found.eq_ignore_ascii_case(&file.sha256) {
            return Err(InstallError::ChecksumMismatch {
                file: file.name().to_string(),
                expected: file.sha256.clone(),
                found,
            });
        }
        if !report(InstallStep::Extracting, 0) {
            return Err(InstallError::Cancelled);
        }
        extract(file, &fetched, &work.join("files"))?;
    }
    Ok(())
}

fn extract(file: &PlannedFile, fetched: &Path, into: &Path) -> Result<(), InstallError> {
    match file.archive.as_str() {
        "file" => std::fs::rename(fetched, into.join(file.name())).map_err(failed),
        "zip" => {
            let opened = std::fs::File::open(fetched).map_err(failed)?;
            zip::ZipArchive::new(opened)
                .and_then(|mut zipped| zipped.extract(into))
                .map_err(|error| InstallError::Failed(format!("cannot extract the zip: {error}")))
        }
        "tgz" => {
            let opened = std::fs::File::open(fetched).map_err(failed)?;
            tar::Archive::new(flate2::read::GzDecoder::new(opened))
                .unpack(into)
                .map_err(|error| InstallError::Failed(format!("cannot extract the tgz: {error}")))
        }
        "msi" => {
            extract_msi(fetched, into)?;
            // msiexec /a also puts a copy of the package into the folder.
            let _ = std::fs::remove_file(into.join(file.name()));
            Ok(())
        }
        other => Err(InstallError::Failed(format!(
            "voigic does not know the archive kind {other:?}"
        ))),
    }
}

fn copy_with_progress(
    from: &Path,
    to: &Path,
    on_bytes: &dyn Fn(u64) -> bool,
) -> Result<(), InstallError> {
    let mut input = std::fs::File::open(from).map_err(|error| {
        InstallError::Failed(format!("cannot read {}: {error}", from.display()))
    })?;
    let mut output = std::fs::File::create(to).map_err(failed)?;
    let mut buffer = vec![0u8; BLOCK];
    let mut done = 0u64;
    loop {
        let read = input.read(&mut buffer).map_err(failed)?;
        if read == 0 {
            return Ok(());
        }
        output.write_all(&buffer[..read]).map_err(failed)?;
        done += read as u64;
        if !on_bytes(done) {
            return Err(InstallError::Cancelled);
        }
    }
}

fn sha256_with_progress(
    file: &Path,
    on_bytes: &dyn Fn(u64) -> bool,
) -> Result<String, InstallError> {
    let mut input = std::fs::File::open(file).map_err(failed)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; BLOCK];
    let mut done = 0u64;
    loop {
        let read = input.read(&mut buffer).map_err(failed)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        done += read as u64;
        if !on_bytes(done) {
            return Err(InstallError::Cancelled);
        }
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn failed(error: impl std::fmt::Display) -> InstallError {
    InstallError::Failed(error.to_string())
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::features::runtime_install::plan_install;

    fn agreed() -> Consent {
        Consent {
            agreed: true,
            ..Consent::default()
        }
    }

    fn sha(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    /// A plan whose files are made here: a plain file and a zip, read through `file:///`.
    fn local_plan(name: &str, break_pin: bool) -> (InstallPlan, PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("voigic-install-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let offered = dir.join("offered");
        std::fs::create_dir_all(&offered).unwrap();
        std::fs::write(offered.join("model.onnx"), b"model bytes").unwrap();
        let zip_path = offered.join("tool.zip");
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
        writer
            .start_file("bin/tool", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"program").unwrap();
        writer.finish().unwrap();
        let url = |file: &Path| format!("file:///{}", file.to_string_lossy().replace('\\', "/"));
        let mut plan = plan_install("kokoro", "windows-x86_64", &dir).unwrap();
        plan.version = "9.9".to_string();
        plan.folder = dir.join(".voigic/runtimes/kokoro/9.9");
        plan.program = "bin/tool".to_string();
        plan.files = vec![
            PlannedFile {
                url: url(&offered.join("model.onnx")),
                sha256: if break_pin {
                    "0".repeat(64)
                } else {
                    sha(b"model bytes")
                },
                size_bytes: 11,
                archive: "file".to_string(),
            },
            PlannedFile {
                url: url(&zip_path),
                sha256: sha(&std::fs::read(&zip_path).unwrap()),
                size_bytes: std::fs::metadata(&zip_path).unwrap().len(),
                archive: "zip".to_string(),
            },
        ];
        (plan, dir)
    }

    #[test]
    fn downloads_that_match_their_pins_are_extracted_and_recorded() {
        let (plan, dir) = local_plan("good", false);
        let steps = Mutex::new(Vec::new());
        let program = install_runtime(&plan, &agreed(), &InstallSource::Download, &|progress| {
            let mut steps = steps.lock().unwrap();
            let entry = (progress.file_number, progress.step.name());
            if steps.last() != Some(&entry) {
                steps.push(entry);
            }
            true
        })
        .unwrap();
        assert!(program.is_file());
        assert!(plan.folder.join("model.onnx").is_file());
        assert!(plan.folder.join("install.json").is_file());
        assert_eq!(
            *steps.lock().unwrap(),
            [
                (1, "downloading"),
                (1, "verifying"),
                (1, "extracting"),
                (2, "downloading"),
                (2, "verifying"),
                (2, "extracting"),
            ]
        );
        // A second time finds it installed and fetches nothing.
        let again = install_runtime(&plan, &agreed(), &InstallSource::Download, &|_| {
            panic!("should not fetch again")
        })
        .unwrap();
        assert_eq!(again, program);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_tgz_is_extracted_like_a_zip() {
        let (mut plan, dir) = local_plan("tgz", false);
        let tgz_path = dir.join("offered").join("runtime.tgz");
        let encoder = flate2::write::GzEncoder::new(
            std::fs::File::create(&tgz_path).unwrap(),
            flate2::Compression::fast(),
        );
        let mut builder = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_size(7);
        header.set_mode(0o755);
        header.set_cksum();
        builder
            .append_data(
                &mut header,
                "runtime-1.0/lib/libruntime.so.1.0",
                &b"library"[..],
            )
            .unwrap();
        builder.into_inner().unwrap().finish().unwrap();
        let url = format!("file:///{}", tgz_path.to_string_lossy().replace('\\', "/"));
        plan.program = "runtime-1.0/lib/libruntime.so.1.0".to_string();
        plan.files = vec![PlannedFile {
            url,
            sha256: sha(&std::fs::read(&tgz_path).unwrap()),
            size_bytes: std::fs::metadata(&tgz_path).unwrap().len(),
            archive: "tgz".to_string(),
        }];
        let program =
            install_runtime(&plan, &agreed(), &InstallSource::Download, &|_| true).unwrap();
        assert_eq!(std::fs::read(program).unwrap(), b"library");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_local_folder_is_checked_like_a_download() {
        let (plan, dir) = local_plan("local", false);
        let source = InstallSource::LocalFolder(dir.join("offered"));
        let program = install_runtime(&plan, &agreed(), &source, &|_| true).unwrap();
        assert!(program.is_file());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_that_does_not_match_its_pin_installs_nothing() {
        let (plan, dir) = local_plan("bad", true);
        let error =
            install_runtime(&plan, &agreed(), &InstallSource::Download, &|_| true).unwrap_err();
        assert!(
            matches!(error, InstallError::ChecksumMismatch { ref file, .. } if file == "model.onnx"),
            "{error}"
        );
        assert!(!plan.folder.exists());
        assert!(!plan
            .folder
            .parent()
            .unwrap()
            .join(".installing-9.9")
            .exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_user_can_stop_an_installation() {
        let (plan, dir) = local_plan("stop", false);
        let source = InstallSource::LocalFolder(dir.join("offered"));
        let error = install_runtime(&plan, &agreed(), &source, &|_| false).unwrap_err();
        assert!(matches!(error, InstallError::Cancelled), "{error}");
        assert!(!plan.folder.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn nothing_is_fetched_without_consent() {
        let (plan, dir) = local_plan("consent", false);
        let error = install_runtime(
            &plan,
            &Consent::default(),
            &InstallSource::Download,
            &|_| panic!("should not fetch"),
        )
        .unwrap_err();
        assert!(matches!(error, InstallError::NotAgreed(_)));
        let _ = std::fs::remove_dir_all(dir);
    }
}
