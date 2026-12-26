//! The sources of the subscriptions (chapter 10 of the zendo book). After each step of the core,
//! the loop gives the list of `app::sub::subscriptions`: a new subscription starts its source, a
//! subscription that is gone stops it, and one that stays keeps its source, with what it
//! watches as the model says it now (SUB-2, SUB-4). A source runs on a thread of its own and
//! pushes its events into the queue of the loop; nothing asks it for news (SUB-3, SUB-7,
//! SUB-10). The runtime keeps the sources (SUB-8). Each source sends its answers through the
//! outlet that the root gives, the sink of their owner (ADR 0043); the starter of the root keeps the
//! sources of the pillars beside them (PILLAR-18).
use crate::core::shared::disk::{Look, Seen};
use crate::core::shared::tree_io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::outlet::Outlet;
use super::tree_walk::{Walk, Walked};
use crate::core::shared::tree::{Scan, Scanned};
use crate::core::shared::{library_io, watches::WatchFailed};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::thread;
#[cfg(test)]
use zendo_test_support::testing::waits::{self, Signal};

/// What a source watches now; none: the subscription is gone, and the thread of the source ends.
pub(in crate::runtime) type Watched<T> = Arc<Mutex<Option<T>>>;

/// A source looks this often at what it watches.
pub(in crate::runtime) const EVERY: Duration = Duration::from_secs(1);

/// The service that has the screens of the terminals: a source of a screen starts and stops
/// there.
pub trait Ptys {
    fn start(&mut self, n: usize);
    fn stop(&mut self, n: usize);
}

/// A subscription that a source of the platform follows, which the root finds in a subscription
/// of the program: the screen of a terminal, the disk, or the file tree.
pub enum Own {
    Pty(usize),
    Disk(Look),
    Tree(Scan),
}

/// The sources of the screens that run: one for each screen that the program subscribes to.
#[derive(Default)]
pub struct PtySubs {
    on: BTreeSet<usize>,
}

impl PtySubs {
    /// Start the source of each new screen of `wanted`, stop the one of each screen that is gone,
    /// and do not touch the others (SUB-2, SUB-4).
    pub fn sync(&mut self, wanted: impl IntoIterator<Item = usize>, ptys: &mut dyn Ptys) {
        let now: BTreeSet<usize> = wanted.into_iter().collect();
        self.on.difference(&now).for_each(|n| ptys.stop(*n));
        now.difference(&self.on).for_each(|n| ptys.start(*n));
        self.on = now;
    }
}

/// The last fact of the disk that went to the core, from the source or from a look of the core:
/// each tells only what is different from it and not older. A look stores its fact and sends it
/// under the lock, so the order of the facts in the queue is the order of the stores.
type Told = Arc<Mutex<Option<Seen>>>;

/// The last fact of the tree that went to the core, from the source or from a scan of the core,
/// as `Told` for the disk.
pub(in crate::runtime) type ToldTree = Arc<Mutex<Option<Scanned>>>;

/// A scan of the tree with its walk, which a watch of the tree follows when the flag asks for its
/// folders.
pub(crate) type Scans = fn(Scan, bool) -> (Scanned, Option<(Walk, Walked)>);

/// What the sources ask of the documents, which the root gives (PILLAR-18): a look at the disk, a
/// scan of the tree with its walk, the notes of a scan and their folders, and the named files that
/// are there.
#[derive(Clone, Copy)]
pub(crate) struct Knows {
    pub(crate) look: fn(&Look) -> Seen,
    pub(crate) scan: Scans,
    pub(crate) notes: fn(&Scan) -> Vec<PathBuf>,
    pub(crate) notes_folders: fn(&Scan) -> Vec<PathBuf>,
    pub(crate) named: fn(&Scan) -> Vec<PathBuf>,
}

