//! The sources with real threads and a real folder.
use super::{Arc, Duration, Look, Mutex, Ptys, Scan, Scans, Seen, Told, ToldTree, Watched};
use crate::core::shared::library_io;
use crate::core::shared::tree_io;
use crate::core::shared::watches::WatchFailed;
use crate::runtime::platform::files::tree_watch_hooks::rounds;
use crate::runtime::platform::outlet::Outlet;
use crate::runtime::platform::sources::{Own, PtySubs};
use crate::runtime::platform::test_sources::{self, Got};
use crate::runtime::platform::tree_watch;
use crate::runtime::platform::tree_watcher::Backend;
use std::fs::Permissions;
use std::os::unix::fs as unix_fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use std::{env, fs as std_fs, iter, thread};
use tokio::sync::mpsc;
use tokio::sync::mpsc::UnboundedReceiver;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits::{Signal, WITHIN, wait_until};
use zendo_test_support::testing::within_three_runs_now;

fn look(root: &Path) -> Look {
    Look {
        root: root.to_path_buf(),
        notes: root.join("docs"),
        ..Look::default()
    }
}

/// The looks of the disk source of the test `N` so far: each test counts the steps of its source.
static LOOKS: [AtomicUsize; 3] = [
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
];

/// The look at the disk of the program, counted in `LOOKS[N]`.
fn counted<const N: usize>(look: &Look) -> Seen {
    LOOKS[N].fetch_add(1, Ordering::SeqCst);
    test_sources::look(look)
}

/// Waits until the disk source of the test `N` ended a look after now: it starts a look after
/// the next one. Each look tells its fact before the next look starts.
fn one_more_look<const N: usize>() {
    let now = LOOKS[N].load(Ordering::SeqCst);
    wait_until("the source ends one more look", || {
        LOOKS[N].load(Ordering::SeqCst) >= now + 2
    });
}

/// Waits until each thread of a source ended: only the senders of `owned` are left.
fn ended(inbox: &UnboundedReceiver<Got>, owned: usize) {
    wait_until("the thread of the source ends", || {
        inbox.sender_strong_count() == owned
    });
}

/// Puts the note `name` into the folder of the notes of `root` whole: a file beside the folder,
/// then a rename into it. A look of the source sees no note or the whole note. `std_fs::write`
/// creates the note before it writes it: a look between the two, which the watch of the folder
/// starts at the create, sees an empty note, and the write can end in a later tick of the clock
/// of the file system, so the next look sees a newer note and tells a second change.
fn put_note(root: &Path, name: &str, text: &str) {
    let beside = root.join(format!("{name}.part"));
    std_fs::write(&beside, text).unwrap();
    std_fs::rename(&beside, root.join("docs").join(name)).unwrap();
}

/// The next message of a source, within `wait`.
fn next(inbox: &mut UnboundedReceiver<Got>, wait: Duration) -> Option<Got> {
    let end = Instant::now() + wait;
    loop {
        match inbox.try_recv() {
            Ok(msg) => return Some(msg),
            Err(_) if Instant::now() > end => return None,
            Err(_) => thread::sleep(Duration::from_millis(20)),
        }
    }
}

