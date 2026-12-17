//! The source of the tree (ADR 0036): it walks the folder of the view, watches each folder that the
//! walk found, without recursion, and walks again only a folder that changed (FILES-101 to
//! FILES-103). A folder in a folder walked again that is new, or another folder on the disk than
//! the one of its name (its inode changed: made again, or moved there), is walked whole, and it
//! and the folders under it get their watches again; a folder whose inode stayed, as after `touch`
//! or `chmod`, keeps its watches and is not walked into. The watcher drops the watches of a path
//! that went or moved away and of the folders under it, also when the same folder comes back:
//! they get their watches again too. A full walk comes at a change of the scan and once a minute;
//! after a lost event, a change of the rules of git or a change in the changed view, at most once
//! an interval; without a watch, at each interval (FILES-104, FILES-109). After a lost event each
//! folder of the full walk gets its watch again: the lost events may have dropped watches
//! (FILES-117).
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::sink::Sink;
use super::sources::{ToldTree, Watched, tell_found, watched};
use super::tree_watcher::Backend;
use super::tree_watching::{Told, Watching, Woke};
use crate::core::{status, tree, watch_limit};
use super::tree_walk::{Walk, Walked};
use super::tree_git::answer_walked;
use crate::core::shared::tree::{Scan, Scanned, Want};
use crate::docs::tree::{named_of, notes_folders, notes_of};
use std::{env, mem};
#[cfg(test)]
use crate::testing::waits;
#[cfg(test)]
use crate::testing::waits::Signal;
#[cfg(test)]
use std::sync::{Arc, Mutex, PoisonError};

/// A full walk comes at least this often while the watch works (FILES-103).
pub(super) const FULL: Duration = Duration::from_secs(60);
/// The source looks at its subscription at least this often.
const CHECK: Duration = Duration::from_secs(1);
/// More changed folders than this in a burst: one full walk costs less than their walks.
const MANY: usize = 64;

/// The sinks of the source of the tree, each typed by the owner of its answers (ADR 0043): the
/// facts of the tree, the stop of the watch at its limit (FILES-104), and its failure (FAIL-1).
#[derive(Clone)]
pub(crate) struct Sinks {
    pub(crate) tree: Sink<tree::News>,
    pub(crate) limit: Sink<watch_limit::Msg>,
    pub(crate) status: Sink<status::Msg>,
}

impl Sinks {
    /// What the watch told goes to its owner.
    fn tell(&self, told: Told) {
        match told {
            Told::Limit(msg) => self.limit.send(msg),
            Told::Failed(msg) => self.status.send(msg),
        };
    }
}

/// What the source knows of the folder of the view since its last full walk.
struct Known {
    scan: Scan,
    walk: Option<Walk>,
    walked: Walked,
    notes_files: Vec<PathBuf>,
    notes_folders: Vec<PathBuf>,
    /// The files of the rules of git outside the walk: `.git/info/exclude` and the global ignore.
    rules: Vec<PathBuf>,
    full: Instant,
    /// A full walk is due at this time: events were lost, or the rules changed.
    force: Option<Instant>,
    /// The number of the folders that the source watches: a new one at each change of them.
    rev: u64,
    /// The folders that the last change walked again.
    last_walk: Vec<PathBuf>,
    /// The folders, from the root, that walks since the last follow walked whole: their watches
    /// and the ones under them go, and the next follow watches them again.
    renewed: Vec<PathBuf>,
}

/// The files of the open tree: a full walk, the watch of its folders, and a message when what it
/// finds is different from the last fact that went to the core (FILES-9, SUB-3).
pub(crate) fn watch_tree(every: Duration, wanted: Watched<Scan>, sinks: Sinks, told: &ToldTree, backend: Backend) {
    let sink = &sinks.tree;
    let (mut watching, mut known, mut revs) = (Watching::new(backend), None::<Known>, 0);
    loop {
        let Some(scan) = watched(&wanted).filter(|_| !sink.is_closed()) else { return };
        #[cfg(test)]
        round(&scan.root);
        let interval = interval(watching.on(), &scan.want, every);
        let (mut now, whole) = match known.take() {
            Some(k) if k.scan == scan && !k.due(interval) => (k, false),
            _ => (full(told, sink, scan, next(&mut revs)), true),
        };
        if watching.followed != Some(now.rev) || watching.may_start_again(|| now.folders().len()) {
            let (msg, added) = watching.follow(&now.folders(), whole);
            watching.followed = Some(now.rev);
            msg.into_iter().for_each(|msg| sinks.tell(msg));
            // A file made in a new folder before its watch: a walk after the watch sees it.
            if !added.is_empty() && added.len() <= MANY {
                now.rewalk(told, sink, &added);
                watching.forget(&mem::take(&mut now.renewed));
            }
        }
        let woke = watching.wait(now.left(interval).min(CHECK));
        // A change after the end of the subscription, or of another scan, tells nothing.
        let Some(still) = watched(&wanted).filter(|_| !sink.is_closed()) else { return };
        known = match woke {
            _ if still != now.scan => None,
            Woke::Quiet => Some(now),
            Woke::Lost => Some(now.full_after(every)),
            Woke::Paths { paths, dropped } => {
                let mut changed = now.change(told, sink, &paths, (every, &mut revs));
                watching.forget(dropped.iter().chain(&mem::take(&mut changed.renewed)));
                Some(changed)
            }
        };
    }
}

