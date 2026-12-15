use tauri::menu::{AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Wry};
use tauri_plugin_opener::OpenerExt;

use super::app_menu_labels_config::{
    ABOUT, APP, CHECK_COMPUTER, EDIT, FILE, HELP, LICENCES, LICENCES_URL, NARRATION, NEW_VOICE,
    OPEN_RECIPE, SAVE_RECIPE, SAVE_RECIPE_AS, SETTINGS, SOURCE, SOURCE_URL, VIEW, VOICE_DESIGNER,
};

/// The event that tells the window which menu item the user chose.
const MENU_COMMAND: &str = "menu-command";

const NEW_VOICE_ID: &str = "new-voice";
const OPEN_RECIPE_ID: &str = "open-recipe";
const SAVE_RECIPE_ID: &str = "save-recipe";
const SAVE_RECIPE_AS_ID: &str = "save-recipe-as";
const SETTINGS_ID: &str = "open-settings";
const CHECK_COMPUTER_ID: &str = "check-computer";
const VOICE_DESIGNER_ID: &str = "show-designer";
const NARRATION_ID: &str = "show-narration";
const LICENCES_ID: &str = "licences";
const SOURCE_ID: &str = "source";

/// The ids that the window answers. The others the menu answers itself.
const WINDOW_COMMANDS: [&str; 8] = [
    NEW_VOICE_ID,
    OPEN_RECIPE_ID,
    SAVE_RECIPE_ID,
    SAVE_RECIPE_AS_ID,
    SETTINGS_ID,
    CHECK_COMPUTER_ID,
    VOICE_DESIGNER_ID,
    NARRATION_ID,
];

/// A menu item with a Ctrl (Cmd) shortcut. On Windows the web view takes the key presses before
/// the menu, so the page answers the shortcut and the menu only shows it.
fn shortcut_item(
    app: &AppHandle,
    id: &str,
    label: &str,
    key: &str,
) -> tauri::Result<MenuItem<Wry>> {
    if cfg!(target_os = "windows") {
        MenuItem::with_id(app, id, format!("{label}\tCtrl+{key}"), true, None::<&str>)
    } else {
        MenuItem::with_id(app, id, label, true, Some(format!("CmdOrCtrl+{key}")))
    }
}

fn item(app: &AppHandle, id: &str, label: &str) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, label, true, None::<&str>)
}

fn about(app: &AppHandle) -> tauri::Result<PredefinedMenuItem<Wry>> {
    let metadata = AboutMetadata {
        name: Some("voigic".to_string()),
        version: Some(app.package_info().version.to_string()),
        comments: Some("Design a voice once, then narrate with it on your own computer.".to_string()),
        copyright: Some("Copyright (c) 2026 verogic".to_string()),
        license: Some("MIT. espeak-ng, Kokoro and ONNX Runtime are separate downloads under their own licences.".to_string()),
        website: Some(SOURCE_URL.to_string()),
        website_label: Some(SOURCE.to_string()),
        ..AboutMetadata::default()
    };
    PredefinedMenuItem::about(app, Some(ABOUT), Some(metadata))
}

fn file_items(app: &AppHandle) -> tauri::Result<Vec<Box<dyn tauri::menu::IsMenuItem<Wry>>>> {
    Ok(vec![
        Box::new(shortcut_item(app, NEW_VOICE_ID, NEW_VOICE, "N")?),
        Box::new(shortcut_item(app, OPEN_RECIPE_ID, OPEN_RECIPE, "O")?),
        Box::new(shortcut_item(app, SAVE_RECIPE_ID, SAVE_RECIPE, "S")?),
        Box::new(shortcut_item(
            app,
            SAVE_RECIPE_AS_ID,
            SAVE_RECIPE_AS,
            "Shift+S",
        )?),
        Box::new(PredefinedMenuItem::separator(app)?),
        Box::new(shortcut_item(app, SETTINGS_ID, SETTINGS, ",")?),
        Box::new(item(app, CHECK_COMPUTER_ID, CHECK_COMPUTER)?),
    ])
}

fn edit_menu(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    Submenu::with_items(
        app,
        EDIT,
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )
}

fn view_menu(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    Submenu::with_items(
        app,
        VIEW,
        true,
        &[
            &shortcut_item(app, VOICE_DESIGNER_ID, VOICE_DESIGNER, "1")?,
            &shortcut_item(app, NARRATION_ID, NARRATION, "2")?,
        ],
    )
}

fn app_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let file_items = file_items(app)?;
    let mut file_refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> =
        file_items.iter().map(|item| item.as_ref()).collect();
    let licences = item(app, LICENCES_ID, LICENCES)?;
    let source = item(app, SOURCE_ID, SOURCE)?;
    if cfg!(target_os = "macos") {
        let voigic = Submenu::with_items(
            app,
            APP,
            true,
            &[
                &about(app)?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::hide(app, None)?,
                &PredefinedMenuItem::hide_others(app, None)?,
                &PredefinedMenuItem::show_all(app, None)?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::quit(app, None)?,
            ],
        )?;
        let file = Submenu::with_items(app, FILE, true, &file_refs)?;
        let help = Submenu::with_items(app, HELP, true, &[&licences, &source])?;
        return Menu::with_items(
            app,
            &[&voigic, &file, &edit_menu(app)?, &view_menu(app)?, &help],
        );
    }
    let separator = PredefinedMenuItem::separator(app)?;
    let close = PredefinedMenuItem::close_window(app, None)?;
    file_refs.push(&separator);
    file_refs.push(&close);
    let file = Submenu::with_items(app, FILE, true, &file_refs)?;
    let help_separator = PredefinedMenuItem::separator(app)?;
    let help = Submenu::with_items(
        app,
        HELP,
        true,
        &[&licences, &source, &help_separator, &about(app)?],
    )?;
    Menu::with_items(app, &[&file, &edit_menu(app)?, &view_menu(app)?, &help])
}

fn open_in_browser(app: &AppHandle, url: &str) {
    if let Err(why) = app.opener().open_url(url, None::<&str>) {
        eprintln!("voigic: {url} did not open: {why}");
    }
}

fn on_menu(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref();
    match id {
        LICENCES_ID => open_in_browser(app, LICENCES_URL),
        SOURCE_ID => open_in_browser(app, SOURCE_URL),
        _ if WINDOW_COMMANDS.contains(&id) => {
            if let Err(why) = app.emit(MENU_COMMAND, id) {
                eprintln!("voigic: the menu item {id} did not reach the window: {why}");
            }
        }
        _ => {}
    }
}

/// Sets the app menu and answers its items. The window answers the recipe and view items through
/// the `menu-command` event.
///
/// # Parameters
///
/// - `app`: the application.
///
/// # Errors
///
/// Returns Tauri's error when the menu cannot be made or set.
pub fn setup_app_menu(app: &AppHandle) -> tauri::Result<()> {
    app.set_menu(app_menu(app)?)?;
    app.on_menu_event(on_menu);
    Ok(())
}
