//! The write in place on real files, each test in a folder of its own, with its lock files in a
//! folder of their own beside it.
use super::{Path, PathBuf, Permissions, Step, backup_of, disk, fs, in_place, io, is_backup};
use crate::atomic;
use crate::atomic::lock;
use rustix::process;
use rustix::process::Gid;
use std::os::unix::fs as unix_fs;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::PermissionsExt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use zendo_test_support::test_folder;

/// The folder of the files of the test `name`, and the folder of its lock files; an earlier run
/// of the test leaves nothing.
fn dirs(name: &str) -> (PathBuf, PathBuf) {
    let top = test_folder::temp(&format!("zendo-in-place-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("files")).unwrap();
    (top.join("files"), top.join("locks"))
}

/// The names of the files in `d`.
fn names(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(d)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// The text of `path`.
fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

/// The path of a step.
fn path_of<'a>(step: &Step<'a>) -> &'a Path {
    match step {
        Step::Backup(path, _) | Step::Put(path, _) | Step::Folder(path) | Step::Link(path, _) => {
            path
        }
    }
}

/// A disk whose writes of `target` put half of the content and then fail, `times` times.
fn stops_halfway(target: &Path, times: usize) -> impl Fn(Step) -> io::Result<()> {
    let (target, left) = (target.to_owned(), AtomicUsize::new(times));
    move |step: Step| {
        let stops = !matches!(step, Step::Folder(_)) && path_of(&step) == target && take_one(&left);
        match step {
            Step::Backup(path, content) if stops => {
                disk(Step::Backup(path, &content[..content.len() / 2]))?
            }
            Step::Put(path, content) if stops => {
                disk(Step::Put(path, &content[..content.len() / 2]))?
            }
            step => return disk(step),
        }
        Err(io::Error::other("the disk is full"))
    }
}

/// `path` with "one", and a write of "two-two" over it on a disk whose writes of `target` stop
/// halfway `times` times.
fn write_on_a_full_disk(locks: &Path, path: &Path, target: &Path, times: usize) -> io::Result<()> {
    fs::write(path, "one").unwrap();
    let locked = lock(locks, path).unwrap();
    let old = locked.read().unwrap();
    locked.write_with(old.as_deref(), b"two-two", &stops_halfway(target, times))
}

#[test]
fn a_write_keeps_the_identity_of_the_file() {
    // WRITE-5, WRITE-8: the file is written in place: a second hard link shows the new content,
    // the permissions stay, and no backup stays.
    let (d, locks) = dirs("identity");
    let (file, link) = (d.join("note.md"), d.join("link.md"));
    fs::write(&file, "old\n").unwrap();
    fs::set_permissions(&file, Permissions::from_mode(0o600)).unwrap();
    fs::hard_link(&file, &link).unwrap();
    in_place(&locks, &file, "new\n").unwrap();
    assert_eq!(
        read(&link),
        "new\n",
        "the second link shows the new content"
    );
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(names(&d), ["link.md", "note.md"], "no backup stays");
    in_place(&locks, &d.join("new.md"), "first\n").unwrap();
    assert_eq!(
        read(&d.join("new.md")),
        "first\n",
        "a new file takes the write"
    );
}

#[test]
fn the_backup_has_the_permissions_of_the_file() {
    // WRITE-5, WRITE-8: while the file changes, its backup holds the old content, with the
    // permissions of the file: none for others. The backup is private from its first byte, before
    // it takes them (S71-16, m5).
    let (d, locks) = dirs("backup-mode");
    let file = d.join("secret.md");
    fs::write(&file, "old").unwrap();
    fs::set_permissions(&file, Permissions::from_mode(0o640)).unwrap();
    let (seen, made) = (Mutex::new(None), Mutex::new(None));
    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let look = |step: Step| {
        let backup = backup_of(&file);
        let at_put = matches!(step, Step::Put(..));
        let first = matches!(step, Step::Backup(..));
        if at_put {
            *seen.lock().unwrap() = Some((read(&backup), mode(&backup)));
        }
        disk(step)?;
        if first {
            *made.lock().unwrap() = Some(mode(&backup));
        }
        Ok(())
    };
    lock(&locks, &file)
        .unwrap()
        .write_with(Some(b"old"), b"new", &look)
        .unwrap();
    assert_eq!(
        *made.lock().unwrap(),
        Some(0o600),
        "the backup is private when it is made"
    );
    assert_eq!(
        seen.lock().unwrap().clone(),
        Some(("old".to_string(), 0o640))
    );
    assert_eq!(
        (read(&file), names(&d)),
        ("new".to_string(), vec!["secret.md".to_string()])
    );
}

#[test]
fn the_backup_has_the_group_of_the_file() {
    // WRITE-5 (S71-10): the backup has the group of the file, not the group of the process.
    let (d, locks) = dirs("backup-group");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    let mine = fs::metadata(&file).unwrap().gid();
    // The groups of the user, from the system on Linux and on macOS.
    let groups: Vec<u32> = process::getgroups()
        .unwrap_or_default()
        .into_iter()
        .map(Gid::as_raw)
        .collect();
    let Some(other) = groups
        .into_iter()
        .find(|g| *g != mine)
        .filter(|g| unix_fs::chown(&file, None, Some(*g)).is_ok())
    else {
        eprintln!("the user has no second group: the test has nothing to check");
        return;
    };
    let seen = Mutex::new(None);
    let look = |step: Step| {
        if matches!(step, Step::Put(..)) {
            *seen.lock().unwrap() = Some(fs::metadata(backup_of(&file)).unwrap().gid());
        }
        disk(step)
    };
    lock(&locks, &file)
        .unwrap()
        .write_with(Some(b"one"), b"two", &look)
        .unwrap();
    assert_eq!(*seen.lock().unwrap(), Some(other));
}

#[test]
fn the_backup_is_on_the_disk_before_the_file_changes() {
    // FAIL-7, WRITE-26 (S71-11): the folder is synced after the backup is made and before the
    // file changes, and again after the backup goes.
    let (d, locks) = dirs("folder-sync");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    let steps = Mutex::new(Vec::new());
    let record = |step: Step| {
        let name = match &step {
            Step::Backup(..) => "backup",
            Step::Put(..) => "put",
            Step::Folder(_) => "folder",
            Step::Link(..) => "link",
        };
        steps.lock().unwrap().push(name);
        disk(step)
    };
    lock(&locks, &file)
        .unwrap()
        .write_with(Some(b"one"), b"two", &record)
        .unwrap();
    assert_eq!(
        *steps.lock().unwrap(),
        ["backup", "folder", "put", "folder"]
    );
}

#[test]
fn a_failed_write_restores_the_file() {
    // WRITE-6, FAIL-2: a write that stops after half of the new content leaves the old content,
    // and no backup.
    let (d, locks) = dirs("restore");
    let file = d.join("note.md");
    assert!(write_on_a_full_disk(&locks, &file, &file, 1).is_err());
    assert_eq!(read(&file), "one");
    assert_eq!(names(&d), ["note.md"], "no backup stays");
    // A new file that a write stopped in goes again.
    let new = d.join("new.md");
    let locked = lock(&locks, &new).unwrap();
    assert_eq!(locked.read().unwrap(), None, "no file");
    assert!(
        locked
            .write_with(None, b"first", &stops_halfway(&new, 1))
            .is_err()
    );
    assert_eq!(names(&d), ["note.md"], "the new file goes");
}

#[test]
fn a_file_that_cannot_be_put_back_keeps_its_backup() {
    // FAIL-7, WRITE-26: the write and the restore both stop. The backup holds the old content,
    // no write goes over it, and the message says what the two files hold and the step for the
    // user (FAIL-6, S71-14).
    let (d, locks) = dirs("keep-backup");
    let file = d.join("note.md");
    let error = write_on_a_full_disk(&locks, &file, &file, 2)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("half written")
            && error.contains("note.md~~ holds")
            && error.contains("copy it over note.md"),
        "{error}"
    );
    assert_eq!(read(&backup_of(&file)), "one");
    let error = in_place(&locks, &file, "three").unwrap_err().to_string();
    assert!(
        error.contains("note.md~~"),
        "FAIL-6, the failure names the backup: {error}"
    );
    assert_eq!(
        read(&backup_of(&file)),
        "one",
        "the backup keeps the old content"
    );
}

