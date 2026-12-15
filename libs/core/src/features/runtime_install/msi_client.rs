use crate::shared::background_process::background_command;
use std::path::Path;

use super::install_error::InstallError;

/// Extracts the files of an MSI package into a folder with `msiexec /a` (an administrative
/// install). This writes no registry entry, adds nothing to "Installed apps", and needs no
/// administrator rights.
///
/// # Parameters
///
/// - `msi`: the package.
/// - `into`: the folder for the files. It becomes `TARGETDIR`.
///
/// # Errors
///
/// Returns [`InstallError::Failed`] when msiexec cannot start or fails.
pub(super) fn extract_msi(msi: &Path, into: &Path) -> Result<(), InstallError> {
    let failed = |reason: String| InstallError::Failed(format!("cannot extract the MSI: {reason}"));
    let msi = std::path::absolute(msi).map_err(|error| failed(error.to_string()))?;
    let into = std::path::absolute(into).map_err(|error| failed(error.to_string()))?;
    let status = background_command("msiexec")
        .arg("/a")
        .arg(&msi)
        .arg("/qn")
        .arg(format!("TARGETDIR={}", into.display()))
        .status()
        .map_err(|error| failed(error.to_string()))?;
    if status.success() {
        Ok(())
    } else {
        Err(failed(format!("msiexec {status}")))
    }
}