// SUB-2, SUB-3: a new subscription starts its source, which pushes a message when what it
// watches changes and is quiet while nothing changes; a subscription that is gone stops it.
#[test]
fn the_disk_source_tells_a_change_and_is_quiet_without_one() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-sources-disk-{}", test_folder::tag())),
    );
    let _ = std_fs::remove_dir_all(&root);
    std_fs::create_dir_all(root.join("docs")).unwrap();
    let (sink, mut inbox) = mpsc::unbounded_channel();
    let mut sources = test_sources::sources(&sink);
    // The senders that the sources keep: the sinks of the owners.
    let kept = inbox.sender_strong_count();
    (sources.knows.look, sources.disk_every) = (counted::<0>, Duration::from_millis(100));
    sources.sync(&[Own::Disk(look(&root))], &mut Record::default());
    assert!(
        matches!(
            next(&mut inbox, WITHIN),
            Some(Got::Disk(library_io::News::Seen(_)))
        ),
        "the first look tells what is there"
    );
    one_more_look::<0>();
    assert!(inbox.try_recv().is_err(), "nothing changed: no message");
    put_note(&root, "a.md", "# A\n");
    let Some(Got::Disk(library_io::News::Seen(seen))) = next(&mut inbox, WITHIN) else {
        panic!("a new note is a change")
    };
    assert_eq!(seen.notes.0, 1);
    // The subscription stays with the same look: the source is not started again, and is quiet.
    sources.sync(&[Own::Disk(look(&root))], &mut Record::default());
    one_more_look::<0>();
    assert!(inbox.try_recv().is_err());
    sources.sync(&[], &mut Record::default());
    // The sources keep their senders only: the thread of the source ended, and no message came
    // before the end; a look that began before the stop told nothing, as nothing changed.
    ended(&inbox, kept);
    assert!(
        inbox.try_recv().is_err(),
        "the subscription is gone: its source is quiet"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-16, WRITE-25: the watch of the folder of the notes tells a change at once, long before the
// interval of the look, which stays.
#[test]
fn the_watch_of_the_folder_tells_a_change_at_once() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-sources-watch-{}", test_folder::tag())),
    );
    let _ = std_fs::remove_dir_all(&root);
    std_fs::create_dir_all(root.join("docs")).unwrap();
    let (sink, mut inbox) = mpsc::unbounded_channel();
    let mut sources = test_sources::sources(&sink);
    sources.disk_every = Duration::from_secs(60);
    sources.sync(&[Own::Disk(look(&root))], &mut Record::default());
    // The source watches the folder before its first look.
    assert!(
        matches!(
            next(&mut inbox, WITHIN),
            Some(Got::Disk(library_io::News::Seen(_)))
        ),
        "the first look tells what is there"
    );
    std_fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let Some(Got::Disk(library_io::News::Seen(seen))) = next(&mut inbox, WITHIN) else {
        panic!("the watch tells the new note")
    };
    assert_eq!(seen.notes.0, 1);
    sources.sync(&[], &mut Record::default());
    let _ = std_fs::remove_dir_all(&root);
}