#[test]
fn a_backup_that_waits_stops_the_write() {
    // WRITE-26, WRITE-30, FAIL-3: a backup that this write did not make is not written over,
    // not removed, and the file does not change; a missing file is not made (S71-6).
    let (d, locks) = dirs("waiting-backup");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    fs::write(backup_of(&file), "theirs").unwrap();
    let error = in_place(&locks, &file, "two").unwrap_err().to_string();
    // FAIL-6 (S73-5): the refusal names the backup, says where it comes from and the step.
    assert!(
        error.contains("note.md~~")
            && !error.contains("another editor")
            && error.contains("open note.md in zendo"),
        "{error}"
    );
    assert_eq!(
        (read(&file), read(&backup_of(&file))),
        ("one".to_string(), "theirs".to_string())
    );
    let new = d.join("new.md");
    fs::write(backup_of(&new), "theirs").unwrap();
    assert!(in_place(&locks, &new, "two").is_err());
    assert_eq!(
        names(&d),
        ["new.md~~", "note.md", "note.md~~"],
        "no empty file stays"
    );
}

#[test]
fn a_backup_in_the_way_is_never_written_over() {
    // WRITE-26, WRITE-30 (S71-9): another program makes `name~` between the check and the
    // backup; the write stops, and that file stays as it is.
    let (d, locks) = dirs("backup-race");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    let backup = backup_of(&file);
    let racing = |step: Step| {
        if matches!(step, Step::Backup(..)) {
            fs::write(&backup, "theirs").unwrap();
        }
        disk(step)
    };
    let error = lock(&locks, &file)
        .unwrap()
        .write_with(Some(b"one"), b"two", &racing)
        .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists, "{error}");
    assert_eq!(
        (read(&file), read(&backup)),
        ("one".to_string(), "theirs".to_string())
    );
}

