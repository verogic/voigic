use tauri::{AppHandle, Emitter, Manager, State};

use super::launch_files_store::LaunchFiles;

/// Keeps recipe files that the system asks voigic to open, tells the window, and brings the
/// window to the front.
///
/// # Parameters
///
/// - `app`: the application.
/// - `paths`: the recipe paths. Nothing happens when it is empty.
pub fn receive_launch_files(app: &AppHandle, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    app.state::<LaunchFiles>().add(paths);
    let _ = app.emit("launch-files", ());
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Gives the window the recipe files that wait for it.
///
/// # Parameters
///
/// - `files`: the waiting files.
///
/// # Returns
///
/// The paths, oldest first. Each file is given once.
#[tauri::command]
pub fn take_launch_files(files: State<'_, LaunchFiles>) -> Vec<String> {
    files.take()
}
