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
    let root = std::env::temp_dir().join(format!("zendo-sources-disk-{}", std::process::id()));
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

// SUB-3: the source of the tree scans at its interval, and tells a result only when it is
// different from the last one that it told.
#[test]
fn the_tree_source_tells_a_change_and_is_quiet_without_one() {
    use crate::docs::tree::{Scan, Want};
    let root = std::env::temp_dir().join(format!("zendo-sources-tree-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let scan = Scan { root: root.clone(), want: Want::Under { under: root.clone(), text: false }, notes: None, named: Vec::new() };
    let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
    let watched: Watched<Scan> = Arc::new(Mutex::new(Some(scan)));
    let theirs = Arc::clone(&watched);
    std::thread::spawn(move || watch_tree_each(Duration::from_millis(100), theirs, sink));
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