#[test]
fn a_backup_that_stops_halfway_goes() {
    // WRITE-8, WRITE-30: a part of a backup is no version. The file is not touched, and the
    // next write is not refused.
    let (d, locks) = dirs("half-backup");
    let file = d.join("note.md");
    assert!(write_on_a_full_disk(&locks, &file, &backup_of(&file), 1).is_err());
    assert_eq!(names(&d), ["note.md"]);
    assert_eq!(read(&file), "one");
    in_place(&locks, &file, "two").unwrap();
    assert_eq!(read(&file), "two");
}

#[test]
fn a_write_in_a_folder_that_takes_no_backup_fails() {
    // FAIL-2, WRITE-6: the backup cannot be made in a folder that is read only. The write fails,
    // and the file keeps its content.
    let (d, locks) = dirs("read-only");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    fs::set_permissions(&d, Permissions::from_mode(0o555)).unwrap();
    let written = in_place(&locks, &file, "two");
    fs::set_permissions(&d, Permissions::from_mode(0o755)).unwrap();
    assert!(written.is_err(), "the write went without a backup");
    assert_eq!(
        (read(&file), names(&d)),
        ("one".to_string(), vec!["note.md".to_string()])
    );
}

#[test]
fn a_write_through_a_dangling_link_writes_its_target() {
    // WRITE-5 (S71-7): a link whose target is not there yet stays a link, and the target gets
    // the content, as the write of the notes before the write in place did.
    let (d, locks) = dirs("dangling");
    fs::create_dir_all(d.join("notes")).unwrap();
    unix_fs::symlink("notes/a.md", d.join("a.md")).unwrap();
    // A write that fails takes the new target away again, not the link (WRITE-6).
    let locked = lock(&locks, &d.join("a.md")).unwrap();
    assert!(
        locked
            .write_with(None, b"half", &stops_halfway(&d.join("notes/a.md"), 1))
            .is_err()
    );
    drop(locked);
    assert!(
        fs::symlink_metadata(d.join("a.md"))
            .unwrap()
            .file_type()
            .is_symlink(),
        "the link stays after a failed write"
    );
    assert_eq!(names(&d.join("notes")), Vec::<String>::new());
    in_place(&locks, &d.join("a.md"), "new").unwrap();
    assert!(
        fs::symlink_metadata(d.join("a.md"))
            .unwrap()
            .file_type()
            .is_symlink(),
        "the link stays"
    );
    assert_eq!(read(&d.join("notes/a.md")), "new");
    assert_eq!(
        (names(&d), names(&d.join("notes"))),
        (
            vec!["a.md".to_string(), "notes".to_string()],
            vec!["a.md".to_string()]
        )
    );
}

