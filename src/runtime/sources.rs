//! The sources of the subscriptions (chapter 10 of the zendo book). After each step of the core,
//! the loop gives the list of `app::sub::subscriptions`: a new subscription starts its source, a
//! subscription that is gone stops it, and one that stays keeps its source, with what it
//! watches as the model says it now (SUB-2, SUB-4). A source runs on a thread of its own and
//! pushes its events into the queue of the loop; nothing asks it for news (SUB-3, SUB-7,
//! SUB-10). The runtime keeps the sources (SUB-8).
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::mpsc::UnboundedSender;

use crate::core::app::{BoardWatch, Cmd, Msg, Sub};
use crate::docs::disk::{Look, Seen};
use crate::docs::tree::{Scan, Scanned};
use crate::procs;
use crate::core::{background, board_link, library, status, tree};
use std::{process, thread};
use std::collections::BTreeSet;
use std::path::PathBuf;
#[cfg(test)]
use crate::testing::waits::{self, Signal};

/// What a source watches now; none: the subscription is gone, and the thread of the source ends.
pub(super) type Watched<T> = Arc<Mutex<Option<T>>>;

/// A source looks this often at what it watches.
const EVERY: Duration = Duration::from_secs(1);

/// The service that has the screens of the terminals: a source of a screen starts and stops
/// there.
pub trait Ptys {
    fn start(&mut self, n: usize);
    fn stop(&mut self, n: usize);
}

/// The sources of the screens that run: one for each `Sub::Pty` of the model.
#[derive(Default)]
pub struct PtySubs {
    on: BTreeSet<usize>,
}

