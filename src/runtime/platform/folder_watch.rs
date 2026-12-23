//! The watch of the folders of the documents (WRITE-16): the notes folder and the folder of the
//! open document, so that a file that a rename replaced is seen too. An event wakes the look of
//! the disk source at once; the look keeps its interval, so a change that the watch does not see,
//! or a folder that cannot be watched, still comes (WRITE-25).
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use super::given_paths::Given;
use crate::atomic;
use notify::event::ModifyKind;
use notify::{RecursiveMode, Watcher};
#[cfg(test)]
use std::sync::Mutex;
use std::{fs, mem, thread};

/// A change wakes the look when its folder is quiet this long (S75-1, S75-5)...
const QUIET: Duration = Duration::from_millis(100);
/// ...but at most this long after the change, in a folder that changes all the time.
const CAP: Duration = Duration::from_secs(1);
/// Two wakes are at least this far apart: a writer that pauses longer than `QUIET` wakes the look
/// about once a second, and so the loads that follow it (S75-11).
const GAP: Duration = Duration::from_secs(1);

/// What the watcher tells.
enum Told {
    Change {
        /// The paths that the event names: a test tells a change that it made from one that it
        /// did not make.
        #[cfg(test)]
        paths: Vec<PathBuf>,
    },
    /// A watched folder itself went, or was renamed away: its watch ended or follows the moved
    /// folder (S75-2, S75-8).
    Gone,
}

#[derive(Default)]
pub(in crate::runtime) struct FolderWatch {
    folders: Vec<PathBuf>,
    /// The folders that have a watch now.
    watched: Vec<PathBuf>,
    on: Option<(notify::RecommendedWatcher, Receiver<Told>)>,
    /// Why a watch did not start, until the source tells it (S75-7).
    failure: Option<String>,
    /// The real paths of the folders that a link leads to (#214).
    given: Given,
    told: bool,
    /// The last wake of the look.
    woke: Option<Instant>,
    /// The times of the changes that the quiet time of the last wake heard: a test tells a quiet
    /// that the look waited for from a quiet that a loaded machine made (S75-1).
    #[cfg(test)]
    heard: Vec<Instant>,
    /// The paths of the changes of the last wake.
    #[cfg(test)]
    heard_paths: Vec<PathBuf>,
}

impl FolderWatch {
    /// Watch `folders` from now on. A folder that has no watch yet is tried again at each call:
    /// one that was not there, or that went and came again (S75-2). A folder that cannot be
    /// watched is left to the interval of the look (WRITE-25).
    pub fn follow(&mut self, folders: &[PathBuf]) {
        if self.folders != folders {
            (self.folders, self.watched, self.on) = (folders.to_vec(), Vec::new(), None);
            self.given.clear();
        }
        if self.on.is_none() {
            self.watched.clear();
            self.given.clear();
            self.on = self
                .start()
                .map_err(|why| self.fail(format!("the folders of the documents ({why})")))
                .ok();
        }
        let Some((watcher, _)) = &mut self.on else {
            return;
        };
        let new: Vec<(usize, PathBuf)> = self
            .folders
            .iter()
            .cloned()
            .enumerate()
            .filter(|(_, f)| !self.watched.contains(f) && f.is_dir())
            .collect();
        for (at, folder) in new {
            match refused(&folder)
                .map_or_else(|| watcher.watch(&folder, RecursiveMode::NonRecursive), Err)
            {
                Ok(()) => {
                    self.given.note(&folder);
                    self.watched.push(folder);
                }
                Err(why) => {
                    // The notes folder is the first one (`folders_of`).
                    let what = if at == 0 {
                        "the notes folder"
                    } else {
                        "the folder of the open document"
                    };
                    self.failure = self.failure.take().or(Some(format!(
                        "{what} {} ({})",
                        folder.display(),
                        reason(&why)
                    )));
                }
            }
        }
    }

