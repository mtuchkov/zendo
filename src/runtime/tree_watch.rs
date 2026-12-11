//! The source of the tree (ADR 0036): it walks the folder of the view, watches each folder that the
//! walk found, without recursion, and walks again only a folder that changed (FILES-91 to
//! FILES-93). A full walk comes at a change of the scan, after a lost event or a change of a
//! `.gitignore`, and once a minute; without a watch, at each interval (FILES-94, FILES-99).
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use tokio::sync::mpsc::UnboundedSender;

use super::sources::{ToldTree, Watched, tell_found, watched};
use super::tree_watcher::{Backend, Heard, Refused, Started};
use crate::core::app::Msg;
use crate::docs::tree::walk::{Walk, Walked};
use crate::docs::tree::{Scan, Scanned, Want, answer_walked, named_of, notes_of};

/// A full walk comes at least this often while the watch works (FILES-93).
pub(super) const FULL: Duration = Duration::from_secs(60);
/// A change is walked when its folder is quiet this long...
const QUIET: Duration = Duration::from_millis(100);
/// ...but at most this long after the change (FILES-91).
const CAP: Duration = Duration::from_secs(1);

/// What the source knows of the folder of the view since its last full walk.
struct Known {
    scan: Scan,
    walk: Option<Walk>,
    walked: Walked,
    notes_files: Vec<PathBuf>,
    full: Instant,
}

/// The files of the open tree: a full walk, the watch of its folders, and a message when what it
/// finds is different from the last fact that went to the core (FILES-9, SUB-3).
pub(crate) fn watch_tree(every: Duration, wanted: Watched<Scan>, sink: UnboundedSender<Msg>, told: &ToldTree, backend: Backend) {
    let mut watching = Watching::new(backend);
    let mut known: Option<Known> = None;
    loop {
        let Some(scan) = watched(&wanted).filter(|_| !sink.is_closed()) else { return };
        let interval = if watching.on.is_some() { FULL } else { every };
        let now = match known.take() {
            Some(k) if k.scan == scan && k.full.elapsed() < interval => k,
            _ => full(told, &sink, scan),
        };
        if let Some(msg) = watching.follow(&now.folders()) {
            let _ = sink.send(msg);
        }
        let left = (if watching.on.is_some() { FULL } else { every }).saturating_sub(now.full.elapsed());
        let woke = watching.wait(left);
        // A change after the end of the subscription, or of another scan, tells nothing.
        let Some(still) = watched(&wanted).filter(|_| !sink.is_closed()) else { return };
        known = match woke {
            _ if still != now.scan => None,
            Woke::Quiet => Some(now),
            Woke::Lost => None,
            Woke::Paths(paths) => now.change(told, &sink, &paths),
        };
    }
}

/// A full walk of the folder of the view, under the lock of the facts of the tree.
fn full(told: &ToldTree, sink: &UnboundedSender<Msg>, scan: Scan) -> Known {
    let (walk, walked, notes_files) = tell_found(told, sink, false, || {
        let (found, walked) = answer_walked(scan.clone());
        let notes = found.notes_files.clone();
        let (walk, walked) = walked.map_or((None, Walked::default()), |(walk, walked)| (Some(walk), walked));
        (found, (walk, walked, notes))
    });
    Known { scan, walk, walked, notes_files, full: Instant::now() }
}

impl Known {
    /// The folders to watch: the folders of the walk and the notes folder, from the root.
    fn folders(&self) -> BTreeSet<PathBuf> {
        let notes = self.scan.notes.iter().cloned();
        self.walked.folders.iter().map(|f| self.scan.root.join(f)).chain(notes).collect()
    }

    /// The changes of `paths`: their folders walked again; none when only a full walk knows what
    /// changed: a `.gitignore` changed, or the changed view asks git again.
    fn change(mut self, told: &ToldTree, sink: &UnboundedSender<Msg>, paths: &BTreeSet<PathBuf>) -> Option<Known> {
        let rules = paths.iter().any(|p| p.file_name().is_some_and(|n| n == ".gitignore"));
        if rules || matches!(self.scan.want, Want::Changes { .. }) {
            return None;
        }
        let notes = self.scan.notes.as_ref().is_some_and(|dir| paths.iter().any(|p| p.starts_with(dir)));
        tell_found(told, sink, false, || {
            if notes {
                self.notes_files = notes_of(&self.scan);
            }
            let folders = paths.iter().filter_map(|p| p.parent()?.strip_prefix(&self.scan.root).ok().map(Path::to_path_buf));
            for folder in folders.collect::<BTreeSet<_>>() {
                let known: BTreeSet<PathBuf> = self.walked.folders.iter().cloned().collect();
                if let (Some(walk), true) = (&self.walk, known.contains(&folder)) {
                    self.walked.patch(walk.folder(&folder, &known));
                }
            }
            (self.found(), ())
        });
        Some(self)
    }

