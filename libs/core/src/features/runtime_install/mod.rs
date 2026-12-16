//! Installs what voigic needs (the Kokoro model and voices, espeak-ng, ONNX Runtime) into the
//! user's own folder, from the official source, only after the user agreed.
//!
//! The downloads are pinned: version, address, size and sha256 are in `runtime_downloads.json`,
//! and a file that does not match is thrown away. The pattern follows loomgic's
//! `runtime_install`. Files go under `<home>/.voigic/runtimes/<runtime>/<version>`, and nothing
//! needs administrator rights: the espeak-ng MSI is extracted, not installed.

mod consent_policy;
mod download_client;
mod install_error;
mod install_plan_contract;
mod install_runtime_use_case;
mod managed_runtime_store;
mod msi_client;
mod package_manager_client;
mod plan_install_use_case;

pub use consent_policy::{check_consent, Consent};
pub use install_error::InstallError;
pub use install_plan_contract::{
    InstallPlan, InstallProgress, InstallSource, InstallStep, LicenceInfo, PlannedFile,
    SystemPackage,
};
pub use install_runtime_use_case::install_runtime;
pub use managed_runtime_store::{
    home_folder, managed_folder, managed_program, remove_managed_runtime,
};
pub use plan_install_use_case::{
    installable_runtimes, plan_install, this_platform, EXPERIMENTAL_RUNTIMES,
};
