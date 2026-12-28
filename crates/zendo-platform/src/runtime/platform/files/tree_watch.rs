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
use crate::core::shared::tree_io;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::outlet::Outlet;
use super::sources::{Knows, ToldTree, Watched, tell_found, watched};
use super::tree_walk::{Walk, Walked};
#[cfg(any(test, feature = "testing"))]
pub(crate) use super::tree_watch_hooks::held;
#[cfg(any(test, feature = "testing"))]
pub use super::tree_watch_hooks::hold;
#[cfg(any(test, feature = "testing"))]
use super::tree_watch_hooks::round;
use super::tree_watcher::Backend;
use super::tree_watching::{Told, Watching, Woke};
use crate::core::shared::tree::{Scan, Scanned, Want};
use crate::core::shared::watches::{WatchFailed, WatchStop};
use std::{env, mem};

/// A full walk comes at least this often while the watch works (FILES-103).
pub(in crate::runtime) const FULL: Duration = Duration::from_secs(60);
/// The source looks at its subscription at least this often.
const CHECK: Duration = Duration::from_secs(1);
/// More changed folders than this in a burst: one full walk costs less than their walks.
const MANY: usize = 64;
/// The most passes of `follow` in one round: folders that another program makes again and again
/// wait for the next round, after the events, the subscription and the sinks.
const PASSES: usize = 8;

/// The outlets of the source of the tree, which the root gives, each the sink of the owner of its
/// answers (ADR 0043): the facts of the tree, the stop of the watch at its limit (FILES-104), and
/// its failure (FAIL-1).
#[derive(Clone)]
pub struct Sinks {
    pub tree: Arc<dyn Outlet<tree_io::News>>,
    pub limit: Arc<dyn Outlet<WatchStop>>,
    pub failed: Arc<dyn Outlet<WatchFailed>>,
}

impl Sinks {
    /// What the watch told goes to its outlet.
    fn tell(&self, told: Told) {
        match told {
            Told::Limit(fact) => self.limit.send(fact),
            Told::Failed(fact) => self.failed.send(fact),
        };
    }
}

/// What the source knows of the folder of the view since its last full walk.
struct Known {
    /// What the source asks of the documents.
    knows: Knows,
    scan: Scan,
    /// The subscription of the source: a fact goes only while it wants `scan`.
    wanted: Watched<Scan>,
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
    /// and the ones under them go, and the next pass of `follow` watches them again.
    renewed: Vec<PathBuf>,
}

/// The files of the open tree: a full walk, the watch of its folders, and a message when what it
/// finds is different from the last fact that went to the core (FILES-9, SUB-3). `knows` scans the
/// tree and finds its notes.
pub(crate) fn watch_tree(
    (every, knows): (Duration, Knows),
    wanted: Watched<Scan>,
    sinks: Sinks,
    told: &ToldTree,
    backend: Backend,
) {
    let sink = &*sinks.tree;
    let (mut watching, mut known, mut revs) = (Watching::new(backend), None::<Known>, 0);
    loop {
        let Some(scan) = watched(&wanted).filter(|_| !sink.is_closed()) else {
            return;
        };
        #[cfg(any(test, feature = "testing"))]
        round(&scan.root);
        let interval = interval(watching.on(), &scan.want, every);
        let (mut now, whole) = match known.take() {
            Some(k) if k.scan == scan && !k.due(interval) => (k, false),
            _ => (full((told, &wanted), sink, (scan, knows), &mut revs), true),
        };
        let settled = follow(&mut watching, &mut now, whole, (told, &sinks), &mut revs);
        // A follow that goes on waits for no time: the next round goes on with it.
        let most = settled.then(|| now.left(interval).min(CHECK));
        let woke = watching.wait(most.unwrap_or_default());
        // A change after the end of the subscription, or of another scan, tells nothing.
        let Some(still) = watched(&wanted).filter(|_| !sink.is_closed()) else {
            return;
        };
        known = match woke {
            _ if still != now.scan => None,
            Woke::Quiet => Some(now),
            Woke::Lost => Some(now.full_after(every)),
            Woke::Paths { paths, dropped } => {
                let mut changed = now.change(told, sink, &paths, (every, &mut revs));
                watching.forget(&dropped);
                watching.renew(mem::take(&mut changed.renewed));
                Some(changed)
            }
        };
    }
}

