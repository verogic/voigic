use tauri::Url;

/// What to do with an address that the web view is about to open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Navigation {
    /// One of the app's own pages: open it in the window.
    Allow,
    /// A web page: open it in the system browser, not in the window.
    OpenInBrowser,
    /// Anything else, such as a dropped file: do not open it.
    Block,
}

/// Decides what to do with an address. The app's pages are `tauri://localhost` (macOS, Linux),
/// `http(s)://tauri.localhost` (Windows) and, in a development build, the Vite server.
///
/// # Parameters
///
/// - `url`: the address.
/// - `development`: whether this is a development build.
///
/// # Returns
///
/// The decision.
pub fn decide_navigation(url: &Url, development: bool) -> Navigation {
    let host = url.host_str().unwrap_or_default();
    match url.scheme() {
        "tauri" if host == "localhost" => Navigation::Allow,
        "http" | "https" if host == "tauri.localhost" => Navigation::Allow,
        "http" if development && host == "localhost" && url.port() == Some(5173) => {
            Navigation::Allow
        }
        "about" if url.as_str() == "about:blank" => Navigation::Allow,
        "http" | "https" => Navigation::OpenInBrowser,
        _ => Navigation::Block,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decide(url: &str, development: bool) -> Navigation {
        decide_navigation(&Url::parse(url).unwrap(), development)
    }

    #[test]
    fn the_app_pages_open_in_the_window() {
        assert_eq!(
            decide("tauri://localhost/index.html", false),
            Navigation::Allow
        );
        assert_eq!(decide("http://tauri.localhost/", false), Navigation::Allow);
        assert_eq!(decide("http://localhost:5173/", true), Navigation::Allow);
    }

    #[test]
    fn web_pages_open_in_the_browser_and_files_nowhere() {
        assert_eq!(
            decide("http://localhost:5173/", false),
            Navigation::OpenInBrowser
        );
        assert_eq!(
            decide("https://github.com/verogic/voigic", false),
            Navigation::OpenInBrowser
        );
        assert_eq!(
            decide("file:///C:/Users/x/recipe.json", false),
            Navigation::Block
        );
        assert_eq!(decide("javascript:alert(1)", true), Navigation::Block);
    }
}
