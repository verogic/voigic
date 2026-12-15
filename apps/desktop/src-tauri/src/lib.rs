//! The Rust side of the voigic desktop app: the native menu, the navigation guard, the runtimes
//! (doctor, installs, device check), the voice designer and the narration commands.

mod features;

use features::app_menu::setup_app_menu;
use features::engine::Engine;
use features::narration::{narration_handler, NarrationStore};
use features::navigation_guard::navigation_guard;
use features::runtimes::{runtimes_handler, InstallState};
use features::voice_designer::voice_designer_handler;

/// Starts the voigic window and runs until the user closes it.
///
/// # Panics
///
/// Panics when Tauri cannot start the application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(navigation_guard())
        .manage(Engine::default())
        .manage(InstallState::default())
        .manage(NarrationStore::default())
        .setup(|app| {
            setup_app_menu(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            runtimes_handler::runtime_report,
            runtimes_handler::install_runtime,
            runtimes_handler::cancel_install,
            runtimes_handler::check_device,
            voice_designer_handler::engine_info,
            voice_designer_handler::speak_text,
            voice_designer_handler::read_recipe_file,
            voice_designer_handler::write_recipe_file,
            narration_handler::narrate_script,
            narration_handler::stop_narration,
            narration_handler::narration_audio,
            narration_handler::export_narration,
            narration_handler::narration_tools,
            narration_handler::read_text_file,
            narration_handler::write_pronunciations_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Tauri application");
}
