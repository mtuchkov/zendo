//! The paths of the events of a watch, in the form the user gave (#214). A watched folder that the
//! user reached through a link has two paths: the one the user gave and the real one. The inotify
//! of Linux tells the first, the FSEvents of macOS the second, so an event path would match no
//! folder that the source holds. The source maps each event path back to the given form, as
//! the message of a left backup does (FAIL-6), and compares only paths of that form (FILES-101,
//! WRITE-16).
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

/// The watched folders that a link leads to: the real path of each, and the path that was given.
#[derive(Clone, Default)]
pub(super) struct Given(Arc<Mutex<Vec<(PathBuf, PathBuf)>>>);

impl Given {
    /// A folder is watched at the path `given`. Its real path is read now: at the time of an
    /// event the folder may be gone. A folder with no link has nothing to map.
    pub fn note(&self, given: &Path) {
        let Ok(real) = given.canonicalize() else { return };
        let mut known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if real != given && !known.iter().any(|(r, g)| *r == real && g == given) {
            known.push((real, given.to_path_buf()));
        }
    }

    /// `path` in the form of the given folder that holds it; the longest real folder wins. A path
    /// of no linked folder stays as it is.
    pub fn of(&self, path: &Path) -> PathBuf {
        let known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let held = known.iter().filter(|(real, _)| path.starts_with(real)).max_by_key(|(real, _)| real.components().count());
        held.and_then(|(real, given)| Some(given.join(path.strip_prefix(real).ok()?))).unwrap_or_else(|| path.to_path_buf())
    }

    /// The paths of an event in the form that the user gave.
    pub fn all(&self, paths: Vec<PathBuf>) -> Vec<PathBuf> {
        paths.into_iter().map(|path| self.of(&path)).collect()
    }
}

#[cfg(test)]
#[path = "given_paths_tests.rs"]
mod tests;
