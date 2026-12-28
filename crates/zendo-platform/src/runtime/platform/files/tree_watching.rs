//! The watches of the folders of the tree for its source (ADR 0036): which folders have a watch,
//! the stop at the limit of the watches and the start again when the limit grew (FILES-104,
//! FILES-109), the watches again after lost events (FILES-117), and the wait for a burst of changes
//! (FILES-101).
use std::collections::BTreeSet;
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use super::tree_watcher::{Backend, Heard, Refused, Started};
use crate::core::shared::watches::{WatchFailed, WatchStop};
use std::{mem, thread};

/// A change is walked when its folder is quiet this long...
const QUIET: Duration = Duration::from_millis(100);
/// ...but at most this long after the change (FILES-101).
const CAP: Duration = Duration::from_secs(1);

/// What the watch tells, as plain facts that the root gives to their owners (ADR 0043,
/// PILLAR-18): the stop at the limit of the watches (FILES-104), or a failure (FAIL-1).
#[derive(Debug)]
pub(in crate::runtime) enum Told {
    Limit(WatchStop),
    Failed(WatchFailed),
}

/// What a wait of the watch heard.
pub(in crate::runtime) enum Woke {
    /// Nothing in the time.
    Quiet,
    /// Events were lost, or the watcher ended: only a full walk knows what changed.
    Lost,
    /// The changed paths, and the ones of them whose watches the watcher dropped.
    Paths {
        paths: BTreeSet<PathBuf>,
        dropped: BTreeSet<PathBuf>,
    },
}

/// The watches of the folders of the tree.
pub(in crate::runtime) struct Watching {
    backend: Backend,
    on: Option<Started>,
    watched: BTreeSet<PathBuf>,
    /// The number of the folders that the watches follow; none: follow them again.
    pub followed: Option<u64>,
    /// The limit stopped the watch: the limit then (FILES-104).
    limited: Option<Option<u64>>,
    /// A failure other than the limit was told (FAIL-1).
    told: bool,
    /// Events were lost since the last full walk: among them may be removals and moves away for
    /// which the watcher dropped watches that `watched` still lists (FILES-117).
    lost: bool,
}

impl Watching {
    pub fn new(backend: Backend) -> Self {
        Self {
            backend,
            on: None,
            watched: BTreeSet::new(),
            followed: None,
            limited: None,
            told: false,
            lost: false,
        }
    }

    /// The watch works.
    pub fn on(&self) -> bool {
        self.on.is_some()
    }

    /// The limit stopped the watch, and has grown to the number of folders that `folders` counts
    /// or above since (FILES-109); `folders` counts only while the limit holds.
    pub fn may_start_again(&self, folders: impl FnOnce() -> usize) -> bool {
        self.limited.is_some_and(|was| {
            let now = (self.backend.limit)();
            now > was && now.is_some_and(|limit| limit >= folders() as u64)
        })
    }

    /// Watch `folders` from now on: the fact for the core when the watch stops, and the folders
    /// that got a watch now. After the limit, the watch starts again only when the limit grew.
    /// When `whole`, `folders` come from a full walk: after lost events each of them gets its watch
    /// again (FILES-117), after the watches of the folders that went end, so that a watch that
    /// holds the inode of a folder moved to another path ends first. A folder that kept its watch
    /// keeps one watch: inotify adds the mask to the watch of the inode, which the limit counted.
    pub fn follow(
        &mut self,
        folders: &BTreeSet<PathBuf>,
        whole: bool,
    ) -> (Option<Told>, Vec<PathBuf>) {
        if self.limited.is_some() && !self.may_start_again(|| folders.len()) {
            return (None, Vec::new());
        }
        self.limited = None;
        if self.on.is_none() {
            match (self.backend.start)() {
                Ok(on) => (self.on, self.watched) = (Some(on), BTreeSet::new()),
                Err(why) => return (self.fail(why), Vec::new()),
            }
        }
        let Some((watcher, _)) = self.on.as_mut() else {
            return (None, Vec::new());
        };
        self.watched
            .difference(folders)
            .for_each(|gone| watcher.unwatch(gone));
        self.watched.retain(|f| folders.contains(f));
        let renew = whole && mem::take(&mut self.lost);
        let todo: Vec<PathBuf> = if renew {
            folders.iter().cloned().collect()
        } else {
            folders.difference(&self.watched).cloned().collect()
        };
        let (mut added, mut failure) = (Vec::new(), None);
        for folder in todo {
            match watcher.watch(&folder) {
                Ok(()) => added.push(folder),
                Err(Refused::Limit) => return (self.stop(folders.len()), Vec::new()),
                // A folder that went since the walk: the next walk knows it.
                Err(Refused::Gone) => {}
                Err(Refused::Other(why)) => {
                    failure = failure.or(Some(format!("{} ({why})", folder.display())))
                }
            }
        }
        self.watched.extend(added.iter().cloned());
        (failure.and_then(|why| self.fail(why)), added)
    }

