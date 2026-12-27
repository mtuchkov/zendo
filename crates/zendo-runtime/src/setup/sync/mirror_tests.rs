//! The copy of the notes into the stage, each test with its folders in a folder of its own.
use super::{Duration, Path, PathBuf, SystemTime, fs, mirror};
use crate::atomic;
use std::fs as std_fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use zendo_test_support::test_folder;

/// The folder of the notes, the stage and the lock files of the test `name`; an earlier run
/// leaves nothing.
fn folders(name: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let base = test_folder::temp(&format!("zendo-sync-mirror-{name}"));
    let _ = std_fs::remove_dir_all(&base);
    let (real, stage, locks) = (base.join("notes"), base.join("stage"), base.join("locks"));
    fs::create_dir_all(&real).unwrap();
    fs::create_dir_all(&stage).unwrap();
    (base, real, stage, locks)
}

fn old(path: &Path) {
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(60))
        .unwrap();
}

// NOTESREP-2, WRITE-24: the stage gets each note and link of the folder, in new folders too, and
// loses what the folder does not have; a backup `name~~` of zendo is not copied, and the copy of
// a backup in the stage stays; `.git` and a repository inside are not copied.
#[test]
fn the_stage_gets_the_notes_as_they_are() {
    let (base, real, stage, locks) = folders("as-they-are");
    fs::create_dir_all(real.join("deep/er")).unwrap();
    fs::write(real.join("deep/er/n.md"), "n").unwrap();
    fs::write(real.join("x.md~~"), "backup").unwrap();
    symlink("deep/er/n.md", real.join("link.md")).unwrap();
    fs::create_dir_all(real.join("inner/.git")).unwrap();
    fs::write(real.join("inner/i.md"), "i").unwrap();
    fs::create_dir_all(stage.join("went")).unwrap();
    fs::write(stage.join("went/w.md"), "w").unwrap();
    fs::write(stage.join("old.md~~"), "a committed backup").unwrap();
    mirror(&real, &stage, &locks).unwrap();
    assert_eq!(fs::read_to_string(stage.join("deep/er/n.md")).unwrap(), "n");
    assert_eq!(
        fs::read_link(stage.join("link.md")).unwrap(),
        Path::new("deep/er/n.md")
    );
    assert!(
        !stage.join("x.md~~").exists()
            && !stage.join("went").exists()
            && !stage.join("inner").exists()
    );
    assert_eq!(
        fs::read_to_string(stage.join("old.md~~")).unwrap(),
        "a committed backup"
    );
    let _ = fs::remove_dir_all(&base);
}

// NOTESREP-2: a note keeps its copy while it does not change, and a change of the same size is
// copied: an old note gives its time to the copy, and a note of just now gives none, so that the
// next copy reads it again, and git takes the copy as changed (B4B-73).
#[test]
fn a_changed_note_is_copied_again() {
    let (base, real, stage, locks) = folders("again");
    let note = real.join("n.md");
    fs::write(&note, "one").unwrap();
    old(&note);
    mirror(&real, &stage, &locks).unwrap();
    let copy = stage.join("n.md");
    assert_eq!(
        fs::metadata(&copy).unwrap().modified().unwrap(),
        fs::metadata(&note).unwrap().modified().unwrap()
    );
    fs::write(&note, "new").unwrap();
    mirror(&real, &stage, &locks).unwrap();
    assert_eq!(fs::read_to_string(&copy).unwrap(), "new");
    assert!(
        fs::metadata(&copy).unwrap().modified().unwrap() > SystemTime::now(),
        "a note of just now"
    );
    let _ = fs::remove_dir_all(&base);
}

// FAIL-1: a note that only its owner may read gives a copy that the next copy can write.
#[test]
fn a_read_only_note_is_copied_twice() {
    let (base, real, stage, locks) = folders("read-only");
    let note = real.join("n.md");
    fs::write(&note, "one").unwrap();
    fs::set_permissions(&note, fs::Permissions::from_mode(0o400)).unwrap();
    mirror(&real, &stage, &locks).unwrap();
    fs::set_permissions(&note, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(&note, "two!").unwrap();
    mirror(&real, &stage, &locks).unwrap();
    assert_eq!(fs::read_to_string(stage.join("n.md")).unwrap(), "two!");
    let _ = fs::remove_dir_all(&base);
}

// WRITE-17: a note that a write holds longer than the tries of its lock keeps its old copy.
#[test]
fn a_held_note_waits_for_the_next_copy() {
    let (base, real, stage, locks) = folders("held");
    let note = real.join("n.md");
    fs::write(&note, "one").unwrap();
    mirror(&real, &stage, &locks).unwrap();
    fs::write(&note, "two").unwrap();
    let held = atomic::lock(&locks, &note).unwrap();
    mirror(&real, &stage, &locks).unwrap();
    assert_eq!(fs::read_to_string(stage.join("n.md")).unwrap(), "one");
    drop(held);
    mirror(&real, &stage, &locks).unwrap();
    assert_eq!(fs::read_to_string(stage.join("n.md")).unwrap(), "two");
    let _ = fs::remove_dir_all(&base);
}

// WRITE-23, FAIL-2 (B4B-33): a write that a crash stopped left the note half written and its
// backup `name~~` beside it. The stage keeps the copy that it has until the user chooses a version.
#[test]
fn a_note_whose_backup_waits_keeps_its_copy() {
    let (base, real, stage, locks) = folders("backup-waits");
    let note = real.join("n.md");
    fs::write(&note, "a whole note").unwrap();
    mirror(&real, &stage, &locks).unwrap();
    fs::write(real.join("n.md~~"), "a whole note").unwrap();
    fs::write(&note, "a who").unwrap();
    mirror(&real, &stage, &locks).unwrap();
    assert_eq!(
        fs::read_to_string(stage.join("n.md")).unwrap(),
        "a whole note"
    );
    let _ = fs::remove_dir_all(&base);
}

// WRITE-40: a `name~~` beside a note that is a link to no file is no backup: the note
// syncs, also when the user edits it only outside zendo.
#[test]
fn a_note_whose_backup_links_to_no_file_syncs() {
    let (base, real, stage, locks) = folders("backup-link-to-no-file");
    let note = real.join("n.md");
    fs::write(&note, "a note").unwrap();
    symlink(real.join("gone"), real.join("n.md~~")).unwrap();
    mirror(&real, &stage, &locks).unwrap();
    assert_eq!(
        fs::read_to_string(stage.join("n.md")).unwrap(),
        "a note",
        "the note syncs"
    );
    let _ = fs::remove_dir_all(&base);
}