#[test]
fn the_backup_of_another_editor_does_not_stop_a_write() {
    // WRITE-8, WRITE-26: the backup of a write is `name~~`. The `name~` that Emacs keeps and that
    // vim makes during its write is a file of another editor: the write goes, and that file stays
    // as it is.
    let (d, locks) = dirs("other-editor");
    let file = d.join("note.md");
    assert_eq!(backup_of(&file), d.join("note.md~~"));
    fs::write(&file, "one").unwrap();
    fs::write(d.join("note.md~"), "emacs").unwrap();
    in_place(&locks, &file, "two").unwrap();
    assert_eq!(
        (read(&file), read(&d.join("note.md~"))),
        ("two".to_string(), "emacs".to_string())
    );
    assert_eq!(
        names(&d),
        ["note.md", "note.md~"],
        "no backup of zendo stays"
    );
}

// WRITE-24 (S73-7): a backup of zendo is a name that ends in `~~` after a name of its own; a file
// named `~~`, a folder that ends in `~~` and the `name~` of another editor are files of the user.
#[test]
fn a_backup_is_a_name_with_two_tildes_at_its_end() {
    assert!(is_backup(Path::new("/r/a.md~~")));
    assert!(is_backup(Path::new("a~~~")));
    assert!(!is_backup(Path::new("/r/~~")), "a file named ~~");
    assert!(
        !is_backup(Path::new("x~~/a.md")),
        "a file in a folder that ends in ~~"
    );
    assert!(
        !is_backup(Path::new("a.md~")),
        "the backup of another editor"
    );
}

// WRITE-17, WRITE-23: the end of a write lets its lock go, also while a program that a thread of
// zendo starts holds a copy of the open lock file between its fork and its exec: the look then
// takes the backup as left, not as the backup of a write that runs. The copy here is a `dup`, the
// copy that a fork makes.
#[test]
fn the_end_of_a_write_lets_the_lock_go_while_a_program_holds_a_copy() {
    let (d, locks) = dirs("copy");
    let file = d.join("note.md");
    let locked = lock(&locks, &file).unwrap();
    let copy = locked._lock.try_clone().unwrap();
    drop(locked);
    assert!(
        atomic::try_lock(&locks, &file).unwrap().is_some(),
        "the lock is free"
    );
    drop(copy);
}

/// Takes one of the times left, unless none is left.
fn take_one(left: &AtomicUsize) -> bool {
    let mut now = left.load(Ordering::SeqCst);
    while now > 0 {
        match left.compare_exchange(now, now - 1, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => return true,
            Err(seen) => now = seen,
        }
    }
    false
}

