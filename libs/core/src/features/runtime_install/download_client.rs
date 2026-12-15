use crate::shared::background_process::background_command;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use super::install_error::InstallError;

/// How often the client reports the size of the file that curl writes.
const POLL: Duration = Duration::from_millis(200);

/// Downloads `url` into `target` with curl, which Windows 10 and later include.
///
/// While curl runs, the client reports the bytes written so far. When `on_bytes` returns
/// `false`, the client stops curl.
///
/// # Parameters
///
/// - `url`: the address (`https://`, or `file:///` in tests).
/// - `target`: the file to write.
/// - `on_bytes`: receives the bytes written so far. Returns `false` to stop.
///
/// # Errors
///
/// Returns [`InstallError::Cancelled`] when `on_bytes` stops the download, and
/// [`InstallError::Failed`] when curl cannot start or fails.
pub(super) fn download(
    url: &str,
    target: &Path,
    on_bytes: &dyn Fn(u64) -> bool,
) -> Result<(), InstallError> {
    let mut child = background_command("curl")
        .args([
            "--location",
            "--fail",
            "--silent",
            "--show-error",
            "--output",
        ])
        .arg(target)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| InstallError::Failed(format!("cannot start curl: {error}")))?;
    loop {
        let written = std::fs::metadata(target).map_or(0, |meta| meta.len());
        if !on_bytes(written) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(InstallError::Cancelled);
        }
        if let Some(status) = child
            .try_wait()
            .map_err(|error| InstallError::Failed(format!("curl stopped: {error}")))?
        {
            if status.success() {
                on_bytes(std::fs::metadata(target).map_or(0, |meta| meta.len()));
                return Ok(());
            }
            let output = child.wait_with_output().ok();
            let stderr = output
                .map(|output| String::from_utf8_lossy(&output.stderr).trim().to_owned())
                .unwrap_or_default();
            return Err(InstallError::Failed(format!(
                "cannot download {url}: curl {status} {stderr}"
            )));
        }
        std::thread::sleep(POLL);
    }
}
