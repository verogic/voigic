use std::ffi::OsStr;
use std::process::Command;

/// Windows' `CREATE_NO_WINDOW` process creation flag.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A command for an outside program that opens no console window on Windows. On other systems
/// it is a plain [`Command`].
///
/// # Parameters
///
/// - `program`: the program name or path.
///
/// # Returns
///
/// The command, ready for its arguments.
pub fn background_command(program: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}