    fn start(&self) -> Result<(notify::RecommendedWatcher, Receiver<Told>), String> {
        let (tell, told) = channel();
        let folders = self.folders.clone();
        let given = self.given.clone();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            told_of(event, &folders, &given)
                .into_iter()
                .for_each(|told| drop(tell.send(told)));
        });
        Ok((watcher.map_err(|why| why.to_string())?, told))
    }

    fn fail(&mut self, why: String) {
        self.failure = self.failure.take().or(Some(why));
    }

    /// Why a folder that is there could not be watched, once in the run (FAIL-1, S75-7).
    pub fn failure(&mut self) -> Option<String> {
        let why = self.failure.take()?;
        (!mem::replace(&mut self.told, true)).then_some(why)
    }

    /// A folder is watched.
    #[cfg(test)]
    pub fn is_on(&self) -> bool {
        self.on.is_some() && !self.watched.is_empty()
    }

    /// Waits until a change of a watched folder, or `most`; true when a change came. The look
    /// waits until the folder is quiet, at most `CAP` (S75-1), and at least `GAP` after the last
    /// wake (S75-11). A watched folder that went ends the watcher: the next `follow` watches the
    /// folders at their paths again (S75-8).
    pub fn wait(&mut self, most: Duration) -> bool {
        let Some((_, told)) = self.on.as_ref().filter(|_| !self.watched.is_empty()) else {
            thread::sleep(most);
            return false;
        };
        match wake(&mut &*told, most, self.woke) {
            Ok(Some(woke)) => {
                self.took(woke);
                true
            }
            Ok(None) => false,
            Err(Ended) => {
                self.on = None;
                false
            }
        }
    }

    /// The look wakes: a watcher that ended or a folder that went ends the watch (S75-8, S75-13).
    fn took(&mut self, woke: Wake) {
        self.woke = Some(woke.at);
        if woke.ended || woke.all.iter().any(|told| matches!(told, Told::Gone)) {
            self.on = None;
        }
        #[cfg(test)]
        {
            self.heard = woke.heard;
            self.heard_paths = woke
                .all
                .into_iter()
                .flat_map(|told| {
                    if let Told::Change { paths } = told {
                        paths
                    } else {
                        Vec::new()
                    }
                })
                .collect();
        }
    }
}

/// What an event of the watcher tells the look, with its paths in the form the user gave (#214): a
/// folder that the user reached through a link is told by its real path on macOS.
fn told_of(
    event: notify::Result<notify::Event>,
    folders: &[PathBuf],
    given: &Given,
) -> Option<Told> {
    let event = event.map(|mut e| {
        e.paths = given.all(mem::take(&mut e.paths));
        e
    });
    let went = |e: &&notify::Event| {
        e.kind.is_remove() || matches!(e.kind, notify::EventKind::Modify(ModifyKind::Name(_)))
    };
    let gone = event
        .as_ref()
        .ok()
        .filter(went)
        .is_some_and(|e| e.paths.iter().any(|p| folders.contains(p)));
    #[cfg(test)]
    let paths = event.as_ref().map(|e| e.paths.clone()).unwrap_or_default();
    if gone {
        Some(Told::Gone)
    } else {
        changes(event).then_some(Told::Change {
            #[cfg(test)]
            paths,
        })
    }
}

/// The watcher ended: it has nothing more to tell.
#[derive(Debug)]
struct Ended;

/// What a wait of the look hears, and its clock: the channel of the watcher and the clock of the
/// machine, or the script of a test.
trait Heard {
    fn now(&self) -> Instant;
    /// The next event of the watcher before `until`; none at `until`.
    fn next(&mut self, until: Instant) -> Result<Option<Told>, Ended>;
}

impl Heard for &Receiver<Told> {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn next(&mut self, until: Instant) -> Result<Option<Told>, Ended> {
        match self.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(told) => Ok(Some(told)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(Ended),
        }
    }
}

/// A wake of the look: what it heard, whether the watcher ended in the gap, and its time.
struct Wake {
    all: Vec<Told>,
    ended: bool,
    at: Instant,
    /// The times of the changes that the quiet time heard.
    #[cfg(test)]
    heard: Vec<Instant>,
}

