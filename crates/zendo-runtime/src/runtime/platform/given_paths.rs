//! The paths of the events of a watch, in the form the user gave (#214). A watched folder that the
//! user reached through a link has two paths: the one the user gave and the real one. The inotify
//! of Linux tells the first, the FSEvents of macOS the second, so an event path would match no
//! folder that the source holds. The source maps each event path back to the given form, as
//! the message of a left backup does (FAIL-6), and compares only paths of that form (FILES-101,
//! WRITE-16).
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

/// A watched root: the path that was given, and its real path.
struct Root {
    given: PathBuf,
    real: PathBuf,
}

/// The watched roots, for the folders that a link may lead to. A root is a folder that a watch
/// is made for: the folders of the documents, or the stream of a walk on macOS, not each folder
/// under it. The cost of an event is a lock and one prefix test for each root: none with no root.
#[derive(Clone, Default)]
pub(in crate::runtime) struct Given(Arc<Mutex<Vec<Root>>>);

impl Given {
    /// The roots under the lock. A poisoned lock means that a thread panicked, which ends zendo
    /// (ADR 0044): no code goes on with what it left.
    fn roots(&self) -> MutexGuard<'_, Vec<Root>> {
        self.0
            .lock()
            .expect("a thread panicked under the lock of the watched roots")
    }

    /// A root is watched at the path `given`. Its real path is read now: at the time of an event
    /// the folder may be gone. A root noted before at the same path is replaced.
    pub fn note(&self, given: &Path) {
        let Ok(real) = given.canonicalize() else {
            return;
        };
        let mut roots = self.roots();
        roots.retain(|root| root.given != given);
        roots.push(Root {
            given: given.to_path_buf(),
            real,
        });
    }

    /// The root at the path `given` is not watched any more.
    #[cfg(any(test, target_os = "macos"))]
    pub fn forget(&self, given: &Path) {
        self.roots().retain(|root| root.given != given);
    }

    /// No root is watched.
    pub fn clear(&self) {
        self.roots().clear();
    }

    /// `path` in the form of the given root that holds it. A path that a watched root holds in its
    /// own form stays as it is, as does a path of no linked root; of several linked roots the
    /// longest real path wins, and the first noted of two with one real path.
    fn map(roots: &[Root], path: &mut PathBuf) {
        // A path with `..` is no path of an event, and a prefix of it says nothing of its place.
        let dotted = path.components().any(|c| c == Component::ParentDir);
        if dotted || roots.iter().any(|root| path.starts_with(&root.given)) {
            return;
        }
        let held = roots
            .iter()
            .filter(|root| root.real != root.given && path.starts_with(&root.real));
        let best = held.fold(None::<&Root>, |best, root| {
            best.filter(|b| b.real.components().count() >= root.real.components().count())
                .or(Some(root))
        });
        if let Some(root) =
            best.and_then(|root| Some(root.given.join(path.strip_prefix(&root.real).ok()?)))
        {
            *path = root;
        }
    }

    /// `path` in the form of the given root that holds it.
    #[cfg(test)]
    pub fn of(&self, path: &Path) -> PathBuf {
        let mut path = path.to_path_buf();
        Self::map(&self.roots(), &mut path);
        path
    }

    /// The paths of an event in the form that the user gave; with no root, as they are.
    pub fn all(&self, mut paths: Vec<PathBuf>) -> Vec<PathBuf> {
        let roots = self.roots();
        if !roots.is_empty() {
            paths.iter_mut().for_each(|path| Self::map(&roots, path));
        }
        paths
    }
}

#[cfg(test)]
#[path = "given_paths_tests.rs"]
mod tests;
