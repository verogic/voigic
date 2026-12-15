//! The recipe files that the system asks voigic to open: a double-click on a `.voigic` file, "Open
//! with", or a file given on the command line. A second voigic start hands its files to the open
//! window, so one window holds them all.

mod launch_files_handler;
mod launch_files_store;
mod recipe_path_policy;

pub use launch_files_handler::{receive_launch_files, take_launch_files};
pub use launch_files_store::LaunchFiles;
pub use recipe_path_policy::recipe_paths;