    /// The folders `folders` and the folders under them lose their watch: a folder that came in
    /// the place of another one, or whose watch the watcher dropped, gets a new watch at the next
    /// `follow`, and so does each folder in it.
    pub fn forget<'a>(&mut self, folders: impl IntoIterator<Item = &'a PathBuf>) {
        // The folders under a folder come right after it in path order.
        let gone: Vec<PathBuf> = folders
            .into_iter()
            .flat_map(|p| {
                self.watched
                    .range::<Path, _>((Bound::Included(p.as_path()), Bound::Unbounded))
                    .take_while(move |f| f.starts_with(p))
            })
            .cloned()
            .collect();
        for folder in &gone {
            self.watched.remove(folder);
            self.followed = None;
        }
    }

    /// The folders `folders` came in the place of others: they and the folders under them get a
    /// watch at the next `follow`, also a folder that has no watch now, as after a watch that
    /// failed because the folder went before the new one came (FILES-101).
    pub fn renew(&mut self, folders: Vec<PathBuf>) {
        if !folders.is_empty() {
            self.followed = None;
        }
        self.forget(&folders);
    }

    /// The limit stopped the watch: no watch until the limit grows; the walk goes on.
    fn stop(&mut self, folders: usize) -> Option<Told> {
        (self.on, self.watched) = (None, BTreeSet::new());
        let limit = (self.backend.limit)();
        self.limited = Some(limit);
        Some(Told::Limit(WatchStop { folders, limit }))
    }

    fn fail(&mut self, why: String) -> Option<Told> {
        (!mem::replace(&mut self.told, true)).then_some(Told::Failed(WatchFailed::Tree(why)))
    }

    /// Waits until a change, at most `most`; the changes of a burst come as one.
    pub fn wait(&mut self, most: Duration) -> Woke {
        let Some((_, heard)) = self.on.as_ref() else {
            thread::sleep(most);
            return Woke::Quiet;
        };
        let first = match heard.recv_timeout(most) {
            Ok(first) => first,
            Err(RecvTimeoutError::Timeout) => return Woke::Quiet,
            Err(RecvTimeoutError::Disconnected) => {
                (self.on, self.watched, self.followed) = (None, BTreeSet::new(), None);
                return Woke::Lost;
            }
        };
        let end = Instant::now() + CAP;
        let mut all = vec![first];
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            let Ok(more) = heard.recv_timeout(QUIET.min(left)) else {
                break;
            };
            all.push(more);
        }
        let (mut paths, mut dropped) = (BTreeSet::new(), BTreeSet::new());
        for heard in all {
            match heard {
                Heard::Lost => {
                    self.lost = true;
                    return Woke::Lost;
                }
                Heard::Paths {
                    paths: more,
                    dropped: drops,
                } => {
                    dropped.extend(more.iter().filter(|_| drops).cloned());
                    paths.extend(more);
                }
            }
        }
        Woke::Paths { paths, dropped }
    }
}