    fn found(&self) -> Scanned {
        let dirs = self.walk.as_ref().map(|w| w.dirs(&self.walked)).unwrap_or_default();
        let named_files = named_of(&self.scan);
        Scanned { scan: self.scan.clone(), files: self.walked.files.clone(), dirs, notes_files: self.notes_files.clone(), named_files, changes: None, made: Default::default() }
    }
}

/// What a wait of the watch heard.
enum Woke {
    /// Nothing in the time.
    Quiet,
    /// Events were lost, or the watcher ended: only a full walk knows what changed.
    Lost,
    Paths(BTreeSet<PathBuf>),
}

/// The watches of the folders of the tree.
struct Watching {
    backend: Backend,
    on: Option<Started>,
    watched: BTreeSet<PathBuf>,
    /// The limit stopped the watch: the limit then, and the number of folders (FILES-94).
    limited: Option<(Option<u64>, usize)>,
    /// A failure other than the limit was told (FAIL-1).
    told: bool,
}

impl Watching {
    fn new(backend: Backend) -> Self {
        Self { backend, on: None, watched: BTreeSet::new(), limited: None, told: false }
    }

    /// Watch `folders` from now on; the fact for the core when the watch stops. After the limit,
    /// the watch starts again only when the limit grew to the folders or above (FILES-99).
    fn follow(&mut self, folders: &BTreeSet<PathBuf>) -> Option<Msg> {
        if let Some((was, _)) = self.limited {
            let now = (self.backend.limit)();
            let grew = now > was && now.is_some_and(|limit| limit >= folders.len() as u64);
            if !grew {
                return None;
            }
            self.limited = None;
        }
        if self.on.is_none() {
            match (self.backend.start)() {
                Ok(on) => (self.on, self.watched) = (Some(on), BTreeSet::new()),
                Err(why) => return self.fail(why),
            }
        }
        let (watcher, _) = self.on.as_mut()?;
        self.watched.difference(folders).for_each(|gone| watcher.unwatch(gone));
        self.watched.retain(|f| folders.contains(f));
        let new: Vec<PathBuf> = folders.difference(&self.watched).cloned().collect();
        let mut failure = None;
        for folder in new {
            match watcher.watch(&folder) {
                Ok(()) => _ = self.watched.insert(folder),
                Err(Refused::Limit) => return self.stop(folders.len()),
                Err(Refused::Other(why)) => failure = failure.or(Some(format!("{} ({why})", folder.display()))),
            }
        }
        failure.and_then(|why| self.fail(why))
    }

    /// The limit stopped the watch: no watch until the limit grows; the walk goes on.
    fn stop(&mut self, folders: usize) -> Option<Msg> {
        (self.on, self.watched) = (None, BTreeSet::new());
        let limit = (self.backend.limit)();
        self.limited = Some((limit, folders));
        Some(Msg::TreeWatchLimit { folders, limit })
    }

    fn fail(&mut self, why: String) -> Option<Msg> {
        (!std::mem::replace(&mut self.told, true)).then_some(Msg::TreeWatchFailed(why))
    }

    /// Waits until a change, at most `most`; the changes of a burst come as one.
    fn wait(&mut self, most: Duration) -> Woke {
        let Some((_, heard)) = self.on.as_ref() else {
            std::thread::sleep(most);
            return Woke::Quiet;
        };
        let first = match heard.recv_timeout(most) {
            Ok(first) => first,
            Err(RecvTimeoutError::Timeout) => return Woke::Quiet,
            Err(RecvTimeoutError::Disconnected) => {
                (self.on, self.watched) = (None, BTreeSet::new());
                return Woke::Lost;
            }
        };
        let end = Instant::now() + CAP;
        let mut all = vec![first];
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            let Ok(more) = heard.recv_timeout(QUIET.min(left)) else { break };
            all.push(more);
        }
        let mut paths = BTreeSet::new();
        for heard in all {
            match heard {
                Heard::Lost => return Woke::Lost,
                Heard::Paths(more) => paths.extend(more),
            }
        }
        Woke::Paths(paths)
    }
}

#[cfg(test)]
#[path = "tree_watch_tests.rs"]
mod tests;