/// The watches follow the folders of `now`, when they changed since the last follow or the limit
/// grew. `whole`: the folders come from a full walk. A walk of the folders that got their watch
/// now may find a folder made between the walk and the watch of its parent: it gets its watch in
/// the next pass, until the folders stay the same, at most `PASSES` passes (FILES-101). True when
/// the watches follow the folders; false when the next round goes on.
fn follow(
    watching: &mut Watching,
    now: &mut Known,
    mut whole: bool,
    (told, sinks): (&ToldTree, &Sinks),
    revs: &mut u64,
) -> bool {
    let settled = |watching: &Watching, now: &Known| {
        watching.followed == Some(now.rev) && !watching.may_start_again(|| now.folders().len())
    };
    for _ in 0..PASSES {
        if settled(watching, now) {
            return true;
        }
        let (msg, added) = watching.follow(&now.folders(), mem::take(&mut whole));
        watching.followed = Some(now.rev);
        msg.into_iter().for_each(|msg| sinks.tell(msg));
        // A file or a folder made in a new folder before its watch: a walk after the watch sees it.
        if !added.is_empty() && added.len() <= MANY && now.rewalk(told, &*sinks.tree, &added) {
            now.rev = next(revs);
        }
        watching.renew(mem::take(&mut now.renewed));
    }
    settled(watching, now)
}

/// The time between two full walks: a minute while the watch works, else `every`. The changed
/// view asks git at each `every`: a change of the text of a file or of the index of git gives no
/// event of a folder.
fn interval(watching: bool, want: &Want, every: Duration) -> Duration {
    if watching && !matches!(want, Want::Changes { .. }) {
        FULL
    } else {
        every
    }
}

fn next(revs: &mut u64) -> u64 {
    *revs += 1;
    *revs
}

/// A full walk of the folder of the view, under the lock of the facts of the tree, for the source
/// of the subscription `wanted`; its folders get the next number of `revs`.
fn full(
    (told, wanted): (&ToldTree, &Watched<Scan>),
    sink: &dyn Outlet<tree_io::News>,
    (scan, knows): (Scan, Knows),
    revs: &mut u64,
) -> Known {
    #[cfg(any(test, feature = "testing"))]
    held(&scan);
    let (walk, walked) = tell_found(told, sink, Some(wanted), || {
        let (found, walked) = (knows.scan)(scan.clone(), true);
        (
            found,
            walked.map_or((None, Walked::default()), |(walk, walked)| {
                (Some(walk), walked)
            }),
        )
    });
    let (notes_files, notes_folders, rules) = (
        (knows.notes)(&scan),
        (knows.notes_folders)(&scan),
        rules_of(&scan.root),
    );
    Known {
        knows,
        scan,
        wanted: Arc::clone(wanted),
        walk,
        walked,
        notes_files,
        notes_folders,
        rules,
        full: Instant::now(),
        force: None,
        rev: next(revs),
        last_walk: Vec::new(),
        renewed: Vec::new(),
    }
}

