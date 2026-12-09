//! The save of a large document on real files, each test in a folder of its own, with its lock
//! files in a folder of their own beside it.
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::atomic::{backup_of, disk};
use crate::runtime::range_scan::scan;

/// The folder of the files of the test `name`, and the folder of its lock files; an earlier run of
/// the test leaves nothing.
fn dirs(name: &str) -> (PathBuf, PathBuf) {
    let top = crate::test_folder::temp(&format!("zendo-large-save-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("files")).unwrap();
    (top.join("files"), top.join("locks"))
}

/// A text of `lines` lines over several blocks of the index: "line 0", "line 1", ...
fn long_text(lines: usize) -> String {
    (0..lines).map(|n| format!("line {n}\n")).collect()
}

/// The base of a save of `path`: its scan as it is now.
fn base_of(path: &Path) -> Check {
    let scan = scan(path, None, &[]).unwrap().scan;
    Check { stamp: scan.stamp, block: scan.index.block(), first: 0, sums: scan.sums }
}

/// The names of the files in `folder`.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// The edits of the tests: line 1 is new, line 20,000 goes, and a line comes at the end.
fn some_edits(lines: usize) -> (Edits, Vec<String>) {
    let mut edits = Edits::new(lines);
    let mut list: Vec<String> = (0..lines).map(|n| format!("line {n}")).collect();
    for (range, with) in [(1..2, vec!["changed".to_string()]), (20_000..20_001, Vec::new()), (lines - 1..lines - 1, vec!["new".to_string()])] {
        assert!(edits.replace(range.clone(), with.clone()));
        list.splice(range, with);
    }
    (edits, list)
}

// A6b (user, 2026-12-09): the save of a large document reads the whole file under its lock,
// applies the edits and writes it in place (WRITE-8): the file holds the edited text, keeps its
// identity, and no backup stays.
#[test]
fn a_save_writes_the_edited_text_in_place() {
    let (folder, locks) = dirs("written");
    let path = folder.join("big.md");
    fs::write(&path, long_text(50_000)).unwrap();
    let base = base_of(&path);
    assert!(base.sums.len() > 3, "the file has several blocks");
    let inode = fs::metadata(&path).unwrap().ino();
    let (edits, list) = some_edits(50_000);
    assert!(matches!(save(&locks, &path, &base, &edits).unwrap(), Saved::Written));
    assert_eq!(fs::read_to_string(&path).unwrap(), list.join("\n") + "\n");
    assert_eq!(fs::metadata(&path).unwrap().ino(), inode, "the file keeps its identity");
    assert_eq!(names(&folder), ["big.md"], "no backup stays");
}

// A6b (user, 2026-12-09), WRITE-10: a file that is not the file that the windows indexed is not
// written over: a byte changed in a block that no window holds, a file that grew, a file that is
// gone. The save answers a conflict, and the file stays as it is.
#[test]
fn a_file_changed_on_disk_is_a_conflict() {
    let (folder, locks) = dirs("changed");
    let path = folder.join("big.md");
    let text = long_text(50_000);
    fs::write(&path, &text).unwrap();
    let base = base_of(&path);
    let (edits, _) = some_edits(50_000);
    let other = text.replacen("line 30000\n", "line 30001\n", 1);
    assert_eq!(other.len(), text.len());
    let grown = text.clone() + "more\n";
    for changed in [other, grown] {
        fs::write(&path, &changed).unwrap();
        assert!(matches!(save(&locks, &path, &base, &edits).unwrap(), Saved::Changed));
        assert_eq!(fs::read_to_string(&path).unwrap(), changed, "the file stays as it is");
        assert_eq!(names(&folder), ["big.md"]);
    }
    fs::remove_file(&path).unwrap();
    assert!(matches!(save(&locks, &path, &base, &edits).unwrap(), Saved::Changed));
    assert!(names(&folder).is_empty(), "no file comes");
}

// A6b (user, 2026-12-09), FAIL-5: a large file that is not UTF-8 text keeps its bytes.
#[test]
fn a_file_that_is_not_utf8_is_not_written_over() {
    let (folder, locks) = dirs("not-utf8");
    let path = folder.join("big.md");
    let bytes = [long_text(10).as_bytes(), b"caf\xe9\n"].concat();
    fs::write(&path, &bytes).unwrap();
    let mut edits = Edits::new(11);
    edits.replace(0..1, vec!["new".to_string()]);
    let error = save(&locks, &path, &base_of(&path), &edits).unwrap_err().to_string();
    assert!(error.contains("not UTF-8"), "{error}");
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

// A6b (user, 2026-12-09), WRITE-26: a backup `name~~` that waits stops the save before the file is
// read; neither file changes.
#[test]
fn a_backup_that_waits_stops_the_save() {
    let (folder, locks) = dirs("waits");
    let path = folder.join("big.md");
    fs::write(&path, long_text(10)).unwrap();
    let base = base_of(&path);
    fs::write(backup_of(&path), "theirs").unwrap();
    let mut edits = Edits::new(10);
    edits.replace(0..1, Vec::new());
    assert!(matches!(save(&locks, &path, &base, &edits).unwrap(), Saved::Waits(msg) if matches!(*msg, Msg::Backup { .. })));
    assert_eq!(fs::read_to_string(&path).unwrap(), long_text(10));
    assert_eq!(fs::read_to_string(backup_of(&path)).unwrap(), "theirs");
}

/// A disk whose writes of the file put half of the content and then fail, `times` times.
fn stops_halfway(times: usize) -> impl Fn(Step) -> io::Result<()> {
    let left = AtomicUsize::new(times);
    move |step: Step| match step {
        Step::Put(path, content) if left.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |left| left.checked_sub(1)).is_ok() => {
            disk(Step::Put(path, &content[..content.len() / 2]))?;
            Err(io::Error::other("the disk is full"))
        }
        step => disk(step),
    }
}

// A6b (user, 2026-12-09), WRITE-6, FAIL-2, FAIL-7: a save that stops halfway leaves the file whole:
// the old text in place and no backup; when the restore stops too, the backup holds the old text.
#[test]
fn a_save_stopped_halfway_leaves_the_file_or_its_backup_whole() {
    let (folder, locks) = dirs("halfway");
    let path = folder.join("big.md");
    let text = long_text(50_000);
    fs::write(&path, &text).unwrap();
    let (edits, _) = some_edits(50_000);
    assert!(save_with(&locks, &path, &base_of(&path), &edits, &stops_halfway(1)).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), text, "the old text is in place");
    assert_eq!(names(&folder), ["big.md"], "no backup stays");
    let error = save_with(&locks, &path, &base_of(&path), &edits, &stops_halfway(2)).unwrap_err().to_string();
    assert!(error.contains("half written"), "{error}");
    assert_eq!(fs::read_to_string(backup_of(&path)).unwrap(), text, "the backup holds the old text");
}