// WRITE-40: a `name~~` that is a link to no file goes before the write of the file: the save writes
// the file and leaves no `name~~`, and the target that the link named stays absent. A link to a
// file that is there, a link to itself and a real backup still stop the save, and stay.
#[test]
fn a_save_removes_a_backup_link_to_no_file_and_no_other_backup() {
    let (d, locks) = dirs("backup-link-to-no-file");
    let path = d.join("a.md");
    fs::write(&path, "old\n").unwrap();
    unix_fs::symlink(d.join("gone"), backup_of(&path)).unwrap();
    let locked = lock(&locks, &path).unwrap();
    assert_eq!(
        locked.read().unwrap().as_deref(),
        Some(&b"old\n"[..]),
        "a read takes the link for no backup"
    );
    drop(locked);
    assert!(
        fs::symlink_metadata(backup_of(&path)).is_ok(),
        "a read removes nothing"
    );
    in_place(&locks, &path, "new\n").expect("the save writes the file");
    assert_eq!(read(&path), "new\n");
    assert!(
        fs::symlink_metadata(backup_of(&path)).is_err(),
        "the link is gone"
    );
    assert!(
        fs::symlink_metadata(d.join("gone")).is_err(),
        "the target of no link is made"
    );
    // A link through a file names no file either.
    fs::write(d.join("plain"), "a file\n").unwrap();
    unix_fs::symlink(d.join("plain/x"), backup_of(&path)).unwrap();
    in_place(&locks, &path, "new\n").expect("the save over a link through a file");
    assert!(
        fs::symlink_metadata(backup_of(&path)).is_err(),
        "the link through a file is gone"
    );
    fs::write(d.join("there.txt"), "kept\n").unwrap();
    let waits = |backup: &dyn Fn(&Path)| {
        let _ = fs::remove_file(backup_of(&path));
        backup(&backup_of(&path));
        let saved = in_place(&locks, &path, "newer\n");
        assert_eq!(
            saved.map_err(|e| e.kind()),
            Err(io::ErrorKind::AlreadyExists)
        );
        assert_eq!(read(&path), "new\n", "the file keeps its text");
        assert!(
            fs::symlink_metadata(backup_of(&path)).is_ok(),
            "the backup stays"
        );
    };
    waits(&|b| unix_fs::symlink(d.join("there.txt"), b).unwrap());
    waits(&|b| unix_fs::symlink(b, b).unwrap());
    waits(&|b| fs::write(b, "zendo\n").unwrap());
    assert_eq!(read(&d.join("there.txt")), "kept\n");
}

/// Takes the right to write from a folder while it lives, and gives it back at its end, also when
/// the test fails.
struct ReadOnly(PathBuf);

impl ReadOnly {
    fn of(folder: &Path) -> Self {
        fs::set_permissions(folder, Permissions::from_mode(0o555)).unwrap();
        Self(folder.to_path_buf())
    }
}

impl Drop for ReadOnly {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, Permissions::from_mode(0o755));
    }
}

// WRITE-40, FAIL-2: a link to no file that zendo cannot remove fails the save with its error, not
// with a backup that waits: the file keeps its text, and the link stays.
#[test]
fn a_save_whose_link_to_no_file_does_not_go_fails_with_its_error() {
    let name = "backup-link-stays";
    // The folder of the test is taken first, under its lock; an interrupted earlier run left a part
    // of it with no right to write, which gets it back before the folder is made new.
    let top = test_folder::temp(&format!("zendo-in-place-{name}"));
    let _ = fs::set_permissions(top.join("files/fixed"), Permissions::from_mode(0o755));
    let (d, locks) = dirs(name);
    let fixed = d.join("fixed");
    fs::create_dir(&fixed).unwrap();
    let path = fixed.join("r.md");
    fs::write(&path, "old\n").unwrap();
    unix_fs::symlink(fixed.join("gone"), backup_of(&path)).unwrap();
    let saved = {
        let _read_only = ReadOnly::of(&fixed);
        in_place(&locks, &path, "new\n")
    };
    assert_eq!(
        saved.map_err(|e| e.kind()),
        Err(io::ErrorKind::PermissionDenied)
    );
    assert_eq!(read(&path), "old\n", "the file keeps its text");
    assert!(
        fs::symlink_metadata(backup_of(&path)).is_ok(),
        "the link stays"
    );
}

// WRITE-26: a look at `name~~` that fails stops the read with the error of the system, not
// with a backup that waits and not with a read past it: a file name of 254 bytes leaves no room
// for its backup name.
#[test]
fn a_backup_name_that_is_too_long_fails_the_read_with_its_error() {
    use rustix::io::Errno;
    let (d, locks) = dirs("backup-name-too-long");
    let file = d.join(format!("{}.md", "a".repeat(251)));
    fs::write(&file, "text\n").unwrap();
    let locked = lock(&locks, &file).unwrap();
    let read = locked.read().map_err(|e| e.raw_os_error());
    assert_eq!(
        read,
        Err(Some(Errno::NAMETOOLONG.raw_os_error())),
        "the error of the name"
    );
}
