//! Keeps the web view on the app's own pages. A link to the web opens in the system browser, and
//! any other address does not open at all.

mod navigation_guard_handler;
mod navigation_guard_policy;

pub use navigation_guard_handler::navigation_guard;
