//! Installs a runtime with the system's package manager, for the runtimes that have no official
//! download for this system (espeak-ng on macOS and Linux). voigic then finds the program where
//! the package manager put it.

use std::path::PathBuf;

use crate::shared::background_process::background_command;
use crate::shared::system_programs::find_program;

use super::install_error::InstallError;
use super::install_plan_contract::SystemPackage;

/// Installs the first package whose manager this computer has, and finds its program.
///
/// # Parameters
///
/// - `packages`: the choices, in the order to try their managers.
///
/// # Returns
///
/// The installed program.
///
/// # Errors
///
/// Returns [`InstallError::Failed`] when no manager is there, when a Linux manager has no pkexec
/// to ask for the password, when the manager fails, or when the program is not there after it.
pub(super) fn install_package(packages: &[SystemPackage]) -> Result<PathBuf, InstallError> {
    let (package, manager) = packages
        .iter()
        .find_map(|package| find_program(&package.manager).map(|path| (package, path)))
        .ok_or_else(|| {
            let commands: Vec<String> = packages.iter().map(SystemPackage::command).collect();
            InstallError::Failed(format!(
                "no package manager voigic knows is on this computer. Install it with one of: {}",
                commands.join("; ")
            ))
        })?;
    let mut command = if package.needs_admin() {
        let pkexec = find_program("pkexec").ok_or_else(|| {
            InstallError::Failed(format!(
                "voigic cannot ask for the administrator password here. Run: {}",
                package.command()
            ))
        })?;
        let mut command = background_command(pkexec);
        command.arg(&manager);
        command
    } else {
        background_command(&manager)
    };
    let status = command
        .args(package.install_args())
        .status()
        .map_err(|error| {
            InstallError::Failed(format!("cannot start {}: {error}", package.manager))
        })?;
    if !status.success() {
        return Err(InstallError::Failed(format!(
            "{} stopped ({status}). Run: {}",
            package.manager,
            package.command()
        )));
    }
    find_program(&package.program).ok_or_else(|| {
        InstallError::Failed(format!(
            "{} installed {}, but voigic cannot find {}",
            package.manager, package.name, package.program
        ))
    })
}