/// Waits until a change, or `most`; none when no change came. The look waits until the folder is
/// quiet, at most `CAP` after the first change (S75-1), and at least `GAP` after the last wake
/// `woke` (S75-11).
fn wake(
    heard: &mut impl Heard,
    most: Duration,
    woke: Option<Instant>,
) -> Result<Option<Wake>, Ended> {
    let Some(first) = heard.next(heard.now() + most)? else {
        return Ok(None);
    };
    let start = heard.now();
    let mut wake = Wake {
        all: vec![first],
        ended: false,
        at: start,
        #[cfg(test)]
        heard: vec![start],
    };
    let end = start + CAP;
    while heard.now() < end {
        let Ok(Some(more)) = heard.next((heard.now() + QUIET).min(end)) else {
            break;
        };
        #[cfg(test)]
        wake.heard.push(heard.now());
        wake.all.push(more);
    }
    // The gap to the last wake; a watcher whose thread ended has nothing more to tell (S75-13).
    let earliest = woke.map(|woke| woke + GAP);
    while let Some(at) = earliest.filter(|at| heard.now() < *at) {
        match heard.next(at) {
            Ok(more) => wake.all.extend(more),
            Err(Ended) => {
                wake.ended = true;
                break;
            }
        }
    }
    wake.at = heard.now();
    Ok(Some(wake))
}

/// The folders whose watch the system refuses in a test (`refuse`): the FSEvents of macOS refuse
/// no folder that is there, so a test of a refused watch says which one.
#[cfg(test)]
static REFUSED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// The system refuses the watch of `folder` from now on, in this test process.
#[cfg(test)]
pub(in crate::runtime) fn refuse(folder: &Path) {
    REFUSED.lock().unwrap().push(folder.to_path_buf());
}

/// The refusal of the watch of `folder` that a test asked for.
#[cfg(test)]
fn refused(folder: &Path) -> Option<notify::Error> {
    let refused = REFUSED.lock().unwrap().iter().any(|f| f == folder);
    refused.then(|| notify::Error::generic("the test refuses the watch"))
}

/// No refusal but the ones of the system.
#[cfg(not(test))]
fn refused(_: &Path) -> Option<notify::Error> {
    None
}

/// Why a folder could not be watched, with no path: the message names the folder (S75-7).
fn reason(why: &notify::Error) -> String {
    match &why.kind {
        notify::ErrorKind::Io(error) => error.to_string(),
        notify::ErrorKind::Generic(text) => text.clone(),
        notify::ErrorKind::MaxFilesWatch => {
            "the system watches as many folders as it can".to_string()
        }
        other => format!("{other:?}"),
    }
}

/// An event of the watcher is a change for the look: not a read, but the end of a write (S75-5);
/// not only the backups of zendo (WRITE-24) and the temporary file of a write of zendo (S75-3). A
/// watcher that lost events or cannot say what changed counts as a change.
fn changes(event: notify::Result<notify::Event>) -> bool {
    use notify::event::{AccessKind, AccessMode, EventKind};
    let Ok(event) = event else { return true };
    let temporary =
        |name: &str| name.starts_with('.') && name.ends_with(".tmp") && name.contains(".zendo-");
    let shown = |path: &PathBuf| {
        !atomic::is_backup(path)
            && !path
                .file_name()
                .is_some_and(|name| temporary(&name.to_string_lossy()))
    };
    let counts = !event.kind.is_access()
        || event.kind == EventKind::Access(AccessKind::Close(AccessMode::Write));
    counts && (event.need_rescan() || event.paths.is_empty() || event.paths.iter().any(shown))
}

/// The folders that the look of `notes` and the open document `open` watches.
pub(in crate::runtime) fn folders_of(notes: &Path, open: Option<&Path>) -> Vec<PathBuf> {
    let mut folders = vec![notes.to_path_buf()];
    let of_open = open.into_iter().flat_map(|open| {
        [
            open.parent().map(Path::to_path_buf),
            fs::canonicalize(open)
                .ok()
                .and_then(|real| real.parent().map(Path::to_path_buf)),
        ]
    });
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