// SUB-3: the source of the tree scans at its interval, and tells a result only when it is
// different from the last one that it told.
#[test]
fn the_tree_source_tells_a_change_and_is_quiet_without_one() {
    use crate::core::shared::tree::{Scan, Want};
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-sources-tree-{}", test_folder::tag())),
    );
    let _ = std_fs::remove_dir_all(&root);
    std_fs::create_dir_all(root.join("docs")).unwrap();
    std_fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let scan = Scan {
        root: root.clone(),
        want: Want::Under {
            under: root.clone(),
            text: false,
        },
        notes: None,
        named: Vec::new(),
    };
    let (sink, mut inbox) = mpsc::unbounded_channel();
    let watched: Watched<Scan> = Arc::new(Mutex::new(Some(scan)));
    let theirs = Arc::clone(&watched);
    let sinks = tree_watch::Sinks {
        tree: test_sources::ear(&sink, Got::Tree),
        limit: test_sources::ear(&sink, Got::Limit),
        failed: test_sources::ear(&sink, Got::Failed),
    };
    // The thread of the source holds the only senders.
    drop(sink);
    thread::spawn(move || {
        tree_watch::watch_tree(
            (Duration::from_millis(100), test_sources::KNOWS),
            theirs,
            sinks,
            &ToldTree::default(),
            Backend::system(),
        )
    });
    let Some(Got::Tree(tree_io::News::Scanned(first))) = next(&mut inbox, WITHIN) else {
        panic!("the first scan tells what is there")
    };
    assert_eq!(first.files, vec![PathBuf::from("docs/a.md")]);
    // One more whole round of the source: a round that began after now ended the one before it.
    let now = rounds(&root);
    wait_until("the source of the tree ends one more round", || {
        rounds(&root) >= now + 2
    });
    assert!(inbox.try_recv().is_err(), "nothing changed: no message");
    std_fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    let Some(Got::Tree(tree_io::News::Scanned(second))) = next(&mut inbox, WITHIN) else {
        panic!("a new file is a change")
    };
    assert_eq!(second.files.len(), 2);
    *watched.lock().unwrap() = None;
    // The thread of the source held the only sender: it ended, and no message came before the
    // end; a scan that began before the stop told nothing, as nothing changed.
    ended(&inbox, 0);
    assert!(
        inbox.try_recv().is_err(),
        "the subscription is gone: its source is quiet"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// SUB-3, TICKET-1: a scan that the core asked for and the source of the tree tell one sequence.
// The source tells one file; a file comes, and a scan of the core tells two; the file goes: the
// source tells one file again, because it compares the tree with the last fact that the core
// got, also from a scan of the core.
#[test]
fn a_scan_of_the_core_and_the_source_of_the_tree_tell_one_sequence() {
    use crate::core::shared::tree::{Scan, Want};
    let root = test_folder::own(env::temp_dir().join(format!(
        "zendo-sources-tree-sequence-{}",
        test_folder::tag()
    )));
    let _ = std_fs::remove_dir_all(&root);
    std_fs::create_dir_all(root.join("docs")).unwrap();
    std_fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let scan = Scan {
        root: root.clone(),
        want: Want::Under {
            under: root.clone(),
            text: false,
        },
        notes: None,
        named: Vec::new(),
    };
    let files = |msg: Option<Got>| {
        if let Some(Got::Tree(tree_io::News::Scanned(found))) = msg {
            Some(found.files.len())
        } else {
            None
        }
    };
    let (sink, mut inbox) = mpsc::unbounded_channel();
    let mut sources = test_sources::sources(&sink);
    // The scans of the source are two seconds apart: the steps below fit between two of them.
    sources.tree_every = Duration::from_secs(2);
    sources.sync(&[Own::Tree(scan.clone())], &mut Record::default());
    assert_eq!(
        files(next(&mut inbox, WITHIN)),
        Some(1),
        "the first scan of the source"
    );
    std_fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    sources.scan_now(scan);
    assert_eq!(
        files(next(&mut inbox, WITHIN)),
        Some(2),
        "the scan of the core"
    );
    std_fs::remove_file(root.join("docs/b.md")).unwrap();
    // The watch of the folder can tell the new file before the scan of the core: that scan then
    // tells two files once more, and the fact that the file is gone comes after it.
    let end = Instant::now() + WITHIN;
    let mut told = None;
    while told != Some(1) && Instant::now() < end {
        told = files(next(&mut inbox, Duration::from_secs(1))).or(told);
    }
    sources.sync(&[], &mut Record::default());
    let _ = std_fs::remove_dir_all(&root);
    assert_eq!(told, Some(1), "the source tells that the file is gone");
}

/// A fake service of the screens: it records each start and each stop of a source.
#[derive(Default)]
struct Record(Vec<String>);

impl Ptys for Record {
    fn start(&mut self, n: usize) {
        self.0.push(format!("start {n}"));
    }

    fn stop(&mut self, n: usize) {
        self.0.push(format!("stop {n}"));
    }
}

// SUB-2, SUB-4: the runtime compares the subscriptions after each step: a new one starts its
// source, one that is gone stops it, and one that stays is not touched.
#[test]
fn a_source_starts_and_stops_with_its_subscription() {
    let (mut subs, mut record) = (PtySubs::default(), Record::default());
    subs.sync([1], &mut record);
    subs.sync([1, 2], &mut record);
    subs.sync([1, 2], &mut record);
    subs.sync([2], &mut record);
    subs.sync([], &mut record);
    assert_eq!(record.0, ["start 1", "start 2", "stop 1", "stop 2"]);
}

/// A look that finds nothing: its fact is only its number.
fn numbered(look: &Look) -> Seen {
    Seen {
        number: look.number,
        ..Seen::default()
    }
}

/// The number of the fact of the disk in `msg`.
fn number_of(msg: Option<Got>) -> Option<u64> {
    match msg {
        Some(Got::Disk(library_io::News::Seen(seen))) => Some(seen.number),
        _ => None,
    }
}

// SUB-3, TICKET-1: a look of the core that the source of the disk told already, with its number,
// as the source of a subscription to the same look that looks first, sends no second fact; a
// look of the core with a new number tells its fact also when the disk did not change.
#[test]
fn a_fact_of_the_disk_goes_to_the_core_once() {
    let (sink, mut inbox) = mpsc::unbounded_channel();
    let mut sources = test_sources::sources(&sink);
    (sources.knows.look, sources.disk_every) = (numbered, WITHIN * 4);
    let held = HeldLooks::hold(&mut sources);
    let first = Look {
        number: 1,
        ..Look::default()
    };
    sources.sync(&[Own::Disk(first.clone())], &mut Record::default());
    assert_eq!(
        number_of(next(&mut inbox, WITHIN)),
        Some(1),
        "the source looks first"
    );
    sources.look_now(first);
    held.open();
    assert_eq!(held.sent(1), [false], "the fact went to the core already");
    sources.look_now(Look {
        number: 2,
        ..Look::default()
    });
    assert_eq!(held.sent(2), [false, true], "a new look tells its fact");
    assert_eq!(number_of(next(&mut inbox, WITHIN)), Some(2));
    sources.sync(&[], &mut Record::default());
    assert!(
        all(&mut inbox).is_empty(),
        "no second fact of the first look"
    );
}

// SUB-3, TICKET-1: the source told the fact of the newer look 2 first, as after an event of a
// folder; the older look 1 of the core, which came late, sends nothing, since the core drops an
// answer older than one that it has, and the look 2 of the core finds its fact told: the core gets
// one fact, not three.
#[test]
fn an_older_look_of_the_core_tells_nothing_after_a_newer_fact() {
    let (sink, mut inbox) = mpsc::unbounded_channel();
    let mut sources = test_sources::sources(&sink);
    (sources.knows.look, sources.disk_every) = (numbered, WITHIN * 4);
    let held = HeldLooks::hold(&mut sources);
    let newer = Look {
        number: 2,
        ..Look::default()
    };
    sources.sync(&[Own::Disk(newer.clone())], &mut Record::default());
    assert_eq!(
        number_of(next(&mut inbox, WITHIN)),
        Some(2),
        "the source tells the newer fact first"
    );
    sources.look_now(Look {
        number: 1,
        ..Look::default()
    });
    held.open();
    assert_eq!(held.sent(1), [false], "the older look comes too late");
    sources.look_now(newer);
    assert_eq!(held.sent(2), [false, false], "the newer fact went already");
    sources.sync(&[], &mut Record::default());
    assert!(all(&mut inbox).is_empty(), "one fact of the disk");
}

/// The messages that wait in the inbox now.
fn all(inbox: &mut UnboundedReceiver<Got>) -> Vec<Got> {
    iter::from_fn(|| inbox.try_recv().ok()).collect()
}

// WRITE-16 (S75-1): a folder that changes all the time gives a few looks a second, not one for
// each change. The count is bound by the time of the writes, about 2 s, at one look a second
// (GAP) and four more: a run over it runs again.
#[test]
fn a_busy_folder_gives_few_looks() {
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let root = test_folder::own(
            env::temp_dir().join(format!("zendo-sources-busy-{run}-{}", test_folder::tag())),
        );
        let _ = std_fs::remove_dir_all(&root);
        std_fs::create_dir_all(root.join("docs")).unwrap();
        let (sink, mut inbox) = mpsc::unbounded_channel();
        let mut sources = test_sources::sources(&sink);
        sources.disk_every = Duration::from_secs(60);
        sources.sync(&[Own::Disk(look(&root))], &mut Record::default());
        assert!(matches!(
            next(&mut inbox, WITHIN),
            Some(Got::Disk(library_io::News::Seen(_)))
        ));
        let dir = root.join("docs");
        // The writes pace a busy folder: a write each 20 ms for 2 s, longer on a busy machine.
        let started = Instant::now();
        let busy = thread::spawn(move || {
            (0..100).for_each(|n| {
                std_fs::write(dir.join(format!("{n}.md")), "x").unwrap();
                thread::sleep(Duration::from_millis(20));
            })
        });
        busy.join().unwrap();
        let bound = usize::try_from(started.elapsed().as_secs())
            .unwrap_or(usize::MAX)
            .saturating_add(4);
        // The look of the last write: the fact with each of the 100 notes.
        let mut seen = Vec::new();
        wait_until("the look of the last write", || {
            seen.extend(all(&mut inbox));
            seen.iter().any(
                |m| matches!(m, Got::Disk(library_io::News::Seen(seen)) if seen.notes.0 == 100),
            )
        });
        sources.sync(&[], &mut Record::default());
        let _ = std_fs::remove_dir_all(&root);
        let looks = seen
            .iter()
            .filter(|m| matches!(m, Got::Disk(library_io::News::Seen(_))))
            .count();
        (1..=bound)
            .contains(&looks)
            .then_some(())
            .ok_or_else(|| format!("{looks} looks for 100 changes, at most {bound}"))
    });
}