/// The time between two full walks: a minute while the watch works, else `every`. The changed
/// view asks git at each `every`: a change of the text of a file or of the index of git gives no
/// event of a folder.
fn interval(watching: bool, want: &Want, every: Duration) -> Duration {
    if watching && !matches!(want, Want::Changes { .. }) { FULL } else { every }
}

fn next(revs: &mut u64) -> u64 {
    *revs += 1;
    *revs
}

/// A full walk of the folder of the view, under the lock of the facts of the tree.
fn full(told: &ToldTree, sink: &Sink<tree::News>, scan: Scan, rev: u64) -> Known {
    #[cfg(test)]
    held(&scan);
    let (walk, walked) = tell_found(told, sink, false, || {
        let (found, walked) = answer_walked(scan.clone(), true);
        (found, walked.map_or((None, Walked::default()), |(walk, walked)| (Some(walk), walked)))
    });
    let (notes_files, notes_folders, rules) = (notes_of(&scan), notes_folders(&scan), rules_of(&scan.root));
    Known { scan, walk, walked, notes_files, notes_folders, rules, full: Instant::now(), force: None, rev, last_walk: Vec::new(), renewed: Vec::new() }
}

/// The files of the rules of git that the walk reads outside its folders.
fn rules_of(root: &Path) -> Vec<PathBuf> {
    let config = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    [Some(root.join(".git/info/exclude")), config.map(|c| c.join("git/ignore"))].into_iter().flatten().collect()
}

impl Known {
    fn due(&self, interval: Duration) -> bool {
        let now = Instant::now();
        now >= self.full + interval || self.force.is_some_and(|at| now >= at)
    }

    /// The time until the next full walk.
    fn left(&self, interval: Duration) -> Duration {
        let at = self.force.map_or(self.full + interval, |force| force.min(self.full + interval));
        at.saturating_duration_since(Instant::now())
    }

    /// A full walk is due, but not before `every` after the last one.
    fn full_after(mut self, every: Duration) -> Known {
        let at = (self.full + every).max(Instant::now());
        self.force = Some(self.force.map_or(at, |force| force.min(at)));
        self
    }

    /// The folders to watch: the folders of the walk, of the notes and of the rules, from the root.
    fn folders(&self) -> BTreeSet<PathBuf> {
        let walked = self.walked.folders.iter().map(|f| self.scan.root.join(f));
        let rules = self.rules.iter().filter_map(|r| r.parent()).filter(|p| p.is_dir()).map(Path::to_path_buf);
        walked.chain(self.notes_folders.iter().cloned()).chain(rules).collect()
    }

    /// The changes of `paths`: their folders walked again; a full walk when only a full walk knows
    /// what changed, after `every` since the last one: the rules of git changed, the changed view
    /// asks git again, or a burst changed many folders.
    fn change(mut self, told: &ToldTree, sink: &Sink<tree::News>, paths: &BTreeSet<PathBuf>, (every, revs): (Duration, &mut u64)) -> Known {
        let ignore = |p: &&PathBuf| p.file_name().is_some_and(|n| n == ".gitignore") && self.walked.folder_of(&self.scan.root, p).is_some();
        if paths.iter().any(|p| ignore(&p) || self.rules.contains(p)) || matches!(self.scan.want, Want::Changes { .. }) {
            return self.full_after(every);
        }
        let folders = self.walked.folders_of(&self.scan.root, paths);
        if folders.len() > MANY {
            return self.full_after(Duration::ZERO);
        }
        let notes = self.notes_folders.iter().any(|dir| paths.iter().any(|p| p.starts_with(dir)));
        self.last_walk = folders.iter().cloned().collect();
        if self.walk_again(told, sink, &folders, notes) || notes {
            self.rev = next(revs);
        }
        self
    }

