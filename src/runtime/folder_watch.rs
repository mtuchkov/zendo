//! The watch of the folders of the documents (WRITE-16): the notes folder and the folder of the
//! open document, so that a file that a rename replaced is seen too. An event wakes the look of
//! the disk source at once; the look keeps its interval, so a change that the watch does not see,
//! or a folder that cannot be watched, still comes (WRITE-25).
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use notify::{RecursiveMode, Watcher};

/// The time in which the events of one change come: they wake the look once.
const BURST: Duration = Duration::from_millis(30);

#[derive(Default)]
pub(super) struct FolderWatch {
    folders: Vec<PathBuf>,
    on: Option<(notify::RecommendedWatcher, Receiver<()>)>,
}

impl FolderWatch {
    /// Watch `folders` from now on; the same folders keep the watch that runs. A folder that
    /// cannot be watched is left to the interval of the look.
    pub fn follow(&mut self, folders: &[PathBuf]) {
        if self.folders == folders {
            return;
        }
        self.folders = folders.to_vec();
        self.on = None;
        let (tell, told) = channel();
        let Ok(mut watcher) = notify::recommended_watcher(move |event| {
            if changes(event) {
                let _ = tell.send(());
            }
        }) else { return };
        let watched = folders.iter().filter(|folder| watcher.watch(folder, RecursiveMode::NonRecursive).is_ok()).count();
        self.on = (watched > 0).then_some((watcher, told));
    }

    /// A folder is watched.
    #[cfg(test)]
    pub fn is_on(&self) -> bool {
        self.on.is_some()
    }

    /// Waits until a change of a watched folder, or `most`; true when a change came. The other
    /// events of the same change go with it.
    pub fn wait(&mut self, most: Duration) -> bool {
        let Some((_, told)) = &self.on else {
            std::thread::sleep(most);
            return false;
        };
        match told.recv_timeout(most) {
            Ok(()) => {
                std::thread::sleep(BURST);
                while told.try_recv().is_ok() {}
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => {
                self.on = None;
                false
            }
        }
    }
}

/// An event of the watcher is a change for the look: not a read; not only the backups of zendo
/// (WRITE-24) and hidden files, as the temporary file of a write. A watcher that lost events or
/// cannot say what changed counts as a change.
fn changes(event: notify::Result<notify::Event>) -> bool {
    let Ok(event) = event else { return true };
    let shown = |path: &PathBuf| !crate::atomic::is_backup(path) && !path.file_name().is_some_and(|name| name.to_string_lossy().starts_with('.'));
    !event.kind.is_access() && (event.need_rescan() || event.paths.is_empty() || event.paths.iter().any(shown))
}

/// The folders that the look of `notes` and the open document `open` watches.
pub(super) fn folders_of(notes: &Path, open: Option<&Path>) -> Vec<PathBuf> {
    let mut folders = vec![notes.to_path_buf()];
    let of_open = open.into_iter().flat_map(|open| [open.parent().map(Path::to_path_buf), std::fs::canonicalize(open).ok().and_then(|real| real.parent().map(Path::to_path_buf))]);
    for folder in of_open.flatten() {
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

#[cfg(test)]
#[path = "folder_watch_tests.rs"]
mod tests;
