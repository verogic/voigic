use std::sync::Mutex;

/// The recipe files that wait for the window to open them. The window takes them when it is
/// ready, so a file that arrives before the page loads is not lost.
#[derive(Default)]
pub struct LaunchFiles(Mutex<Vec<String>>);

impl LaunchFiles {
    /// Adds files to open.
    ///
    /// # Parameters
    ///
    /// - `paths`: the recipe paths.
    pub fn add(&self, paths: Vec<String>) {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .extend(paths);
    }

    /// Takes the files that wait, and leaves none.
    ///
    /// # Returns
    ///
    /// The paths, oldest first.
    pub fn take(&self) -> Vec<String> {
        std::mem::take(
            &mut *self
                .0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_taken_once_in_their_order() {
        let files = LaunchFiles::default();
        files.add(vec!["a.voigic".into()]);
        files.add(vec!["b.voigic".into()]);
        assert_eq!(files.take(), ["a.voigic", "b.voigic"]);
        assert!(files.take().is_empty());
    }
}