    /// Walks the folders `added` again, which got their watch after their walk.
    fn rewalk(&mut self, told: &ToldTree, sink: &Sink<tree::News>, added: &[PathBuf]) {
        let known: BTreeSet<PathBuf> = self.walked.folders.iter().cloned().collect();
        let folders: BTreeSet<PathBuf> = added.iter().filter_map(|f| f.strip_prefix(&self.scan.root).ok()).filter(|f| known.contains(*f)).map(Path::to_path_buf).collect();
        let notes = added.iter().any(|f| self.notes_folders.contains(f));
        self.walk_again(told, sink, &folders, notes);
    }

    /// Walks `folders` again, and the notes when `notes`, under the lock of the facts of the tree;
    /// the answer goes to the core when it is new. True when the folders of the walk changed.
    fn walk_again(&mut self, told: &ToldTree, sink: &Sink<tree::News>, folders: &BTreeSet<PathBuf>, notes: bool) -> bool {
        if folders.is_empty() && !notes {
            return false;
        }
        tell_found(told, sink, false, || {
            if notes {
                (self.notes_files, self.notes_folders) = (notes_of(&self.scan), notes_folders(&self.scan));
            }
            let (changed, whole) = self.walk.as_ref().map_or((false, Vec::new()), |walk| walk.again(&mut self.walked, folders));
            self.renewed.extend(whole.iter().map(|f| self.scan.root.join(f)));
            (self.found(), changed)
        })
    }

    fn found(&self) -> Scanned {
        let dirs = self.walk.as_ref().map(|w| w.dirs(&self.walked)).unwrap_or_default();
        let named_files = named_of(&self.scan);
        Scanned { scan: self.scan.clone(), files: self.walked.files.clone(), dirs, notes_files: self.notes_files.clone(), named_files, changes: None, made: Default::default(), against: None }
    }
}

/// The rounds of the sources of the tree so far, by their roots: a test counts the steps of its
/// source.
#[cfg(test)]
static ROUNDS: Mutex<Vec<(PathBuf, usize)>> = Mutex::new(Vec::new());

/// A source of the tree of `root` begins a round.
#[cfg(test)]
fn round(root: &Path) {
    let mut rounds = ROUNDS.lock().unwrap_or_else(PoisonError::into_inner);
    match rounds.iter_mut().find(|(known, _)| known == root) {
        Some((_, count)) => *count += 1,
        None => rounds.push((root.to_path_buf(), 1)),
    }
}

/// The rounds that the source of the tree of `root` began so far.
#[cfg(test)]
pub(crate) fn rounds(root: &Path) -> usize {
    ROUNDS.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|(known, _)| known == root).map_or(0, |(_, count)| *count)
}

/// The gates of the scans of the tree that tests hold, by their roots.
#[cfg(test)]
type Gate = Arc<Signal>;
#[cfg(test)]
static HOLDS: Mutex<Vec<(PathBuf, Gate)>> = Mutex::new(Vec::new());

/// The hold of a test on the scans of the tree of a root, of the source and of the command: they
/// wait until it opens, and the answer of a scan comes at a point that the test knows. It opens
/// and ends when it goes, also when the test fails before it opens it.
#[cfg(test)]
pub(crate) struct Hold {
    root: PathBuf,
    gate: Gate,
}

#[cfg(test)]
impl Hold {
    /// The scans of the root go on.
    pub(crate) fn open(&self) {
        self.gate.set();
    }
}

#[cfg(test)]
impl Drop for Hold {
    fn drop(&mut self) {
        self.gate.set();
        let mut holds = HOLDS.lock().unwrap_or_else(PoisonError::into_inner);
        holds.retain(|(known, gate)| *known != self.root || !Arc::ptr_eq(gate, &self.gate));
    }
}

/// Holds each scan of the tree of `root` until the hold opens or goes.
#[cfg(test)]
pub(crate) fn hold(root: &Path) -> Hold {
    let gate = Gate::default();
    let mut holds = HOLDS.lock().unwrap_or_else(PoisonError::into_inner);
    holds.retain(|(known, _)| known != root);
    holds.push((root.to_path_buf(), Gate::clone(&gate)));
    Hold { root: root.to_path_buf(), gate }
}

/// The scan `scan` waits while a test holds the scans of its root, at most twice `WITHIN`, so that
/// a test that never opens its gate ends, and fails.
#[cfg(test)]
pub(super) fn held(scan: &Scan) {
    let gate = HOLDS.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|(known, _)| *known == scan.root).map(|(_, gate)| Gate::clone(gate));
    if let Some(gate) = gate {
        let _ = gate.set_within(waits::WITHIN * 2);
    }
}

#[cfg(test)]
#[path = "tree_watch_tests.rs"]
mod tests;
