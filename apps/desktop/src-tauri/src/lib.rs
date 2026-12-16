//! The Rust side of the voigic desktop app: the native menu, the navigation guard, the runtimes
//! (doctor, installs, device check), the voice designer, the narration commands and the recipe
//! files that the system asks voigic to open.

mod features;
mod integrations;

use features::app_menu::setup_app_menu;
use features::describe_voice::describe_voice_handler;
use features::engine::Engine;
use features::launch_files::{receive_launch_files, recipe_paths, take_launch_files, LaunchFiles};
use features::narration::{narration_handler, NarrationStore};
use features::navigation_guard::navigation_guard;
use features::runtimes::{runtimes_handler, InstallState};
use features::voice_designer::voice_designer_handler;
use tauri::Manager;

/// Starts the voigic window and runs until the user closes it.
///
/// # Panics
///
/// Panics when Tauri cannot start the application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        // First, so that a second start stops before it opens a window.
        .plugin(tauri_plugin_single_instance::init(
            |app, arguments, _folder| {
                receive_launch_files(app, recipe_paths(arguments.into_iter().skip(1)));
            },
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(navigation_guard())
        .manage(Engine::default())
        .manage(InstallState::default())
        .manage(NarrationStore::default())
        .manage(LaunchFiles::default())
        .setup(|app| {
            setup_app_menu(app.handle())?;
            // Windows and Linux give a double-clicked file as an argument.
            app.state::<LaunchFiles>()
                .add(recipe_paths(std::env::args().skip(1)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            runtimes_handler::runtime_report,
            runtimes_handler::install_runtime,
            runtimes_handler::optional_runtime,
            runtimes_handler::cancel_install,
            runtimes_handler::check_device,
            voice_designer_handler::engine_info,
            voice_designer_handler::parler_info,
            voice_designer_handler::speak_text,
            voice_designer_handler::read_recipe_file,
            voice_designer_handler::write_recipe_file,
            describe_voice_handler::ollama_models,
            describe_voice_handler::describe_voice,
            narration_handler::narrate_script,
            narration_handler::stop_narration,
            narration_handler::narration_audio,
            narration_handler::export_narration,
            narration_handler::narration_tools,
            narration_handler::read_text_file,
            narration_handler::write_pronunciations_file,
            take_launch_files,
        ])
        .build(tauri::generate_context!())
        .expect("error while building the Tauri application");
    app.run(|_app, _event| {
        // macOS gives a double-clicked file as an event, also while voigic starts.
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Opened { urls } = _event {
            let paths = urls
                .into_iter()
                .filter_map(|url| url.to_file_path().ok())
                .map(|path| path.to_string_lossy().into_owned());
            receive_launch_files(_app, recipe_paths(paths));
        }
    });
}
