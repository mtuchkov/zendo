//! The watch of the folders of the documents, on real folders, each test in a folder of its own.
use super::*;
use std::time::Duration;

fn folder(name: &str) -> PathBuf {
    let dir = crate::runtime::test_folder::temp(&format!("zendo-folder-watch-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The watch must have started before a test changes the folder.
fn watching(dir: &Path) -> FolderWatch {
    let mut watch = FolderWatch::default();
    watch.follow(&[dir.to_path_buf()]);
    assert!(watch.is_on(), "the watch of the folder starts");
    watch
}

// WRITE-16: a file that another program replaces by a rename is a change that the watch of its
// folder sees at once.
#[test]
fn a_rename_that_replaces_a_file_wakes_the_look() {
    let dir = folder("rename");
    std::fs::write(dir.join("a.md"), "one\n").unwrap();
    std::fs::write(dir.join("new"), "two\n").unwrap();
    let mut watch = watching(&dir);
    std::fs::rename(dir.join("new"), dir.join("a.md")).unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the rename woke the look");
    assert!(!watch.wait(Duration::from_millis(300)), "one change wakes it once");
}

// WRITE-24: the backup of zendo and a hidden file of a write are no change of the folder.
#[test]
fn a_backup_wakes_nothing() {
    let dir = folder("backup");
    std::fs::write(dir.join("a.md"), "one\n").unwrap();
    let mut watch = watching(&dir);
    std::fs::write(dir.join("a.md~~"), "one\n").unwrap();
    std::fs::write(dir.join(".a.md.zendo-1-1.tmp"), "one\n").unwrap();
    std::fs::remove_file(dir.join("a.md~~")).unwrap();
    assert!(!watch.wait(Duration::from_millis(500)));
}

// WRITE-25: with no folder that can be watched, the look keeps its interval.
#[test]
fn with_no_watch_the_look_keeps_its_interval() {
    let dir = folder("none");
    let mut watch = FolderWatch::default();
    watch.follow(&[dir.join("not there")]);
    let start = std::time::Instant::now();
    assert!(!watch.wait(Duration::from_millis(200)));
    assert!(start.elapsed() >= Duration::from_millis(200), "the poll waits its interval");
}

/// Writes the file `path` each `every` for `long`, in a thread of its own.
fn writes(path: PathBuf, every: Duration, long: Duration) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let end = std::time::Instant::now() + long;
        while std::time::Instant::now() < end {
            std::fs::write(&path, "x").unwrap();
            std::thread::sleep(every);
        }
    })
}

// WRITE-16 (S75-1): a burst of changes wakes the look once, when the folder is quiet; a folder
// that changes all the time wakes it at most about once a second.
#[test]
fn a_burst_wakes_the_look_once_when_it_ends() {
    let dir = folder("burst");
    let mut watch = watching(&dir);
    let start = std::time::Instant::now();
    let burst = writes(dir.join("a.md"), Duration::from_millis(20), Duration::from_millis(400));
    assert!(watch.wait(Duration::from_secs(5)));
    assert!(start.elapsed() >= Duration::from_millis(400), "the look waits for the end of the burst: {:?}", start.elapsed());
    burst.join().unwrap();
    assert!(!watch.wait(Duration::from_millis(300)), "one burst, one wake");
    let start = std::time::Instant::now();
    let busy = writes(dir.join("b.md"), Duration::from_millis(20), Duration::from_secs(3));
    assert!(watch.wait(Duration::from_secs(5)));
    let took = start.elapsed();
    busy.join().unwrap();
    assert!(took >= Duration::from_millis(800) && took < Duration::from_millis(2000), "a busy folder wakes the look within its cap: {took:?}");
}