/// The outlets of the sources of the platform, each the sink of the owner of the answers of its
/// source, which the root gives (ADR 0043): the facts of the disk, a watch of the disk that fails,
/// and the outlets of the source of the tree.
#[derive(Clone)]
pub(in crate::runtime) struct Sinks {
    pub(in crate::runtime) seen: Arc<dyn Outlet<library_io::News>>,
    /// The status bar, for a watch of the disk that fails.
    pub(in crate::runtime) failed: Arc<dyn Outlet<WatchFailed>>,
    pub(in crate::runtime) tree: super::tree_watch::Sinks,
}

/// The starter that the root keeps beside the sources of the platform: the sources of the
/// pillars, each with the sink of the owner of its answers (PILLAR-18).
pub(in crate::runtime) trait Start<S> {
    /// Start, keep or stop each of its sources for the subscriptions `wanted` (SUB-2, SUB-4).
    fn sync(&mut self, wanted: &[S]);
}

/// What the core asked of a source, in the sequence of its facts (SUB-3, TICKET-1): a look at the
/// disk, or a scan of the tree. The router names the command.
pub enum Asked {
    Look(Look),
    Scan(Scan),
}

/// The sources of the subscriptions `S` of a program.
pub struct Sources<S> {
    sinks: Sinks,
    /// What a source of the platform follows in a subscription, which the root gives.
    own: fn(&S) -> Option<Own>,
    ptys: PtySubs,
    disk: Option<Watched<Look>>,
    told: Told,
    /// What the sources ask of the documents, which the root gives; a test gives its own look.
    knows: Knows,
    /// The sources of the pillars.
    start: Box<dyn Start<S> + Send>,
    tree: Option<Watched<Scan>>,
    told_tree: ToldTree,
    /// The source of the tree walks this often without a watch.
    tree_every: Duration,
    /// The watches of the source of the tree; a test gives its own.
    tree_backend: super::tree_watcher::Backend,
    /// The source of the disk looks this often, and at each change of a watched folder.
    disk_every: Duration,
    /// The hold of a test on the looks of the core: the source of the disk can look first.
    #[cfg(test)]
    held: Option<Arc<HeldLooks>>,
}

impl<S> Sources<S> {
    /// The sources over the outlets `sinks`, beside the sources of the pillars of `start`; `knows`
    /// looks at the disk and scans the tree, and `own` finds what a source of the platform follows
    /// in a subscription.
    pub(in crate::runtime) fn new(
        sinks: Sinks,
        start: Box<dyn Start<S> + Send>,
        own: fn(&S) -> Option<Own>,
        knows: Knows,
    ) -> Self {
        Self {
            sinks,
            own,
            ptys: PtySubs::default(),
            disk: None,
            told: Told::default(),
            knows,
            start,
            tree: None,
            told_tree: ToldTree::default(),
            tree_every: TREE_EVERY,
            tree_backend: super::tree_watcher::Backend::system(),
            disk_every: EVERY,
            #[cfg(test)]
            held: None,
        }
    }

    /// The look at the disk is `look`: a slow one of a test.
    #[cfg(test)]
    pub(crate) fn set_look(&mut self, look: fn(&Look) -> Seen) {
        self.knows.look = look;
    }

    /// Each look of the core waits until the hold that comes back opens (`HeldLooks`).
    #[cfg(test)]
    pub(crate) fn hold_looks(&mut self) -> Arc<HeldLooks> {
        Arc::clone(self.held.insert(Arc::default()))
    }

    /// What the core asked of a source, which the router gives: a look or a scan.
    pub(in crate::runtime) fn now(&self, asked: Asked) {
        match asked {
            Asked::Look(look) => self.look_now(look),
            Asked::Scan(scan) => self.scan_now(scan),
        }
    }

    /// A look at the disk that the core asked for: its fact is in the sequence of the source of
    /// the disk (SUB-3, TICKET-1). It runs on a thread of its own.
    pub fn look_now(&self, look: Look) {
        let (told, sink, does) = (
            Arc::clone(&self.told),
            Arc::clone(&self.sinks.seen),
            self.knows.look,
        );
        #[cfg(test)]
        let held = self.held.clone();
        thread::spawn(move || {
            let tell = || tell_disk(&told, &*sink, (&look, does));
            #[cfg(test)]
            let tell = || held.as_deref().map_or_else(tell, |held| held.around(tell));
            tell();
        });
    }

