//! The writes of a file of the user, each test in a folder of its own.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::{fs, thread};

use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{Put, SafeFile, hash, write_synced};
use crate::tea_demo::runtime::disk::{Disk, Taken, Written};
use crate::tea_demo::runtime::test_folder;
use std::sync::mpsc;

/// A clean folder for one test: what an interrupted run left goes first.
fn folder(name: &str) -> PathBuf {
    test_folder::folder(&format!("safe-file-{name}"))
}

#[test]
fn a_write_leaves_no_backup() {
    // WRITE-8
    let dir = folder("backup");
    let disk = SafeFile::new(dir.join("state.toml"));
    assert_eq!(disk.write("one", None).unwrap(), Written::Done(hash("one")));
    assert_eq!(
        disk.write("two", Some(hash("one"))).unwrap(),
        Written::Done(hash("two"))
    );
    assert_eq!(fs::read_to_string(dir.join("state.toml")).unwrap(), "two");
    assert!(!disk.backup().exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_write_keeps_the_permissions() {
    // WRITE-5: the file is written in place.
    let dir = folder("permissions");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    disk.write("one", None).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    disk.write("two", Some(hash("one"))).unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_changed_file_is_not_written() {
    // WRITE-10, WRITE-15, WRITE-19: the file keeps the version from outside, the backup has mine.
    let dir = folder("conflict");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    disk.write("one", None).unwrap();
    fs::write(&path, "outside").unwrap();
    let Written::Conflict(outside) = disk.write("mine", Some(hash("one"))).unwrap() else {
        panic!("no conflict")
    };
    assert_eq!(
        (outside.text.as_str(), outside.hash),
        ("outside", hash("outside"))
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "outside");
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "mine");
    let stored = disk.read().unwrap();
    assert_eq!(stored.backup.as_deref(), Some("mine"));

    assert_eq!(
        disk.keep("mine", Some(hash("outside"))).unwrap(),
        Written::Done(hash("mine"))
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "mine");
    assert!(!disk.backup().exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_write_holds_the_lock() {
    // WRITE-17: while a second demo holds the lock, the write waits.
    let dir = folder("lock");
    let held = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("state.toml.lock"))
        .unwrap();
    held.lock().unwrap();
    let path = dir.join("state.toml");
    // The write stops at its first pause between two tries of the lock, until the test lets it go.
    let ((tell, paused), (go, gate)) = (mpsc::channel(), mpsc::channel());
    let writer = thread::spawn(move || {
        super::on_first_pause(tell, gate);
        SafeFile::new(path).write("one", None).unwrap()
    });
    assert_eq!(
        paused.recv_timeout(super::super::test_folder::WITHIN),
        Ok(()),
        "the write did not wait for the lock"
    );
    assert!(!dir.join("state.toml").exists(), "the write waits");
    drop(held);
    drop(go);
    assert_eq!(writer.join().unwrap(), Written::Done(hash("one")));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_conflict_is_settled_on_the_disk() {
    // WRITE-19, TEA-14: take disk gives the file as it is now; keep mine over a file that changed
    // again is a new conflict; a backup that a second demo already dropped is no error.
    let dir = folder("settle");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    disk.write("one", None).unwrap();
    fs::write(&path, "outside").unwrap();
    disk.write("mine", Some(hash("one"))).unwrap();
    fs::write(&path, "third").unwrap();
    let Written::Conflict(third) = disk.keep("mine", Some(hash("outside"))).unwrap() else {
        panic!("keep wrote over a new file")
    };
    assert_eq!(third.text, "third");
    assert_eq!(fs::read_to_string(&path).unwrap(), "third");
    let Taken::Done(taken) = disk.take_disk("mine", Some(hash("third"))).unwrap() else {
        panic!("the file is the one that the user saw")
    };
    assert_eq!(taken.text, "third");
    assert!(!disk.backup().exists());
    assert_eq!(
        disk.keep("mine", Some(hash("third"))).unwrap(),
        Written::Done(hash("mine")),
        "no backup is no error"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_write_leaves_a_backup_that_waits_for_a_choice() {
    // WRITE-26, FAIL-6: a second demo meets the backup of a conflict that the first one shows. It
    // writes nothing, the backup keeps its version, and the failure names the backup.
    let dir = folder("waiting-backup");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    disk.write("one", None).unwrap();
    fs::write(disk.backup(), "theirs").unwrap();
    let error = disk.write("two", Some(hash("one"))).unwrap_err();
    assert_eq!(
        error.to_string(),
        "state.toml: state.toml~ waits for a choice; start the demo again"
    );
    assert!(
        format!("save failed: {error}").chars().count() <= 80,
        "the status row of the smallest screen cuts it"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "one");
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "theirs");

    // The file changed outside too: the text of this demo does not take the place of the backup.
    fs::write(&path, "outside").unwrap();
    assert!(disk.write("two", Some(hash("one"))).is_err());
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "theirs");
    assert_eq!(fs::read_to_string(&path).unwrap(), "outside");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_backup_has_the_permissions_of_the_file() {
    // WRITE-5: the backup of a private file is private too.
    let dir = folder("backup-permissions");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    disk.write("one", None).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(&path, "outside").unwrap();
    assert!(matches!(
        disk.write("mine", Some(hash("one"))).unwrap(),
        Written::Conflict(_)
    ));
    assert_eq!(
        fs::metadata(disk.backup()).unwrap().permissions().mode() & 0o777,
        0o600
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_write_that_fails_leaves_no_backup_of_its_own() {
    // WRITE-3, WRITE-6, FAIL-2: the file cannot be written and keeps its content. The backup of
    // that write goes, so the next write is not refused.
    let dir = folder("failed-write");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    disk.write("one", None).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    let error = disk.write("two", Some(hash("one"))).unwrap_err();
    assert!(
        error.to_string().starts_with("state.toml: "),
        "FAIL-6, the failure names its file: {error}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "one");
    assert!(!disk.backup().exists(), "the failed write left its backup");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(
        disk.write("two", Some(hash("one"))).unwrap(),
        Written::Done(hash("two"))
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_choice_drops_only_the_backup_of_its_own_conflict() {
    // WRITE-26, TEA-15: a second demo settled the conflict and waits with a new one. A choice in
    // the old dialog of this demo leaves that backup.
    let dir = folder("foreign-conflict");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    disk.write("one", None).unwrap();
    fs::write(&path, "outside").unwrap();
    disk.write("mine", Some(hash("one"))).unwrap();
    fs::write(disk.backup(), "theirs").unwrap();
    let error = disk
        .keep("mine", Some(hash("outside")))
        .expect_err("keep mine wrote the file of a conflict that waits");
    assert_eq!(
        error.to_string(),
        "state.toml: state.toml~ is the conflict of another demo; settle that one first"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "outside");
    assert!(matches!(
        disk.take_disk("mine", Some(hash("outside"))).unwrap(),
        Taken::Done(_)
    ));
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "theirs");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_file_that_is_not_text_is_read_and_written_over() {
    // TEA-12, FAIL-5, WRITE-13: the core gets the file with a hash of its bytes, finds it not
    // valid, and the user can write a new state over exactly that file.
    let dir = folder("not-text");
    let path = dir.join("state.toml");
    fs::write(&path, [0xff, 0xfe, 0x00, b'x']).unwrap();
    let disk = SafeFile::new(path.clone());
    let found = disk.read().unwrap().file.expect("the file is there");
    assert!(
        matches!(disk.write("mine", None).unwrap(), Written::Conflict(_)),
        "a base that is not this file"
    );
    assert_eq!(
        fs::read(&path).unwrap(),
        [0xff, 0xfe, 0x00, b'x'],
        "the file keeps its bytes"
    );
    fs::remove_file(disk.backup()).unwrap();
    assert_eq!(
        disk.write("new", Some(found.hash)).unwrap(),
        Written::Done(hash("new"))
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_file_that_a_failed_write_changed_gets_its_content_back() {
    // WRITE-6, FAIL-2, WRITE-5: the old content goes back in place, so the file keeps its
    // permissions; a file that was not there before the write goes again.
    let dir = folder("undo");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    fs::write(&path, "old").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let old = disk.current().unwrap();
    fs::write(&path, "a part of the new").unwrap();
    disk.undo(old.as_ref()).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );

    fs::write(&path, "a part of the first").unwrap();
    disk.undo(None).unwrap();
    assert!(!path.exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn take_disk_takes_only_the_file_that_the_user_saw() {
    // WRITE-19, TEA-14: the file changed after the dialog showed it. Nothing is dropped, and the
    // new file comes back as a new conflict; a file that is gone is a failure, and the backup stays.
    let dir = folder("take-changed");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    disk.write("one", None).unwrap();
    fs::write(&path, "outside").unwrap();
    disk.write("mine", Some(hash("one"))).unwrap();
    fs::write(&path, "third").unwrap();
    let Taken::Changed(third) = disk.take_disk("mine", Some(hash("outside"))).unwrap() else {
        panic!("take disk took a file that the user did not see")
    };
    assert_eq!(third.text, "third");
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "mine");
    fs::remove_file(&path).unwrap();
    assert!(disk.take_disk("mine", Some(hash("third"))).is_err());
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "mine");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_backup_that_is_not_text_goes_with_its_conflict() {
    // TEA-14, WRITE-23: the core gets the backup as text with marks, and names it by that text.
    let dir = folder("backup-not-text");
    let path = dir.join("state.toml");
    let disk = SafeFile::new(path.clone());
    fs::write(&path, "outside").unwrap();
    fs::write(disk.backup(), [0xff, 0xfe, 0x00, b'x']).unwrap();
    let mine = disk.read().unwrap().backup.expect("the backup is there");
    assert!(matches!(
        disk.take_disk(&mine, Some(hash("outside"))).unwrap(),
        Taken::Done(_)
    ));
    assert!(!disk.backup().exists());
    fs::remove_dir_all(dir).unwrap();
}

/// A disk that puts half of the content into `target` and then fails, `times` times.
fn stops_halfway(target: &Path, times: usize) -> Put {
    let (target, left) = (target.to_owned(), AtomicUsize::new(times));
    Box::new(move |path, content, mode| {
        let stops = path == target
            && left
                .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                    left.checked_sub(1)
                })
                .is_ok();
        if !stops {
            return write_synced(path, content, mode);
        }
        write_synced(path, &content[..content.len() / 2], mode)?;
        Err(io::Error::other("the disk is full"))
    })
}

/// The state file with the text "one", on a disk whose writes of `target` stop halfway.
fn file_on_a_full_disk(
    name: &str,
    target: fn(&SafeFile) -> PathBuf,
    times: usize,
) -> (PathBuf, SafeFile) {
    let dir = folder(name);
    let path = dir.join("state.toml");
    SafeFile::new(path.clone()).write("one", None).unwrap();
    let plain = SafeFile::new(path.clone());
    let disk = SafeFile {
        put: stops_halfway(&target(&plain), times),
        path,
    };
    (dir, disk)
}

#[test]
fn a_write_that_stops_halfway_puts_the_old_content_back() {
    // WRITE-6, FAIL-2: the write changed the file and failed. The file has its content again,
    // and the backup of the write is gone, so the next write goes.
    let (dir, disk) = file_on_a_full_disk("halfway-write", |disk| disk.path.clone(), 1);
    assert!(disk.write("two-two", Some(hash("one"))).is_err());
    assert_eq!(fs::read_to_string(&disk.path).unwrap(), "one");
    assert!(!disk.backup().exists());
    assert_eq!(
        disk.write("two", Some(hash("one"))).unwrap(),
        Written::Done(hash("two"))
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_file_that_cannot_be_put_back_keeps_its_backup() {
    // FAIL-7, WRITE-26: the write and the restore both stop. The backup holds the old content
    // for the next start, and no write goes over it.
    let (dir, disk) = file_on_a_full_disk("halfway-restore", |disk| disk.path.clone(), 2);
    assert!(disk.write("two-two", Some(hash("one"))).is_err());
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "one");
    assert!(
        disk.write("two", Some(hash("one"))).is_err(),
        "a write went while the backup waits"
    );
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "one");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_backup_that_stops_halfway_goes() {
    // WRITE-8, WRITE-26: a part of a backup is no version. The file is not touched, and the next
    // write is not refused.
    let (dir, disk) = file_on_a_full_disk("halfway-backup", SafeFile::backup, 1);
    assert!(disk.write("two", Some(hash("one"))).is_err());
    assert_eq!(fs::read_to_string(&disk.path).unwrap(), "one");
    assert!(!disk.backup().exists());
    assert_eq!(
        disk.write("two", Some(hash("one"))).unwrap(),
        Written::Done(hash("two"))
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn keep_mine_that_stops_halfway_leaves_the_conflict_as_it_was() {
    // FAIL-2, WRITE-6, WRITE-19: the version from outside is in the file again, the version of
    // the demo is in the backup, and the user chooses again.
    let (dir, disk) = file_on_a_full_disk("halfway-keep", |disk| disk.path.clone(), 1);
    fs::write(&disk.path, "outside").unwrap();
    fs::write(disk.backup(), "mine-mine").unwrap();
    assert!(disk.keep("mine-mine", Some(hash("outside"))).is_err());
    assert_eq!(fs::read_to_string(&disk.path).unwrap(), "outside");
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "mine-mine");
    assert_eq!(
        disk.keep("mine-mine", Some(hash("outside"))).unwrap(),
        Written::Done(hash("mine-mine"))
    );
    assert!(!disk.backup().exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn keep_mine_makes_its_backup_again_when_a_second_demo_dropped_it() {
    // FAIL-7: the write of the choice has a whole version beside it also then; here the write
    // and its restore stop, and the backup holds the version of the demo for the next start.
    let (dir, disk) = file_on_a_full_disk("keep-no-backup", |disk| disk.path.clone(), 2);
    assert!(disk.keep("mine-mine", Some(hash("one"))).is_err());
    assert_eq!(fs::read_to_string(disk.backup()).unwrap(), "mine-mine");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_backup_that_cannot_be_read_is_named_in_each_failure() {
    // FAIL-6, WRITE-26: a folder in the place of the backup cannot be read. The read and the
    // write fail with the name of the backup and its reason, and the write changes nothing.
    let dir = folder("backup-not-readable");
    let path = dir.join("state.toml");
    fs::write(&path, "old").unwrap();
    fs::create_dir(dir.join("state.toml~")).unwrap();
    let file = SafeFile::new(path.clone());
    let read = file.read().unwrap_err().to_string();
    assert!(read.starts_with("state.toml: state.toml~: "), "{read}");
    let write = file
        .write("new", Some(hash("old")))
        .unwrap_err()
        .to_string();
    assert!(
        write.starts_with("state.toml: state.toml~: ") && !write.contains("waits for a choice"),
        "{write}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    fs::remove_dir_all(dir).unwrap();
}
