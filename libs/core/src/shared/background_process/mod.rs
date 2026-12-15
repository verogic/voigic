//! Starts outside programs (espeak-ng, curl, msiexec, FFmpeg) with no console window, so that
//! the desktop window does not flash a console for each call.

mod background_command_client;

pub use background_command_client::background_command;