/// The files of the rules of git that the walk reads outside its folders.
fn rules_of(root: &Path) -> Vec<PathBuf> {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    [
        Some(root.join(".git/info/exclude")),
        config.map(|c| c.join("git/ignore")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

impl Known {
    fn due(&self, interval: Duration) -> bool {
        let now = Instant::now();
        now >= self.full + interval || self.force.is_some_and(|at| now >= at)
    }

    /// The time until the next full walk.
    fn left(&self, interval: Duration) -> Duration {
        let at = self.force.map_or(self.full + interval, |force| {
            force.min(self.full + interval)
        });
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
        let rules = self
            .rules
            .iter()
            .filter_map(|r| r.parent())
            .filter(|p| p.is_dir())
            .map(Path::to_path_buf);
        walked
            .chain(self.notes_folders.iter().cloned())
            .chain(rules)
            .collect()
    }

    /// The changes of `paths`: their folders walked again; a full walk when only a full walk knows
    /// what changed, after `every` since the last one: the rules of git changed, the changed view
    /// asks git again, or a burst changed many folders.
    fn change(
        mut self,
        told: &ToldTree,
        sink: &dyn Outlet<tree_io::News>,
        paths: &BTreeSet<PathBuf>,
        (every, revs): (Duration, &mut u64),
    ) -> Known {
        let ignore = |p: &&PathBuf| {
            p.file_name().is_some_and(|n| n == ".gitignore")
                && self.walked.folder_of(&self.scan.root, p).is_some()
        };
        if paths.iter().any(|p| ignore(&p) || self.rules.contains(p))
            || matches!(self.scan.want, Want::Changes { .. })
        {
            return self.full_after(every);
        }
        let folders = self.walked.folders_of(&self.scan.root, paths);
        if folders.len() > MANY {
            return self.full_after(Duration::ZERO);
        }
        let notes = self
            .notes_folders
            .iter()
            .any(|dir| paths.iter().any(|p| p.starts_with(dir)));
        self.last_walk = folders.iter().cloned().collect();
        if self.walk_again(told, sink, &folders, notes) || notes {
            self.rev = next(revs);
        }
        self
    }

    /// Walks the folders `added` again, which got their watch after their walk. True when the
    /// folders to watch may have changed: the folders of the walk, or the notes walked again.
    fn rewalk(
        &mut self,
        told: &ToldTree,
        sink: &dyn Outlet<tree_io::News>,
        added: &[PathBuf],
    ) -> bool {
        let known: BTreeSet<PathBuf> = self.walked.folders.iter().cloned().collect();
        let folders: BTreeSet<PathBuf> = added
            .iter()
            .filter_map(|f| f.strip_prefix(&self.scan.root).ok())
            .filter(|f| known.contains(*f))
            .map(Path::to_path_buf)
            .collect();
        let notes = added.iter().any(|f| self.notes_folders.contains(f));
        self.walk_again(told, sink, &folders, notes) || notes
    }

    /// Walks `folders` again, and the notes when `notes`, under the lock of the facts of the tree;
    /// the answer goes to the core when it is new. True when the folders of the walk changed.
    fn walk_again(
        &mut self,
        told: &ToldTree,
        sink: &dyn Outlet<tree_io::News>,
        folders: &BTreeSet<PathBuf>,
        notes: bool,
    ) -> bool {
        if folders.is_empty() && !notes {
            return false;
        }
        let wanted = Arc::clone(&self.wanted);
        tell_found(told, sink, Some(&wanted), || {
            if notes {
                (self.notes_files, self.notes_folders) = (
                    (self.knows.notes)(&self.scan),
                    (self.knows.notes_folders)(&self.scan),
                );
            }
            let (changed, whole) = self.walk.as_ref().map_or((false, Vec::new()), |walk| {
                walk.again(&mut self.walked, folders)
            });
            self.renewed
                .extend(whole.iter().map(|f| self.scan.root.join(f)));
            (self.found(), changed)
        })
    }

    fn found(&self) -> Scanned {
        let dirs = self
            .walk
            .as_ref()
            .map(|w| w.dirs(&self.walked))
            .unwrap_or_default();
        let named_files = (self.knows.named)(&self.scan);
        Scanned {
            scan: self.scan.clone(),
            files: self.walked.files.clone(),
            dirs,
            notes_files: self.notes_files.clone(),
            named_files,
            changes: None,
            made: Default::default(),
            against: None,
            main_from_origin: false,
        }
    }
}

#[cfg(test)]
#[path = "tree_watch_tests.rs"]
mod tests;