    /// A scan of the tree that the core asked for: its fact is in the sequence of the source of
    /// the tree, so an older scan never comes after a newer fact (SUB-3, TICKET-1). It runs on a
    /// thread of its own.
    pub fn scan_now(&self, scan: Scan) {
        let told = Arc::clone(&self.told_tree);
        let (tree, knows) = (Arc::clone(&self.sinks.tree.tree), self.knows);
        thread::spawn(move || tell_tree(&told, &*tree, (scan, knows.scan), true));
    }

    /// Start, keep or stop each source for the subscriptions `wanted`; `ptys` has the screens,
    /// and the starter the sources of the pillars.
    pub fn sync(&mut self, wanted: &[S], ptys: &mut dyn Ptys) {
        let own: Vec<Own> = wanted.iter().filter_map(self.own).collect();
        let screens = own.iter().filter_map(|own| match own {
            Own::Pty(n) => Some(*n),
            _ => None,
        });
        self.ptys.sync(screens, ptys);
        let look = own.iter().find_map(|own| match own {
            Own::Disk(look) => Some(look.clone()),
            _ => None,
        });
        let (told, does, every, sinks) = (
            Arc::clone(&self.told),
            self.knows.look,
            self.disk_every,
            &self.sinks,
        );
        follow(
            &mut self.disk,
            look,
            &(Arc::clone(&sinks.seen), Arc::clone(&sinks.failed)),
            move |look, sinks| watch_disk(look, sinks, (&told, does), every),
        );
        self.start.sync(wanted);
        let tree = own.into_iter().find_map(|own| match own {
            Own::Tree(scan) => Some(scan),
            _ => None,
        });
        let (told, every, backend, knows) = (
            Arc::clone(&self.told_tree),
            self.tree_every,
            self.tree_backend,
            self.knows,
        );
        follow(&mut self.tree, tree, &sinks.tree, move |scan, sinks| {
            super::tree_watch::watch_tree((every, knows), scan, sinks, &told, backend)
        });
    }
}

/// One source: start its thread for a new subscription, with a clone of the sinks `sink` of the
/// owners of its answers, tell a running one what to watch now, and let it end when the
/// subscription is gone.
pub(in crate::runtime) fn follow<
    T: Clone + PartialEq + Send + 'static,
    S: Clone + Send + 'static,
>(
    source: &mut Option<Watched<T>>,
    wanted: Option<T>,
    sink: &S,
    run: impl FnOnce(Watched<T>, S) + Send + 'static,
) {
    match (source.as_ref(), wanted) {
        (Some(watched), Some(now)) => {
            let mut held = watched.lock().unwrap();
            if held.as_ref() != Some(&now) {
                *held = Some(now);
            }
        }
        (None, Some(now)) => {
            let watched: Watched<T> = Arc::new(Mutex::new(Some(now)));
            let (theirs, sink) = (Arc::clone(&watched), sink.clone());
            thread::spawn(move || run(theirs, sink));
            *source = Some(watched);
        }
        (Some(watched), None) => {
            *watched.lock().unwrap() = None;
            *source = None;
        }
        (None, None) => {}
    }
}

/// What the source watches now; none ends the source.
pub(in crate::runtime) fn watched<T: Clone>(watched: &Watched<T>) -> Option<T> {
    watched.lock().unwrap().clone()
}

/// The disk: a look at each change of the folder of the notes and of the open document (WRITE-16),
/// and each `every`, which stays (WRITE-25); a message when what it sees is different from the
/// last fact that went to the core. Changes made outside zendo come this way: Claude Code, git
/// pull, another editor.
fn watch_disk(
    look: Watched<Look>,
    (sink, status): (
        Arc<dyn Outlet<library_io::News>>,
        Arc<dyn Outlet<WatchFailed>>,
    ),
    (told, does): (&Told, fn(&Look) -> Seen),
    every: Duration,
) {
    let mut folders = super::folder_watch::FolderWatch::default();
    loop {
        let Some(look) = watched(&look).filter(|_| !sink.is_closed()) else {
            return;
        };
        folders.follow(&super::folder_watch::folders_of(
            &look.notes,
            look.open.as_deref(),
        ));
        // A watch that does not start is told once; the look goes on (FAIL-1, S75-7).
        if let Some(why) = folders.failure() {
            status.send(WatchFailed::Disk(why));
        }
        tell_disk(told, &*sink, (&look, does));
        folders.wait(every);
    }
}

