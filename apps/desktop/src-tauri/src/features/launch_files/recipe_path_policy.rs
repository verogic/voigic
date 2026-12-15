use std::path::Path;

/// The extensions of voice recipe files: `voigic`, and `json` for the recipes saved before voigic
/// had its own extension.
pub const RECIPE_EXTENSIONS: [&str; 2] = ["voigic", "json"];

/// Keeps the arguments that name a voice recipe file.
///
/// # Parameters
///
/// - `arguments`: the program's arguments, or the paths the system asks voigic to open.
///
/// # Returns
///
/// The recipe paths, in their order.
pub fn recipe_paths(arguments: impl IntoIterator<Item = String>) -> Vec<String> {
    arguments
        .into_iter()
        .filter(|argument| {
            Path::new(argument)
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    RECIPE_EXTENSIONS
                        .iter()
                        .any(|known| known.eq_ignore_ascii_case(extension))
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_recipe_files_are_kept() {
        let arguments = [
            r"C:\Program Files\voigic\voigic.exe",
            "--flag",
            r"C:\voices\narrator.voigic",
            "/home/me/old.JSON",
            "/home/me/script.txt",
            "voigic",
        ]
        .map(String::from);
        assert_eq!(
            recipe_paths(arguments),
            [r"C:\voices\narrator.voigic", "/home/me/old.JSON"]
        );
    }
}
