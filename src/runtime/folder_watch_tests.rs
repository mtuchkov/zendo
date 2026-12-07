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
