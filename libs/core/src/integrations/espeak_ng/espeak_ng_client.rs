use crate::shared::background_process::background_command;
use crate::shared::system_programs::find_program;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use super::espeak_ng_error::EspeakNgError;

/// The environment variable that names the espeak-ng program.
pub const ESPEAK_NG_ENV: &str = "VOIGIC_ESPEAK_NG";

/// An espeak-ng program on this computer.
#[derive(Debug, Clone)]
pub struct EspeakNg {
    program: PathBuf,
    data_path: Option<PathBuf>,
}

impl EspeakNg {
    /// Uses an espeak-ng program.
    ///
    /// # Parameters
    ///
    /// - `program`: the program file.
    /// - `data_path`: the folder that holds `espeak-ng-data`, or `None` for the program's own.
    ///
    /// # Returns
    ///
    /// The client.
    pub fn new(program: PathBuf, data_path: Option<PathBuf>) -> Self {
        Self { program, data_path }
    }

    /// Finds espeak-ng: the given program, then [`ESPEAK_NG_ENV`], then the PATH, then the
    /// usual install folder on Windows, then the Homebrew and Linux package folders.
    ///
    /// When the program's folder holds `espeak-ng-data`, that folder becomes the data path.
    /// An espeak-ng that was extracted but not installed (no registry entry) needs it, or it
    /// stops with an access violation.
    ///
    /// # Parameters
    ///
    /// - `explicit`: a program that the user named, if any.
    ///
    /// # Returns
    ///
    /// The client.
    ///
    /// # Errors
    ///
    /// Returns [`EspeakNgError::NotFound`] when no program exists.
    pub fn find(explicit: Option<&Path>) -> Result<Self, EspeakNgError> {
        let name = if cfg!(windows) {
            "espeak-ng.exe"
        } else {
            "espeak-ng"
        };
        let from_env = std::env::var_os(ESPEAK_NG_ENV).map(PathBuf::from);
        let on_path = std::env::var_os("PATH")
            .map(|paths| {
                std::env::split_paths(&paths)
                    .map(|dir| dir.join(name))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let installed =
            cfg!(windows).then(|| PathBuf::from(r"C:\Program Files\eSpeak NG").join(name));
        // Homebrew and the Linux package managers, which a desktop app's PATH can leave out.
        let packaged = find_program(name);
        explicit
            .map(Path::to_path_buf)
            .into_iter()
            .chain(from_env)
            .chain(on_path)
            .chain(installed)
            .chain(packaged)
            .find(|candidate| candidate.is_file())
            .map(|program| {
                let data = Self::data_beside(&program);
                Self::new(program, data)
            })
            .ok_or(EspeakNgError::NotFound)
    }

    /// The folder beside a program that holds `espeak-ng-data`, if there is one.
    fn data_beside(program: &Path) -> Option<PathBuf> {
        program
            .parent()
            .filter(|folder| folder.join("espeak-ng-data").is_dir())
            .map(Path::to_path_buf)
    }

    /// The program file.
    ///
    /// # Returns
    ///
    /// The path.
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// Turns text into IPA with `espeak-ng -q -b 1 --ipa -v <voice>`, the text on standard input.
    ///
    /// The output holds one line for each clause, with stress marks and without phoneme
    /// separators.
    ///
    /// # Parameters
    ///
    /// - `text`: the text, without line breaks.
    /// - `voice`: the espeak-ng voice, such as `en-gb`.
    ///
    /// # Returns
    ///
    /// What espeak-ng wrote on standard output.
    ///
    /// # Errors
    ///
    /// Returns [`EspeakNgError`] when the program cannot run, fails, or writes text that is not
    /// UTF-8.
    pub fn to_ipa(&self, text: &str, voice: &str) -> Result<String, EspeakNgError> {
        let run_error = |source| EspeakNgError::Run {
            program: self.program.clone(),
            source,
        };
        let mut command = background_command(&self.program);
        command.args(["-q", "-b", "1", "--ipa", "-v", voice]);
        if let Some(data) = &self.data_path {
            command.arg(format!("--path={}", data.display()));
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(run_error)?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes()).map_err(run_error)?;
        }
        let output = child.wait_with_output().map_err(run_error)?;
        if !output.status.success() {
            return Err(EspeakNgError::Failed {
                status: output.status.to_string(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }
        String::from_utf8(output.stdout).map_err(|_| EspeakNgError::Encoding)
    }
}
