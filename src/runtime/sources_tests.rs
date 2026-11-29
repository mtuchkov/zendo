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
    sources.sync(&[Sub::Disk(look(&root))]);
    assert!(matches!(next(&mut inbox, Duration::from_secs(5)), Some(Msg::DiskSeen(_))), "the first look tells what is there");
    assert!(next(&mut inbox, Duration::from_millis(2500)).is_none(), "nothing changed: no message");
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let Some(Msg::DiskSeen(seen)) = next(&mut inbox, Duration::from_secs(5)) else { panic!("a new note is a change") };
    assert_eq!(seen.notes.0, 1);
    // The subscription stays with the same look: the source is not started again, and is quiet.
    sources.sync(&[Sub::Disk(look(&root))]);
    assert!(next(&mut inbox, Duration::from_millis(2500)).is_none());
    sources.sync(&[]);
    std::fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    assert!(next(&mut inbox, Duration::from_millis(2500)).is_none(), "the subscription is gone: its source is quiet");
    let _ = std::fs::remove_dir_all(&root);
}
