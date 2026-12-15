use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime};
use tauri_plugin_opener::OpenerExt;

use super::navigation_guard_policy::{decide_navigation, Navigation};

/// The plugin that checks every address before the web view opens it.
///
/// # Returns
///
/// The plugin, for `tauri::Builder::plugin`.
pub fn navigation_guard<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("navigation-guard")
        .on_navigation(
            |webview, url| match decide_navigation(url, cfg!(debug_assertions)) {
                Navigation::Allow => true,
                Navigation::OpenInBrowser => {
                    if let Err(why) = webview
                        .app_handle()
                        .opener()
                        .open_url(url.as_str(), None::<&str>)
                    {
                        eprintln!("voigic: {url} did not open in the browser: {why}");
                    }
                    false
                }
                Navigation::Block => false,
            },
        )
        .build()
}
