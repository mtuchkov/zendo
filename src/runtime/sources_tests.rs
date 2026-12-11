//! The sources with real threads and a real folder.
use super::*;

fn look(root: &std::path::Path) -> Look {
    Look { root: root.to_path_buf(), notes: root.join("docs"), ..Look::default() }
}

/// The next message of a source, within `wait`.
fn next(inbox: &mut tokio::sync::mpsc::UnboundedReceiver<Msg>, wait: Duration) -> Option<Msg> {
    let end = std::time::Instant::now() + wait;
    loop {
        match inbox.try_recv() {
            Ok(msg) => return Some(msg),
            Err(_) if std::time::Instant::now() > end => return None,
            Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

// SUB-2, SUB-3: a new subscription starts its source, which pushes a message when what it
// watches changes and is quiet while nothing changes; a subscription that is gone stops it.
#[test]
fn the_disk_source_tells_a_change_and_is_quiet_without_one() {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-sources-disk-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut sources = Sources::new(sink);
    sources.sync(&[Sub::Disk(look(&root))], &mut Record::default());
    assert!(matches!(next(&mut inbox, Duration::from_secs(5)), Some(Msg::DiskSeen(_))), "the first look tells what is there");
    assert!(next(&mut inbox, Duration::from_millis(2500)).is_none(), "nothing changed: no message");
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let Some(Msg::DiskSeen(seen)) = next(&mut inbox, Duration::from_secs(5)) else { panic!("a new note is a change") };
    assert_eq!(seen.notes.0, 1);
    // The subscription stays with the same look: the source is not started again, and is quiet.
    sources.sync(&[Sub::Disk(look(&root))], &mut Record::default());
    assert!(next(&mut inbox, Duration::from_millis(2500)).is_none());
    sources.sync(&[], &mut Record::default());
    std::fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    assert!(next(&mut inbox, Duration::from_millis(2500)).is_none(), "the subscription is gone: its source is quiet");
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-16, WRITE-25: the watch of the folder of the notes tells a change at once, long before the
// interval of the look, which stays.
#[test]
fn the_watch_of_the_folder_tells_a_change_at_once() {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-sources-watch-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut sources = Sources::new(sink);
    sources.disk_every = Duration::from_secs(60);
    sources.sync(&[Sub::Disk(look(&root))], &mut Record::default());
    assert!(matches!(next(&mut inbox, Duration::from_secs(5)), Some(Msg::DiskSeen(_))), "the first look tells what is there");
    std::thread::sleep(Duration::from_millis(300));
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let Some(Msg::DiskSeen(seen)) = next(&mut inbox, Duration::from_secs(5)) else { panic!("the watch tells the new note") };
    assert_eq!(seen.notes.0, 1);
    sources.sync(&[], &mut Record::default());
    let _ = std::fs::remove_dir_all(&root);
}

// SUB-3: the source of the tree scans at its interval, and tells a result only when it is
// different from the last one that it told.
#[test]
fn the_tree_source_tells_a_change_and_is_quiet_without_one() {
    use crate::docs::tree::{Scan, Want};
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-sources-tree-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let scan = Scan { root: root.clone(), want: Want::Under { under: root.clone(), text: false }, notes: None, named: Vec::new() };
    let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
    let watched: Watched<Scan> = Arc::new(Mutex::new(Some(scan)));
    let theirs = Arc::clone(&watched);
    std::thread::spawn(move || crate::runtime::tree_watch::watch_tree(Duration::from_millis(100), theirs, sink, &ToldTree::default(), crate::runtime::tree_watcher::Backend::system()));
    let Some(Msg::TreeScanned(first)) = next(&mut inbox, Duration::from_secs(5)) else { panic!("the first scan tells what is there") };
    assert_eq!(first.files, vec![std::path::PathBuf::from("docs/a.md")]);
    assert!(next(&mut inbox, Duration::from_millis(600)).is_none(), "nothing changed: no message");
    std::fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    let Some(Msg::TreeScanned(second)) = next(&mut inbox, Duration::from_secs(5)) else { panic!("a new file is a change") };
    assert_eq!(second.files.len(), 2);
    *watched.lock().unwrap() = None;
    std::fs::write(root.join("docs/c.md"), "# C\n").unwrap();
    assert!(next(&mut inbox, Duration::from_millis(600)).is_none(), "the subscription is gone: its source is quiet");
    let _ = std::fs::remove_dir_all(&root);
}

// SUB-3, TICKET-1: a scan that the core asked for and the source of the tree tell one sequence.
// The source tells one file; a file comes, and a scan of the core tells two; the file goes: the
// source tells one file again, because it compares the tree with the last fact that the core
// got, also from a scan of the core.
#[test]
fn a_scan_of_the_core_and_the_source_of_the_tree_tell_one_sequence() {
    use crate::docs::tree::{Scan, Want};
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-sources-tree-sequence-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let scan = Scan { root: root.clone(), want: Want::Under { under: root.clone(), text: false }, notes: None, named: Vec::new() };
    let files = |msg: Option<Msg>| if let Some(Msg::TreeScanned(found)) = msg { Some(found.files.len()) } else { None };
    let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut sources = Sources::new(sink);
    // The scans of the source are two seconds apart: the steps below fit between two of them.
    sources.tree_every = Duration::from_secs(2);
    sources.sync(&[Sub::Tree(scan.clone())], &mut Record::default());
    assert_eq!(files(next(&mut inbox, Duration::from_secs(10))), Some(1), "the first scan of the source");
    std::fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    sources.scan_now(scan);
    assert_eq!(files(next(&mut inbox, Duration::from_millis(1500))), Some(2), "the scan of the core");
    std::fs::remove_file(root.join("docs/b.md")).unwrap();
    // The watch of the folder can tell the new file before the scan of the core: that scan then
    // tells two files once more, and the fact that the file is gone comes after it.
    let end = std::time::Instant::now() + Duration::from_secs(10);
    let mut told = None;
    while told != Some(1) && std::time::Instant::now() < end {
        told = files(next(&mut inbox, Duration::from_secs(1))).or(told);
    }
    sources.sync(&[], &mut Record::default());
    let _ = std::fs::remove_dir_all(&root);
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
    subs.sync(&[Sub::Pty(1)], &mut record);
    subs.sync(&[Sub::Pty(1), Sub::Pty(2)], &mut record);
    subs.sync(&[Sub::Pty(1), Sub::Pty(2)], &mut record);
    subs.sync(&[Sub::Pty(2)], &mut record);
    subs.sync(&[Sub::Pty(2), Sub::Procs(Vec::new())], &mut record);
    subs.sync(&[], &mut record);
    assert_eq!(record.0, ["start 1", "start 2", "stop 1", "stop 2"]);
}

// COMMAND-2, FAIL-1 (R2C-20): a look that the core asked for runs under the guard of the
// commands: a panic in it comes to the core as the failure of the look.
#[test]
fn a_look_of_the_core_that_panics_tells_its_failure() {
    fn panics(_: &Look) -> Seen {
        panic!("a defect in a look");
    }
    let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut sources = Sources::new(sink);
    sources.look = panics;
    sources.look_now(Look::default());
    let told = next(&mut inbox, Duration::from_secs(5));
    assert!(matches!(&told, Some(Msg::CommandFailed { command, error }) if command == "LookAtDisk" && error.contains("a defect in a look")), "{told:?}");
}

/// The messages of a source within `wait`.
fn all(inbox: &mut tokio::sync::mpsc::UnboundedReceiver<Msg>, wait: Duration) -> Vec<Msg> {
    let end = std::time::Instant::now() + wait;
    let mut out = Vec::new();
    while std::time::Instant::now() < end {
        match inbox.try_recv() {
            Ok(msg) => out.push(msg),
            Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    out
}

// WRITE-16 (S75-1): a folder that changes all the time gives a few looks a second, not one for
// each change.
#[test]
fn a_busy_folder_gives_few_looks() {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-sources-busy-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut sources = Sources::new(sink);
    sources.disk_every = Duration::from_secs(60);
    sources.sync(&[Sub::Disk(look(&root))], &mut Record::default());
    assert!(matches!(next(&mut inbox, Duration::from_secs(5)), Some(Msg::DiskSeen(_))));
    let dir = root.join("docs");
    let busy = std::thread::spawn(move || (0..100).for_each(|n| {
        std::fs::write(dir.join(format!("{n}.md")), "x").unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }));
    let seen = all(&mut inbox, Duration::from_secs(3)).into_iter().filter(|m| matches!(m, Msg::DiskSeen(_))).count();
    busy.join().unwrap();
    sources.sync(&[], &mut Record::default());
    assert!((1..=6).contains(&seen), "{seen} looks for 100 changes in 2 s");
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-16 (S75-6, M9): the folder of an open document outside the notes folder, and the folder of
// the file that a linked open document names, are watched.
#[test]
fn the_folder_of_the_open_document_is_watched() {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-sources-open-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    for folder in ["docs", "away", "real"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    std::fs::write(root.join("away/plan.md"), "# Plan\n").unwrap();
    std::fs::write(root.join("real/target.md"), "# Target\n").unwrap();
    std::os::unix::fs::symlink(root.join("real/target.md"), root.join("away/link.md")).unwrap();
    for (open, changed) in [("away/plan.md", "away/plan.md"), ("away/link.md", "real/target.md")] {
        let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
        let mut sources = Sources::new(sink);
        sources.disk_every = Duration::from_secs(60);
        let look = Look { open: Some(root.join(open)), ..look(&root) };
        sources.sync(&[Sub::Disk(look)], &mut Record::default());
        assert!(matches!(next(&mut inbox, Duration::from_secs(5)), Some(Msg::DiskSeen(_))));
        std::thread::sleep(Duration::from_millis(300));
        std::fs::write(root.join(changed), "# Changed and longer\n").unwrap();
        assert!(matches!(next(&mut inbox, Duration::from_secs(5)), Some(Msg::DiskSeen(_))), "{open}: the change comes at once");
        sources.sync(&[], &mut Record::default());
    }
    let _ = std::fs::remove_dir_all(&root);
}

// FAIL-1 (S75-7): a watch that does not start is told to the core once; the look goes on.
#[test]
fn a_watch_that_does_not_start_is_told() {
    use std::os::unix::fs::PermissionsExt;
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-sources-refused-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::set_permissions(root.join("docs"), std::fs::Permissions::from_mode(0o000)).unwrap();
    let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut sources = Sources::new(sink);
    sources.sync(&[Sub::Disk(look(&root))], &mut Record::default());
    let told = all(&mut inbox, Duration::from_millis(2500));
    sources.sync(&[], &mut Record::default());
    std::fs::set_permissions(root.join("docs"), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(told.iter().filter(|m| matches!(m, Msg::WatchFailed(_))).count(), 1, "{told:?}");
    let _ = std::fs::remove_dir_all(&root);
}