/// One look, of the source or of the core: its fact goes to the core when no fact went yet, or
/// when it differs from the last fact that went and its number is not below the number of that
/// fact (SUB-3, TICKET-1). True when it went.
///
/// - A look of the core has a new number, so its fact goes also when the disk did not change.
/// - A fact equal to the last one, with its number, does not go again: the core has that answer,
///   as when a subscription to the look of the core looked first.
/// - A fact with a lower number does not go: the facts go under the lock, in the order of the
///   queue, so the core has the newer one already and drops the older one (`number < looked`).
///   The core gives the backups of a fact to the conflicts component only when the library takes
///   the fact (`Out::Backups`), so an older fact would change nothing there either.
///
/// A second fact would only wake the loop.
fn tell_disk(
    told: &Told,
    sink: &dyn Outlet<library_io::News>,
    (look, does): (&Look, fn(&Look) -> Seen),
) -> bool {
    let mut last = told.lock().unwrap();
    let seen = does(look);
    let tells = last
        .as_ref()
        .is_none_or(|last| seen != *last && seen.number >= last.number);
    if tells {
        *last = Some(seen.clone());
        sink.send(library_io::News::Seen(Box::new(seen)));
    }
    tells
}

/// The hold of a test on the looks of the core of one `Sources`: each waits until the hold opens,
/// at most twice `WITHIN`, so that a test that never opens it ends, and fails; then the hold
/// keeps whether the look sent its fact to the core.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct HeldLooks {
    gate: Signal,
    sent: Mutex<Vec<bool>>,
}

#[cfg(test)]
impl HeldLooks {
    /// The looks of the core go on.
    pub(crate) fn open(&self) {
        self.gate.set();
    }

    /// Whether each of the first `n` looks of the core that ended sent its fact, once they ended.
    pub(crate) fn sent(&self, n: usize) -> Vec<bool> {
        let sent = || self.sent.lock().unwrap().clone();
        waits::wait_until("the looks of the core end", || sent().len() >= n);
        sent()
    }

    /// The look `tell` after the hold opens; the hold keeps whether it sent its fact.
    fn around(&self, tell: impl FnOnce() -> bool) -> bool {
        let _ = self.gate.set_within(waits::WITHIN * 2);
        let sent = tell();
        self.sent.lock().unwrap().push(sent);
        sent
    }
}

/// Without a watch, the source of the tree walks this often (FILES-104).
pub const TREE_EVERY: Duration = Duration::from_secs(5);

/// One scan: its fact goes to the core when `always`, else when it is new.
fn tell_tree(
    told: &ToldTree,
    sink: &dyn Outlet<tree_io::News>,
    (scan, scans): (Scan, Scans),
    always: bool,
) {
    #[cfg(test)]
    super::tree_watch::held(&scan);
    tell_found(told, sink, always, || (scans(scan, false).0, ()));
}

/// Under the lock of the facts of the tree, `find` finds the answer of a scan; it goes to the core
/// when `always`, else when it is new. The scan runs under the lock, so the order of the facts in
/// the queue is the order of the scans. The source keeps the answer without what the view makes
/// of it, and makes that only for a fact that goes.
pub(in crate::runtime) fn tell_found<T>(
    told: &ToldTree,
    sink: &dyn Outlet<tree_io::News>,
    always: bool,
    find: impl FnOnce() -> (Scanned, T),
) -> T {
    let mut last = told.lock().unwrap();
    let (found, more) = find();
    if always || last.as_ref() != Some(&found) {
        *last = Some(found.clone());
        sink.send(tree_io::News::Scanned(Box::new(found.with_made())));
    }
    more
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod tests;
