use std::path::PathBuf;

/// The arguments of `voigic install`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InstallArguments {
    /// The runtimes to install. `all` becomes every runtime.
    pub runtimes: Vec<String>,
    /// True when the user agreed on the command line.
    pub yes: bool,
    /// A folder that already holds the files, instead of the download.
    pub from: Option<PathBuf>,
    /// True to only show the plans.
    pub plan_only: bool,
    /// True to answer with JSON lines.
    pub json: bool,
}