// WRITE-16 (S75-2): a folder that was not there when the watch started is watched when it comes;
// a folder that was removed and made again is watched again.
#[test]
fn a_folder_that_comes_later_is_watched() {
    let dir = folder("later");
    let notes = dir.join("notes");
    let mut watch = FolderWatch::default();
    let both = [dir.clone(), notes.clone()];
    watch.follow(&both);
    std::fs::create_dir_all(&notes).unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the folder beside it is watched");
    watch.follow(&both);
    std::fs::write(notes.join("a.md"), "one\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the new folder is watched");
    watch.follow(std::slice::from_ref(&notes));
    std::fs::remove_dir_all(&notes).unwrap();
    watch.wait(Duration::from_millis(500));
    std::fs::create_dir_all(&notes).unwrap();
    watch.follow(std::slice::from_ref(&notes));
    std::fs::write(notes.join("b.md"), "two\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)), "the folder made again is watched again");
}

// WRITE-16 (S75-3): a hidden document is watched; only the temporary file of a write of zendo and
// its backup wake nothing.
#[test]
fn a_hidden_document_wakes_the_look() {
    let dir = folder("hidden");
    let mut watch = watching(&dir);
    std::fs::write(dir.join(".env"), "A=1\n").unwrap();
    assert!(watch.wait(Duration::from_secs(5)));
}

// WRITE-11 (S75-5): a write in place that takes long, with pauses shorter than the quiet time,
// wakes the look after it ends: the look reads no file halfway.
#[test]
fn a_slow_write_wakes_the_look_after_it_ends() {
    use std::io::Write;
    let dir = folder("slow");
    std::fs::write(dir.join("a.md"), "one\n").unwrap();
    let mut watch = watching(&dir);
    let writer = std::thread::spawn({
        let path = dir.join("a.md");
        move || {
            let mut file = std::fs::OpenOptions::new().write(true).truncate(true).open(&path).unwrap();
            for part in ["half ", "and ", "whole\n"] {
                std::thread::sleep(Duration::from_millis(60));
                file.write_all(part.as_bytes()).unwrap();
            }
            std::thread::sleep(Duration::from_millis(60));
            drop(file);
            std::time::Instant::now()
        }
    });
    assert!(watch.wait(Duration::from_secs(5)));
    let woke = std::time::Instant::now();
    let closed = writer.join().unwrap();
    assert!(woke >= closed, "the look waits for the end of the write");
}

// WRITE-16 (S75-6, M3): a read wakes nothing.
#[test]
fn a_read_wakes_nothing() {
    let dir = folder("read");
    std::fs::write(dir.join("a.md"), "one\n").unwrap();
    let mut watch = watching(&dir);
    assert_eq!(std::fs::read_to_string(dir.join("a.md")).unwrap(), "one\n");
    assert!(!watch.wait(Duration::from_millis(400)));
}

// WRITE-16, MSG-7 (S75-6, M5): a watcher that lost events, or that names no path, may have seen
// a change: it counts; a read and the backup of zendo do not.
#[test]
fn lost_events_count_as_a_change() {
    use notify::event::{AccessKind, AccessMode, Flag, ModifyKind};
    use notify::{Event, EventKind};
    let at = |name: &str| PathBuf::from("/d").join(name);
    assert!(changes(Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan))));
    assert!(changes(Ok(Event::new(EventKind::Modify(ModifyKind::Any)))));
    assert!(changes(Err(notify::Error::generic("the queue is full"))));
    assert!(changes(Ok(Event::new(EventKind::Access(AccessKind::Close(AccessMode::Write))).add_path(at("a.md")))), "the end of a write");
    assert!(!changes(Ok(Event::new(EventKind::Access(AccessKind::Read)).add_path(at("a.md")))));
    assert!(!changes(Ok(Event::new(EventKind::Modify(ModifyKind::Any)).add_path(at("a.md~~")))));
    assert!(!changes(Ok(Event::new(EventKind::Modify(ModifyKind::Any)).add_path(at(".a.md.zendo-1-2.tmp")))));
}

// FAIL-1 (S75-7): a folder that is there and cannot be watched gives its reason once.
#[test]
fn a_watch_that_does_not_start_is_told_once() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("refused");
    let shut = dir.join("shut");
    std::fs::create_dir_all(&shut).unwrap();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).unwrap();
    let mut watch = FolderWatch::default();
    watch.follow(std::slice::from_ref(&shut));
    let told = watch.failure();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(told.is_some_and(|why| !why.is_empty()), "the reason");
    watch.follow(std::slice::from_ref(&shut));
    assert!(watch.failure().is_none(), "once");
}