// WRITE-16 (S75-6, M9): the folder of an open document outside the notes folder, and the folder of
// the file that a linked open document names, are watched.
#[test]
fn the_folder_of_the_open_document_is_watched() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-sources-open-{}", test_folder::tag())),
    );
    let _ = std_fs::remove_dir_all(&root);
    for folder in ["docs", "away", "real"] {
        std_fs::create_dir_all(root.join(folder)).unwrap();
    }
    std_fs::write(root.join("away/plan.md"), "# Plan\n").unwrap();
    std_fs::write(root.join("real/target.md"), "# Target\n").unwrap();
    unix_fs::symlink(root.join("real/target.md"), root.join("away/link.md")).unwrap();
    for (open, changed) in [
        ("away/plan.md", "away/plan.md"),
        ("away/link.md", "real/target.md"),
    ] {
        let (sink, mut inbox) = mpsc::unbounded_channel();
        let mut sources = test_sources::sources(&sink);
        sources.disk_every = Duration::from_secs(60);
        let look = Look {
            open: Some(root.join(open)),
            ..look(&root)
        };
        sources.sync(&[Own::Disk(look)], &mut Record::default());
        // The source watches the folders before its first look.
        assert!(matches!(
            next(&mut inbox, WITHIN),
            Some(Got::Disk(library_io::News::Seen(_)))
        ));
        std_fs::write(root.join(changed), "# Changed and longer\n").unwrap();
        assert!(
            matches!(
                next(&mut inbox, WITHIN),
                Some(Got::Disk(library_io::News::Seen(_)))
            ),
            "{open}: the change comes long before the interval of a minute"
        );
        sources.sync(&[], &mut Record::default());
    }
    let _ = std_fs::remove_dir_all(&root);
}