impl PtySubs {
    /// Start the source of each new subscription, stop the one of each subscription that is
    /// gone, and do not touch the others (SUB-2, SUB-4).
    pub fn sync(&mut self, wanted: &[Sub], ptys: &mut dyn Ptys) {
        let now: BTreeSet<usize> = wanted.iter().filter_map(|sub| if let Sub::Pty(n) = sub { Some(*n) } else { None }).collect();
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
pub(super) type ToldTree = Arc<Mutex<Option<Scanned>>>;

pub struct Sources {
    sink: UnboundedSender<Msg>,
    ptys: PtySubs,
    disk: Option<Watched<Look>>,
    told: Told,
    /// The look at the disk; a test gives its own.
    look: fn(&Look) -> Seen,
    procs: Option<Watched<Vec<u32>>>,
    board: Option<Watched<BoardWatch>>,
    tree: Option<Watched<Scan>>,
    syntaxes: Option<Watched<PathBuf>>,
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

impl Sources {
    pub fn new(sink: UnboundedSender<Msg>) -> Self {
        Self { sink, ptys: PtySubs::default(), disk: None, told: Told::default(), look: super::disk_look::look, procs: None, board: None, tree: None, syntaxes: None, told_tree: ToldTree::default(), tree_every: TREE_EVERY, tree_backend: super::tree_watcher::Backend::system(), disk_every: EVERY, #[cfg(test)] held: None }
    }

    /// The look at the disk is `look`: a slow one of a test.
    #[cfg(test)]
    pub(crate) fn set_look(&mut self, look: fn(&Look) -> Seen) {
        self.look = look;
    }

    /// Each look of the core waits until the hold that comes back opens (`HeldLooks`).
    #[cfg(test)]
    pub(crate) fn hold_looks(&mut self) -> Arc<HeldLooks> {
        Arc::clone(self.held.insert(Arc::default()))
    }

    /// A look at the disk that the core asked for: its fact is in the sequence of the source of
    /// the disk (SUB-3, TICKET-1). It runs on a thread of its own.
    pub fn look_now(&self, look: Look) {
        let (told, sink, does) = (Arc::clone(&self.told), self.sink.clone(), self.look);
        #[cfg(test)]
        let held = self.held.clone();
        // A panic of the look comes to the core as the failure of its command (FAIL-1).
        thread::spawn(move || {
            let tell = || tell_disk(&told, &sink, (&look, does));
            #[cfg(test)]
            let tell = || held.as_deref().map_or_else(tell, |held| held.around(tell));
            super::guard::caught(&sink, &Cmd::docs(library::Cmd::LookAtDisk(look.clone())), || {
                tell();
            });
        });
    }

    /// A scan of the tree that the core asked for: its fact is in the sequence of the source of
    /// the tree, so an older scan never comes after a newer fact (SUB-3, TICKET-1). It runs on a
    /// thread of its own.
    pub fn scan_now(&self, scan: Scan) {
        let (told, sink) = (Arc::clone(&self.told_tree), self.sink.clone());
        thread::spawn(move || super::guard::caught(&sink, &Cmd::docs(tree::Cmd::ScanTree(scan.clone())), || tell_tree(&told, &sink, scan.clone(), true)));
    }

    /// Start, keep or stop each source for the subscriptions `wanted`; `ptys` has the screens.
    pub fn sync(&mut self, wanted: &[Sub], ptys: &mut dyn Ptys) {
        self.ptys.sync(wanted, ptys);
        let look = wanted.iter().find_map(|sub| if let Sub::Disk(look) = sub { Some(look.clone()) } else { None });
        let groups = wanted.iter().find_map(|sub| if let Sub::Procs(groups) = sub { Some(groups.clone()) } else { None });
        let (told, does, every) = (Arc::clone(&self.told), self.look, self.disk_every);
        follow(&mut self.disk, look, &self.sink, move |look, sink| watch_disk(look, sink, (&told, does), every));
        let board = wanted.iter().find_map(|sub| if let Sub::Board(watch) = sub { Some(watch.clone()) } else { None });
        follow(&mut self.procs, groups, &self.sink, watch_procs);
        follow(&mut self.board, board, &self.sink, watch_board);
        let syntaxes = wanted.iter().find_map(|sub| if let Sub::Syntaxes(dir) = sub { Some(dir.clone()) } else { None });
        follow(&mut self.syntaxes, syntaxes, &self.sink, super::syntax_watch::watch_syntaxes);
        let tree = wanted.iter().find_map(|sub| if let Sub::Tree(scan) = sub { Some(scan.clone()) } else { None });
        let (told, every, backend) = (Arc::clone(&self.told_tree), self.tree_every, self.tree_backend);
        follow(&mut self.tree, tree, &self.sink, move |scan, sink| super::tree_watch::watch_tree(every, scan, sink, &told, backend));
    }
}

/// One source: start its thread for a new subscription, tell a running one what to watch now,
/// and let it end when the subscription is gone.
fn follow<T: Clone + PartialEq + Send + 'static>(source: &mut Option<Watched<T>>, wanted: Option<T>, sink: &UnboundedSender<Msg>, run: impl FnOnce(Watched<T>, UnboundedSender<Msg>) + Send + 'static) {
    match (source.as_ref(), wanted) {
        (Some(watched), Some(now)) => {
            let mut held = watched.lock().unwrap_or_else(|e| e.into_inner());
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
            *watched.lock().unwrap_or_else(|e| e.into_inner()) = None;
            *source = None;
        }
        (None, None) => {}
    }
}

/// What the source watches now; none ends the source.
pub(super) fn watched<T: Clone>(watched: &Watched<T>) -> Option<T> {
    watched.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The disk: a look at each change of the folder of the notes and of the open document (WRITE-16),
/// and each `every`, which stays (WRITE-25); a message when what it sees is different from the
/// last fact that went to the core. Changes made outside zendo come this way: Claude Code, git
/// pull, another editor.
fn watch_disk(look: Watched<Look>, sink: UnboundedSender<Msg>, (told, does): (&Told, fn(&Look) -> Seen), every: Duration) {
    let mut folders = super::folder_watch::FolderWatch::default();
    loop {
        let Some(look) = watched(&look).filter(|_| !sink.is_closed()) else { return };
        folders.follow(&super::folder_watch::folders_of(&look.notes, look.open.as_deref()));
        // A watch that does not start is told once; the look goes on (FAIL-1, S75-7).
        if let Some(why) = folders.failure() {
            let _ = sink.send(Msg::Status(status::Msg::WatchFailed(why)));
        }
        tell_disk(told, &sink, (&look, does));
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
///   Before that drop, the conflicts component reads the backups of each fact (`before_look`):
///   from an older fact it would take the stale stamps of the backups over the newer ones, read
///   again each backup whose stamp differs and each waiting backup that went, and read them once
///   more at the next fact.
///
/// A second fact would only wake the loop.
fn tell_disk(told: &Told, sink: &UnboundedSender<Msg>, (look, does): (&Look, fn(&Look) -> Seen)) -> bool {
    let mut last = told.lock().unwrap_or_else(|e| e.into_inner());
    let seen = does(look);
    let tells = last.as_ref().is_none_or(|last| seen != *last && seen.number >= last.number);
    if tells {
        *last = Some(seen.clone());
        let _ = sink.send(Msg::docs(library::News::Seen(Box::new(seen))));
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
        let sent = || self.sent.lock().unwrap_or_else(|e| e.into_inner()).clone();
        waits::wait_until("the looks of the core end", || sent().len() >= n);
        sent()
    }

    /// The look `tell` after the hold opens; the hold keeps whether it sent its fact.
    fn around(&self, tell: impl FnOnce() -> bool) -> bool {
        let _ = self.gate.set_within(waits::WITHIN * 2);
        let sent = tell();
        self.sent.lock().unwrap_or_else(|e| e.into_inner()).push(sent);
        sent
    }
}

/// Without a watch, the source of the tree walks this often (FILES-104).
pub const TREE_EVERY: Duration = Duration::from_secs(5);

/// One scan: its fact goes to the core when `always`, else when it is new.
fn tell_tree(told: &ToldTree, sink: &UnboundedSender<Msg>, scan: Scan, always: bool) {
    #[cfg(test)]
    super::tree_watch::held(&scan);
    tell_found(told, sink, always, || (super::tree_git::answer(scan), ()));
}

/// Under the lock of the facts of the tree, `find` finds the answer of a scan; it goes to the core
/// when `always`, else when it is new. The scan runs under the lock, so the order of the facts in
/// the queue is the order of the scans. The source keeps the answer without what the view makes
/// of it, and makes that only for a fact that goes.
pub(super) fn tell_found<T>(told: &ToldTree, sink: &UnboundedSender<Msg>, always: bool, find: impl FnOnce() -> (Scanned, T)) -> T {
    let mut last = told.lock().unwrap_or_else(|e| e.into_inner());
    let (found, more) = find();
    if always || last.as_ref() != Some(&found) {
        *last = Some(found.clone());
        let _ = sink.send(Msg::docs(tree::News::Scanned(Box::new(found.with_made()))));
    }
    more
}

/// The process tree: a scan each second (ADR 0009, ADR 0016, ADR 0023). A process that started
/// a moment ago has no child yet: the first scan comes after the wait, so that the label of a
/// new shell is the command that it runs (BG-1).
fn watch_procs(groups: Watched<Vec<u32>>, sink: UnboundedSender<Msg>) {
    loop {
        thread::sleep(EVERY);
        let Some(groups) = watched(&groups).filter(|_| !sink.is_closed()) else { return };
        let _ = sink.send(scan(&groups));
    }
}

/// The board: a look at the journal and at the processes of the posts four times a second.
fn watch_board(watch: Watched<BoardWatch>, sink: UnboundedSender<Msg>) {
    let mut eye = BoardEye::default();
    loop {
        thread::sleep(Duration::from_millis(250));
        let Some(watch) = watched(&watch).filter(|_| !sink.is_closed()) else { return };
        if let Some(msg) = eye.look(&watch) {
            let _ = sink.send(msg);
        }
    }
}

/// What the source of the board saw last: the journal file with its size, and the posts whose
/// process runs; and the time of its last heartbeat.
#[derive(Default)]
pub struct BoardEye {
    seen: Option<((u64, u64), Vec<String>)>,
    beat: Option<Instant>,
}

impl BoardEye {
    /// One look: the heartbeat of this zendo each second (BOARD-22), and a message when the
    /// journal or the processes of the posts are different from the last look (BOARD-30).
    pub fn look(&mut self, watch: &BoardWatch) -> Option<Msg> {
        use crate::board::{Beat, Journal, now_ms, proc_alive};
        let journal = Journal::at(&watch.dir);
        if self.beat.is_none_or(|at| at.elapsed() >= EVERY) {
            self.beat = Some(Instant::now());
            let _ = journal.beat(&Beat { pid: process::id(), repo: watch.repo.clone(), at: now_ms(), sessions: watch.sessions.clone() });
        }
        let alive: Vec<String> = watch.posts.iter().filter(|(_, pid, start)| proc_alive(*pid, *start)).map(|(id, ..)| id.clone()).collect();
        let now = (journal.stamp(), alive.clone());
        (self.seen.as_ref() != Some(&now)).then(|| {
            self.seen = Some(now);
            Msg::agent(board_link::Msg::Stirred(alive))
        })
    }
}

/// One scan of the process tree, with the groups of `groups` that are still there.
pub fn scan(groups: &[u32]) -> Msg {
    let exist = groups.iter().copied().filter(|pgid| procs::group_exists(*pgid)).collect();
    Msg::Background(background::Msg::Procs { me: process::id(), procs: procs::list(), exist })
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod tests;
