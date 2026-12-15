//! The Rust side of the voigic desktop app. Milestone 3 adds the voice designer commands.

/// Starts the voigic window and runs until the user closes it.
///
/// # Panics
///
/// Panics when Tauri cannot start the application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running the Tauri application");
}