// FAIL-1 (S75-7): a watch that the system refuses is told to the core once; the look goes on, on
// each system: the test refuses the watch (`folder_watch::refuse`).
#[test]
fn a_refused_watch_is_told() {
    let root = test_folder::own(env::temp_dir().join(format!(
        "zendo-sources-refused-by-test-{}",
        test_folder::tag()
    )));
    let _ = std_fs::remove_dir_all(&root);
    std_fs::create_dir_all(root.join("docs")).unwrap();
    super::super::folder_watch::refuse(&root.join("docs"));
    let (sink, mut inbox) = mpsc::unbounded_channel();
    let mut sources = test_sources::sources(&sink);
    (sources.knows.look, sources.disk_every) = (counted::<2>, Duration::from_millis(100));
    sources.sync(&[Own::Disk(look(&root))], &mut Record::default());
    // Each look of the source comes after its try of the watch: three looks, three tries.
    wait_until("three looks of the source", || {
        LOOKS[2].load(Ordering::SeqCst) >= 3
    });
    let told = all(&mut inbox);
    sources.sync(&[], &mut Record::default());
    assert_eq!(
        told.iter()
            .filter(|m| matches!(m, Got::Failed(WatchFailed::Disk(_))))
            .count(),
        1,
        "{told:?}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// FAIL-1 (S75-7): a watch that does not start is told to the core once; the look goes on.
#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "the FSEvents of macOS watch a folder that the user cannot read: `a_refused_watch_is_told` refuses it in the test"
)]
fn a_watch_that_does_not_start_is_told() {
    use std::os::unix::fs::PermissionsExt;
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-sources-refused-{}", test_folder::tag())),
    );
    let _ = std_fs::remove_dir_all(&root);
    std_fs::create_dir_all(root.join("docs")).unwrap();
    std_fs::set_permissions(root.join("docs"), Permissions::from_mode(0o000)).unwrap();
    let (sink, mut inbox) = mpsc::unbounded_channel();
    let mut sources = test_sources::sources(&sink);
    (sources.knows.look, sources.disk_every) = (counted::<1>, Duration::from_millis(100));
    sources.sync(&[Own::Disk(look(&root))], &mut Record::default());
    // Each look of the source comes after its try of the watch: three looks, three tries.
    wait_until("three looks of the source", || {
        LOOKS[1].load(Ordering::SeqCst) >= 3
    });
    let told = all(&mut inbox);
    sources.sync(&[], &mut Record::default());
    std_fs::set_permissions(root.join("docs"), Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        told.iter()
            .filter(|m| matches!(m, Got::Failed(WatchFailed::Disk(_))))
            .count(),
        1,
        "{told:?}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// ADR 0043, COMP-6, PILLAR-18: each source tells its answers through the outlet that the root
// gives, the sink of their owner: the disk the library and the status bar, the tree its facts.
type Looks = fn(&Look) -> Seen;
type DiskSinks = (
    Arc<dyn Outlet<library_io::News>>,
    Arc<dyn Outlet<WatchFailed>>,
);
const _: fn(&Told, &dyn Outlet<library_io::News>, (&Look, Looks)) -> bool = super::tell_disk;
const _: fn(Watched<Look>, DiskSinks, (&Told, Looks), Duration) = super::watch_disk;
const _: fn(&ToldTree, &dyn Outlet<tree_io::News>, (Scan, Scans), bool) = super::tell_tree;

/// The hold of a test on the looks of the core of one `Sources`: each waits until the hold opens,
/// at most twice `WITHIN`, so that a test that never opens it ends, and fails; then the hold
/// keeps whether the look sent its fact to the core.
#[derive(Default)]
struct HeldLooks {
    gate: Signal,
    sent: StdMutex<Vec<bool>>,
}

impl HeldLooks {
    /// Each look of the core of `sources` waits until the hold that comes back opens.
    fn hold(sources: &mut super::Sources<Own>) -> Arc<Self> {
        let held = Arc::new(Self::default());
        let theirs = Arc::clone(&held);
        sources.hold_looks(Arc::new(move |tell| {
            let _ = theirs.gate.set_within(WITHIN * 2);
            let sent = tell();
            theirs.sent.lock().unwrap().push(sent);
            sent
        }));
        held
    }

    /// The looks of the core go on.
    fn open(&self) {
        self.gate.set();
    }

    /// Whether each of the first `n` looks of the core that ended sent its fact, once they ended.
    fn sent(&self, n: usize) -> Vec<bool> {
        let sent = || self.sent.lock().unwrap().clone();
        wait_until("the looks of the core end", || sent().len() >= n);
        sent()
    }
}
