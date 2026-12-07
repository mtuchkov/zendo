//! The watch of the folders of the documents (WRITE-16): the notes folder and the folder of the
//! open document, so that a file that a rename replaced is seen too. An event wakes the look of
//! the disk source at once; the look keeps its interval, so a change that the watch does not see,
//! or a folder that cannot be watched, still comes (WRITE-25).
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};

/// A change wakes the look when its folder is quiet this long (S75-1, S75-5)...
const QUIET: Duration = Duration::from_millis(100);
/// ...but at most this long after the change, in a folder that changes all the time.
const CAP: Duration = Duration::from_secs(1);

/// What the watcher tells.
enum Told {
    Change,
    /// A watched folder itself went: its watch ended (S75-2).
    Gone(PathBuf),
}

#[derive(Default)]
pub(super) struct FolderWatch {
    folders: Vec<PathBuf>,
    /// The folders that have a watch now.
    watched: Vec<PathBuf>,
    on: Option<(notify::RecommendedWatcher, Receiver<Told>)>,
    /// Why a watch did not start, until the source tells it (S75-7).
    failure: Option<String>,
    told: bool,
}

impl FolderWatch {
    /// Watch `folders` from now on. A folder that has no watch yet is tried again at each call:
    /// one that was not there, or that went and came again (S75-2). A folder that cannot be
    /// watched is left to the interval of the look (WRITE-25).
    pub fn follow(&mut self, folders: &[PathBuf]) {
        if self.folders != folders {
            (self.folders, self.watched, self.on) = (folders.to_vec(), Vec::new(), None);
        }
        if self.on.is_none() {
            self.watched.clear();
            self.on = self.start().map_err(|why| self.fail(why)).ok();
        }
        let Some((watcher, _)) = &mut self.on else { return };
        let new: Vec<PathBuf> = self.folders.iter().filter(|f| !self.watched.contains(f) && f.is_dir()).cloned().collect();
        for folder in new {
            match watcher.watch(&folder, RecursiveMode::NonRecursive) {
                Ok(()) => self.watched.push(folder),
                Err(why) => self.failure = self.failure.take().or(Some(format!("{}: {why}", folder.display()))),
            }
        }
    }

    fn start(&self) -> Result<(notify::RecommendedWatcher, Receiver<Told>), String> {
        let (tell, told) = channel();
        let folders = self.folders.clone();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            let gone = event.as_ref().ok().filter(|e| e.kind.is_remove()).and_then(|e| e.paths.iter().find(|p| folders.contains(p)).cloned());
            let told = match gone {
                Some(folder) => Some(Told::Gone(folder)),
                None => changes(event).then_some(Told::Change),
            };
            told.into_iter().for_each(|told| drop(tell.send(told)));
        });
        Ok((watcher.map_err(|why| why.to_string())?, told))
    }

    fn fail(&mut self, why: String) {
        self.failure = self.failure.take().or(Some(why));
    }

    /// Why a folder that is there could not be watched, once in the run (FAIL-1, S75-7).
    pub fn failure(&mut self) -> Option<String> {
        let why = self.failure.take()?;
        (!std::mem::replace(&mut self.told, true)).then_some(why)
    }

    /// A folder is watched.
    #[cfg(test)]
    pub fn is_on(&self) -> bool {
        self.on.is_some() && !self.watched.is_empty()
    }

    /// Waits until a change of a watched folder, or `most`; true when a change came. The look
    /// waits until the folder is quiet, at most `CAP` (S75-1).
    pub fn wait(&mut self, most: Duration) -> bool {
        let Some((_, told)) = self.on.as_ref().filter(|_| !self.watched.is_empty()) else {
            std::thread::sleep(most);
            return false;
        };
        let first = match told.recv_timeout(most) {
            Ok(first) => first,
            Err(RecvTimeoutError::Timeout) => return false,
            Err(RecvTimeoutError::Disconnected) => {
                self.on = None;
                return false;
            }
        };
        let (end, mut gone) = (Instant::now() + CAP, vec![first]);
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            match told.recv_timeout(QUIET.min(left)) {
                Ok(more) => gone.push(more),
                Err(_) => break,
            }
        }
        let gone: Vec<PathBuf> = gone.into_iter().filter_map(|t| if let Told::Gone(folder) = t { Some(folder) } else { None }).collect();
        self.watched.retain(|folder| !gone.contains(folder));
        true
    }
}

/// An event of the watcher is a change for the look: not a read, but the end of a write (S75-5);
/// not only the backups of zendo (WRITE-24) and the temporary file of a write of zendo (S75-3). A
/// watcher that lost events or cannot say what changed counts as a change.
fn changes(event: notify::Result<notify::Event>) -> bool {
    use notify::event::{AccessKind, AccessMode, EventKind};
    let Ok(event) = event else { return true };
    let temporary = |name: &str| name.starts_with('.') && name.ends_with(".tmp") && name.contains(".zendo-");
    let shown = |path: &PathBuf| !crate::atomic::is_backup(path) && !path.file_name().is_some_and(|name| temporary(&name.to_string_lossy()));
    let counts = !event.kind.is_access() || event.kind == EventKind::Access(AccessKind::Close(AccessMode::Write));
    counts && (event.need_rescan() || event.paths.is_empty() || event.paths.iter().any(shown))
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
