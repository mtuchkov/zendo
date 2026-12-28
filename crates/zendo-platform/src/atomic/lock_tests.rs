//! The lock of zendo on real files, each test with its files and its lock files in a folder of
//! its own.
use super::{
    Duration, EMFILE, File, LOCK_TRIES, Path, PathBuf, ReadStep, check_locked, fs, hold, io, lock,
    lock_file, open_failed, open_lock, read, read_with, read_within, try_lock, up_to,
};
use crate::atomic::in_place;
use crate::atomic::pauses;
use rustix::{fs as rustix_fs, io as rustix_io};
use std::os::unix::fs as unix_fs;
use std::sync::mpsc;
use std::thread;
use std::time::Instant;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits as testing_waits;
use zendo_test_support::testing::waits::Stepped;

/// The folder of the files of the test `name`, and the folder of its lock files; an earlier run
/// of the test leaves nothing.
fn dirs(name: &str) -> (PathBuf, PathBuf) {
    let top = test_folder::temp(&format!("zendo-lock-{name}"));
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

fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

/// Runs `job` on a thread, and checks that it waits for a lock: it stops at its first pause
/// between two tries of a lock, until the test ends the steps. A job that ends with no pause fails.
fn waits<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> Stepped<T> {
    let job = testing_waits::stepped(job);
    job.paused("it did not wait for the lock");
    job
}

#[test]
fn the_lock_keeps_a_second_writer_out() {
    // WRITE-17: while a second zendo holds the lock of the file, the write waits; it goes when
    // the lock goes, and a lock that is held too long fails the write, which changes nothing.
    let (d, locks) = dirs("second-writer");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    let held = lock(&locks, &file).unwrap();
    let (path, folder) = (file.clone(), locks.clone());
    let writer = waits(move || in_place(&folder, &path, "two"));
    assert_eq!(text(&file), "one");
    drop(held);
    writer.end().unwrap();
    assert_eq!(text(&file), "two");

    let held = lock(&locks, &file).unwrap();
    let error = in_place(&locks, &file, "three").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::WouldBlock, "{error}");
    drop(held);
    assert_eq!(text(&file), "two");
}

#[test]
fn the_lock_puts_no_file_in_the_folder_of_the_user() {
    // FAIL-3 (S71-6, S71-4): the lock is a file of zendo in its own folder: a missing file is not
    // made for it, also when the lock waits too long, and the file of the user has no lock.
    let (d, locks) = dirs("no-file");
    let file = d.join("a.md");
    let held = lock(&locks, &file).unwrap();
    assert!(in_place(&locks, &file, "x").is_err(), "the lock is held");
    assert_eq!(names(&d), Vec::<String>::new(), "no empty file");
    fs::write(&file, "one").unwrap();
    assert!(
        File::open(&file).unwrap().try_lock().is_ok(),
        "the file of the user has no lock"
    );
    drop(held);
    assert_eq!(
        names(&locks).len(),
        1,
        "one lock file, in the folder of the locks"
    );
}

#[test]
fn the_lock_holds_for_a_file_that_a_rename_replaced() {
    // WRITE-17 (S71-12): another program replaces the file by a rename while a second zendo
    // holds the lock; the write still waits for the lock.
    let (d, locks) = dirs("rename");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    let held = lock(&locks, &file).unwrap();
    fs::write(d.join("other"), "two").unwrap();
    fs::rename(d.join("other"), &file).unwrap();
    let (path, folder) = (file.clone(), locks.clone());
    let writer = waits(move || in_place(&folder, &path, "three"));
    drop(held);
    writer.end().unwrap();
    assert_eq!(text(&file), "three");
}

#[test]
fn a_link_and_its_target_have_one_lock() {
    // WRITE-17: a write through a link waits for the lock of the file that the link names.
    let (d, locks) = dirs("link");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    unix_fs::symlink("note.md", d.join("link.md")).unwrap();
    let held = lock(&locks, &file).unwrap();
    let (path, folder) = (d.join("link.md"), locks.clone());
    let writer = waits(move || in_place(&folder, &path, "two"));
    drop(held);
    writer.end().unwrap();
    assert_eq!(text(&file), "two");
}

#[test]
fn two_lock_folders_do_not_share_a_lock() {
    // WRITE-17, AGENTS.md (Tests): each test, and each runtime, names its folder of the lock
    // files. Two writers of a file with one name in two folders, each with its lock folder, do
    // not wait for each other, and each lock file is in its own lock folder.
    let ((one, one_locks), (two, two_locks)) = (dirs("folders-one"), dirs("folders-two"));
    let held = lock(&one_locks, &one.join("a.md")).unwrap();
    let before = pauses();
    in_place(&two_locks, &two.join("a.md"), "two").unwrap();
    assert_eq!(
        pauses(),
        before,
        "the write waited for the lock of another folder"
    );
    drop(held);
    in_place(&one_locks, &one.join("a.md"), "one").unwrap();
    assert_eq!(
        (text(&one.join("a.md")), text(&two.join("a.md"))),
        ("one".to_string(), "two".to_string())
    );
    assert_eq!((names(&one_locks).len(), names(&two_locks).len()), (1, 1));
}

#[test]
fn a_read_of_zendo_waits_for_a_write_of_zendo() {
    // WRITE-17, WRITE-11 (S71-3): a read of zendo does not see a file halfway through a write of
    // zendo: it waits for the lock, and gets the new text. A file that zendo never wrote is read
    // at once, and makes no lock file.
    let (d, locks) = dirs("read");
    let file = d.join("note.md");
    fs::write(&file, "never written").unwrap();
    assert_eq!(read(&locks, &file).unwrap(), b"never written");
    assert!(!locks.exists(), "a read makes no lock file");
    let held = lock(&locks, &file).unwrap();
    fs::write(&file, "half").unwrap();
    let (path, folder) = (file.clone(), locks.clone());
    let reader = waits(move || read(&folder, &path).unwrap());
    fs::write(&file, "the new text").unwrap();
    drop(held);
    assert_eq!(reader.end(), b"the new text");
}

#[test]
fn a_link_and_its_target_have_one_backup() {
    // WRITE-26 (S71-17): the backup of a file is beside the file, also for a write through a link:
    // a write through either name sees the backup that a write through the other name left.
    let (d, locks) = dirs("link-backup");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    unix_fs::symlink("note.md", d.join("link.md")).unwrap();
    in_place(&locks, &d.join("link.md"), "two").unwrap();
    assert_eq!(names(&d), ["link.md", "note.md"], "no backup stays");
    fs::write(d.join("note.md~~"), "one").unwrap();
    for name in ["link.md", "note.md"] {
        let error = in_place(&locks, &d.join(name), "three").unwrap_err();
        assert_eq!(
            error.kind(),
            io::ErrorKind::AlreadyExists,
            "{name}: {error}"
        );
    }
    assert_eq!(text(&file), "two");
}

#[test]
fn a_lock_folder_that_does_not_work_says_so() {
    // FAIL-6, FAIL-1 (S71-18): a lock folder that cannot be made stops the write, and the message
    // names the folder and the step for the user; the file does not change.
    let (d, locks) = dirs("lock-folder");
    fs::write(&locks, "a file in the way").unwrap();
    let error = in_place(&locks, &d.join("note.md"), "one").unwrap_err();
    let said = error.to_string();
    assert!(
        said.contains(&locks.display().to_string())
            && said.contains("make it a folder that zendo can write"),
        "{said}"
    );
    assert!(!d.join("note.md").exists());
}

#[test]
fn a_read_after_the_tries_does_not_take_a_write_halfway() {
    // WRITE-17, FAIL-1 (S71-20): a read that does not get the lock in its tries reads the file as
    // another program reads it, but not while the backup of a write is beside it: the write is
    // halfway, and the read fails; the caller keeps the text that it knows.
    let (d, locks) = dirs("read-halfway");
    let file = d.join("note.md");
    fs::write(&file, "whole").unwrap();
    let held = lock(&locks, &file).unwrap();
    fs::write(d.join("note.md~~"), "whole").unwrap();
    fs::write(&file, "ha").unwrap();
    let error = read(&locks, &file).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::WouldBlock, "{error}");
    fs::remove_file(d.join("note.md~~")).unwrap();
    assert_eq!(
        read(&locks, &file).unwrap(),
        b"ha",
        "with no backup the read goes on (FAIL-1)"
    );
    drop(held);
}

#[test]
fn a_read_that_a_write_overtook_reads_again() {
    // WRITE-17 (S71-22, c1): a file that zendo never wrote is read with no lock; when a write of
    // zendo began during that read, the read waits for it and reads again.
    let (d, locks) = dirs("read-again");
    let file = d.join("note.md");
    fs::write(&file, "old").unwrap();
    let bytes = read_with(
        &locks,
        &file,
        &|step| {
            if step == ReadStep::NoLockFile {
                in_place(&locks, &file, "new").unwrap()
            }
        },
        u64::MAX,
    )
    .unwrap();
    assert_eq!(bytes, b"new");
}

#[test]
fn a_linked_folder_and_its_target_have_one_lock() {
    // WRITE-17 (S71-22, c3, c4): the lock of a file is named by its path with the links of its
    // folders resolved, for a file that is there and for one that a write makes.
    let (d, locks) = dirs("linked-folder");
    fs::create_dir_all(d.join("real")).unwrap();
    unix_fs::symlink("real", d.join("linked")).unwrap();
    fs::write(d.join("real/there.md"), "one").unwrap();
    for name in ["there.md", "new.md"] {
        let held = lock(&locks, &d.join("real").join(name)).unwrap();
        let (path, folder) = (d.join("linked").join(name), locks.clone());
        let writer = waits(move || in_place(&folder, &path, "two"));
        drop(held);
        writer.end().unwrap();
    }
    assert_eq!(names(&locks).len(), 2);
}

/// A read of the file `note.md` of `d` while a second zendo holds its lock, with `between` after
/// the first read without the lock.
fn read_past_the_tries(d: &Path, locks: &Path, between: impl Fn(&Path)) -> io::Result<Vec<u8>> {
    let file = d.join("note.md");
    let held = lock(locks, &file).unwrap();
    let result = read_with(
        locks,
        &file,
        &|step| {
            if step == ReadStep::Unlocked {
                between(d)
            }
        },
        u64::MAX,
    );
    drop(held);
    result
}

#[test]
fn a_read_past_the_tries_checks_each_step() {
    // WRITE-17, FAIL-1 (S71-26, f3a, f3b, f3c): a read without the lock does not count when the
    // backup of a write was there before it, came during it, or when the file changed between the
    // two reads; an empty new file of a write is no text (S71-20).
    let (d, locks) = dirs("read-steps");
    let file = d.join("note.md");
    let busy = |r: io::Result<Vec<u8>>| r.is_err_and(|e| e.kind() == io::ErrorKind::WouldBlock);
    fs::write(&file, "half").unwrap();
    fs::write(d.join("note.md~~"), "whole").unwrap();
    assert!(
        busy(read_past_the_tries(&d, &locks, |d| drop(fs::remove_file(
            d.join("note.md~~")
        )))),
        "a backup before the read"
    );
    let _ = fs::remove_file(d.join("note.md~~"));
    assert!(
        busy(read_past_the_tries(&d, &locks, |d| fs::write(
            d.join("note.md~~"),
            "whole"
        )
        .unwrap())),
        "a backup that came during the read"
    );
    fs::remove_file(d.join("note.md~~")).unwrap();
    assert!(
        busy(read_past_the_tries(&d, &locks, |d| fs::write(
            d.join("note.md"),
            "a whole write"
        )
        .unwrap())),
        "a write between the two reads"
    );
    fs::write(&file, "").unwrap();
    assert!(
        busy(read_past_the_tries(&d, &locks, |_| ())),
        "an empty new file of a write"
    );
    fs::write(&file, "whole").unwrap();
    assert_eq!(read_past_the_tries(&d, &locks, |_| ()).unwrap(), b"whole");
}

#[test]
fn a_backup_in_another_folder_is_named_with_its_folder() {
    // FAIL-6, WRITE-26 (S71-25): the backup of a write through a link in another folder is beside
    // the file that the link names: the message names it with its folder.
    let (d, locks) = dirs("backup-far");
    fs::create_dir_all(d.join("real")).unwrap();
    fs::create_dir_all(d.join("other")).unwrap();
    fs::write(d.join("real/note.md"), "one").unwrap();
    unix_fs::symlink(d.join("real/note.md"), d.join("other/link.md")).unwrap();
    fs::write(d.join("real/note.md~~"), "one").unwrap();
    let error = in_place(&locks, &d.join("other/link.md"), "two").unwrap_err();
    let backup = fs::canonicalize(d.join("real")).unwrap().join("note.md~~");
    assert!(
        error.to_string().contains(&backup.display().to_string()),
        "{error}"
    );
    let error = in_place(&locks, &d.join("real/note.md"), "two").unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("note.md~~ holds a version of note.md"),
        "beside the name of the write: {error}"
    );
}

#[test]
fn the_backup_of_another_editor_is_no_write_halfway() {
    // WRITE-17, FAIL-1 (S71-20): only `name~~` beside the file is the backup of a write of zendo;
    // the `name~` of another editor does not make a read past the tries busy.
    let (d, locks) = dirs("read-other-editor");
    fs::write(d.join("note.md"), "whole").unwrap();
    fs::write(d.join("note.md~"), "emacs").unwrap();
    assert_eq!(read_past_the_tries(&d, &locks, |_| ()).unwrap(), b"whole");
    assert_eq!(fs::read_to_string(d.join("note.md~")).unwrap(), "emacs");
}

#[test]
fn a_held_file_keeps_the_writes_out_and_lets_the_reads_in() {
    // WRITE-17 (B4B-1): while the sync of the notes holds a file, a write of zendo waits for it and
    // a read of zendo goes on; while a write holds the file, the hold gives up after its tries.
    let (d, locks) = dirs("held");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    let held = hold(&locks, &file)
        .unwrap()
        .expect("no write holds the file");
    assert!(
        hold(&locks, &file).unwrap().is_some(),
        "two holds go together"
    );
    assert_eq!(read(&locks, &file).unwrap(), b"one", "a read goes on");
    let (path, folder) = (file.clone(), locks.clone());
    let writer = waits(move || in_place(&folder, &path, "two"));
    assert_eq!(text(&file), "one");
    drop(held);
    writer.end().unwrap();
    assert_eq!(text(&file), "two");
    let write = lock(&locks, &file).unwrap();
    let before = pauses();
    assert!(
        hold(&locks, &file).unwrap().is_none(),
        "a write holds the file"
    );
    assert_eq!(
        pauses() - before,
        LOCK_TRIES - 1,
        "the hold tried all its tries"
    );
    drop(write);
    assert!(hold(&locks, &file).unwrap().is_some());
}

// WRITE-17 (B4B-1): the end of a hold lets the shared lock go, also while a program that a thread
// of zendo starts holds a copy of the open lock file between its fork and its exec (a `dup` here).
#[test]
fn the_end_of_a_hold_lets_the_lock_go_while_a_program_holds_a_copy() {
    let (d, locks) = dirs("held-copy");
    let file = d.join("note.md");
    let held = hold(&locks, &file)
        .unwrap()
        .expect("no write holds the file");
    let copy = held._lock.try_clone().unwrap();
    drop(held);
    assert!(
        try_lock(&locks, &file).unwrap().is_some(),
        "the lock is free"
    );
    drop(copy);
}

/// A `dup` of the lock file `name` that a thread of this test opens, made while the thread holds
/// it open: the copy of the open lock file that a program that zendo starts holds from its fork to
/// its exec. It waits until the thread opens the lock file.
fn copy_of_open(name: &Path) -> File {
    use std::os::fd::BorrowedFd;
    use std::os::unix::fs::MetadataExt;
    let lock = fs::metadata(name).unwrap();
    let same = |file: &File| {
        file.metadata()
            .is_ok_and(|m| (m.dev(), m.ino()) == (lock.dev(), lock.ino()))
    };
    let copy = |raw: i32| {
        // SAFETY: the number is only duplicated: a number that another thread closed meanwhile
        // gives an error, and the copy counts only when it is the lock file.
        let fd = unsafe { BorrowedFd::borrow_raw(raw) };
        rustix_io::fcntl_dupfd_cloexec(fd, 0)
            .ok()
            .map(File::from)
            .filter(same)
    };
    let start = Instant::now();
    loop {
        let open: Vec<i32> = fs::read_dir("/dev/fd")
            .unwrap()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.parse().ok())
            .collect();
        if let Some(found) = open.into_iter().find_map(copy) {
            return found;
        }
        assert!(
            start.elapsed() < testing_waits::WITHIN,
            "the read opened no lock file"
        );
        thread::sleep(Duration::from_millis(1));
    }
}

/// Runs `read` of the pipe `note.md` on a thread, and gives it the bytes `one` while a copy of
/// the open lock file of the read is alive; checks that the read holds the lock while it reads,
/// and that the lock is free when the read ends, with the copy still alive.
fn read_lets_the_lock_go(name: &str, read: fn(&Path, &Path) -> io::Result<Vec<u8>>) {
    use rustix::fs::{Mode, OFlags};
    use std::io::Write;
    let (d, locks) = dirs(name);
    let file = d.join("note.md");
    testing_waits::fifo(&file);
    drop(open_lock(&locks, &lock_file(&locks, &file).0).unwrap());
    let (folder, pipe) = (locks.clone(), file.clone());
    let reader = thread::spawn(move || read(&folder, &pipe));
    let copy = copy_of_open(&lock_file(&locks, &file).0);
    // The pipe opens for writing only when the read opens it, after it took the lock.
    let start = Instant::now();
    let mut writer = loop {
        match rustix_fs::open(&file, OFlags::WRONLY | OFlags::NONBLOCK, Mode::empty()) {
            Ok(writer) => break File::from(writer),
            Err(error) => assert!(
                start.elapsed() < testing_waits::WITHIN,
                "the read did not open the file: {error}"
            ),
        }
        thread::sleep(Duration::from_millis(1));
    };
    assert!(
        try_lock(&locks, &file).unwrap().is_none(),
        "the read holds the lock"
    );
    writer.write_all(b"one").unwrap();
    drop(writer);
    assert_eq!(reader.join().unwrap().unwrap(), b"one");
    assert!(
        try_lock(&locks, &file).unwrap().is_some(),
        "the lock is free"
    );
    drop(copy);
}

// WRITE-17, WRITE-23 (TIS-30, TIS-40): the end of a read lets its shared lock go, through `read`
// and through `read_within`, also while a program that a thread of zendo starts holds a copy of
// the open lock file between its fork and its exec (a `dup` here): the look then takes a backup
// beside the file as left. A pipe holds the read open.
#[test]
fn the_end_of_a_read_lets_the_lock_go_while_a_program_holds_a_copy() {
    read_lets_the_lock_go("read-copy", read);
    read_lets_the_lock_go("read-within-copy", |locks, path| {
        read_within(locks, path, LOCK_TRIES).0
    });
}

// FAIL-1: a bounded read stops after the bytes that it may take: a source that gives more, also
// one that never ends, as a file of the system whose size says 0, is no text and fails, and a
// source within the bound gives all its bytes.
#[test]
fn a_bounded_read_stops_at_its_bound() {
    use std::io::Read;
    let large = up_to(io::repeat(b'a').take(30), 10);
    assert_eq!(
        large.map_err(|e| e.kind()),
        Err(io::ErrorKind::FileTooLarge),
        "a source larger than the bound"
    );
    let endless = up_to(io::repeat(b'a'), 10);
    assert_eq!(
        endless.map_err(|e| e.kind()),
        Err(io::ErrorKind::FileTooLarge),
        "a source without an end"
    );
    assert_eq!(
        up_to(&b"0123456789"[..], 10).unwrap(),
        b"0123456789",
        "a source of the size of the bound"
    );
}

// WRITE-26: a `name~~` that links to nothing, also through a file, is no backup that waits, as the
// look of the backups reads it: a move or a delete of the file goes on, where a look would find no
// question to show. A `name~~` that zendo cannot look at, as a link to itself, still stops them.
#[test]
fn a_backup_that_links_to_nothing_stops_no_change() {
    let (files, _) = dirs("backup-link-to-nothing");
    let path = files.join("a.md");
    fs::write(&path, "text\n").unwrap();
    let backup = files.join("a.md~~");
    unix_fs::symlink(files.join("gone"), &backup).unwrap();
    assert!(
        super::backup_waits(&path).is_none(),
        "a link to nothing is no backup"
    );
    fs::remove_file(&backup).unwrap();
    unix_fs::symlink(path.join("x"), &backup).unwrap();
    assert!(
        super::backup_waits(&path).is_none(),
        "a link through a file is no backup"
    );
    fs::remove_file(&backup).unwrap();
    unix_fs::symlink(&backup, &backup).unwrap();
    let looked = fs::metadata(&backup).map_err(|e| e.raw_os_error());
    assert_eq!(
        looked.err(),
        Some(Some(rustix_io::Errno::LOOP.raw_os_error())),
        "a link to itself cannot be looked at"
    );
    assert!(
        super::backup_waits(&path).is_some(),
        "a backup that zendo cannot look at waits"
    );
}

// WRITE-26, WRITE-40: one reading of a `name~~` for each place that asks whether a backup waits:
// a file or a link to a file is a backup; no name, a link to nothing and a link through a file
// are none; a name that zendo cannot look at, as a link to itself, counts as a backup.
#[test]
fn a_backup_is_a_name_that_names_a_file() {
    let (files, _) = dirs("holds-backup");
    let (file, backup) = (files.join("a.md"), files.join("a.md~~"));
    fs::write(&file, "text\n").unwrap();
    assert!(!super::holds_backup(&backup), "no name is no backup");
    fs::write(&backup, "old\n").unwrap();
    assert!(super::holds_backup(&backup), "a file is a backup");
    let links = [
        (files.join("other"), true, "a link to a file"),
        (files.join("gone"), false, "a link to nothing"),
        (file.join("x"), false, "a link through a file"),
        (backup.clone(), true, "a link to itself"),
    ];
    fs::write(files.join("other"), "old\n").unwrap();
    for (target, waits, what) in links {
        fs::remove_file(&backup).unwrap();
        unix_fs::symlink(&target, &backup).unwrap();
        assert_eq!(super::holds_backup(&backup), waits, "{what}");
    }
}

// WRITE-17: a check under the lock of a file that zendo never wrote leaves no lock file; the lock
// file of a file that zendo wrote stays.
#[test]
fn a_check_under_the_lock_leaves_no_new_lock_file() {
    let (d, locks) = dirs("check-locked");
    let new = d.join("new.md");
    fs::write(&new, "a").unwrap();
    assert_eq!(check_locked(&locks, &new, || 7).unwrap(), 7);
    let left = fs::read_dir(&locks).map_or(0, Iterator::count);
    assert_eq!(left, 0, "no lock file stays");
    let old = d.join("old.md");
    fs::write(&old, "b").unwrap();
    drop(lock(&locks, &old).unwrap());
    check_locked(&locks, &old, || ()).unwrap();
    let left = fs::read_dir(&locks).map_or(0, Iterator::count);
    assert_eq!(left, 1, "the lock file of a file that zendo wrote stays");
}

// FAIL-6: a lock that fails on the limit of open files of the process names that limit, not the
// lock folder.
#[test]
fn too_many_open_files_names_the_limit() {
    let error = open_failed(Path::new("/locks"), io::Error::from_raw_os_error(EMFILE));
    let why = error.to_string();
    assert!(why.starts_with("zendo has too many files open"), "{why}");
    assert!(!why.contains("lock folder"), "{why}");
}

// WRITE-17: a check that removes the lock file that it made while a writer waits on that file
// leaves the writer with the lock of the name: the lock file is there for a reader, and a second
// writer still waits.
#[test]
fn a_writer_that_waited_on_a_removed_lock_file_still_holds_the_lock() {
    let (d, locks) = dirs("check-unlink");
    let file = d.join("f.md");
    fs::write(&file, "a").unwrap();
    let (held, holds) = mpsc::channel();
    let (go, goes) = mpsc::channel::<()>();
    let (path, folder) = (file.clone(), locks.clone());
    let checker = thread::spawn(move || {
        check_locked(&folder, &path, || {
            held.send(()).unwrap();
            goes.recv().unwrap();
        })
    });
    holds.recv().unwrap();
    let (path, folder) = (file.clone(), locks.clone());
    let writer = waits(move || lock(&folder, &path));
    go.send(()).unwrap();
    checker.join().unwrap().unwrap();
    let first = writer.end().unwrap();
    let name = lock_file(&locks, &file).0;
    assert!(
        fs::symlink_metadata(&name).is_ok(),
        "the lock file is there"
    );
    let second = try_lock(&locks, &file).unwrap();
    assert!(
        second.is_none(),
        "a second writer waits while the first holds the lock"
    );
    drop(first);
}

// WRITE-17: a reader that waited on a lock file that a check removed does not read while a writer
// holds the lock of the name: it takes the lock of the file of the name again, and waits.
#[test]
fn a_reader_that_waited_on_a_removed_lock_file_waits_for_a_writer() {
    let (d, locks) = dirs("check-unlink-reader");
    let file = d.join("f.md");
    fs::write(&file, "a").unwrap();
    let (held, holds) = mpsc::channel();
    let (go, goes) = mpsc::channel::<()>();
    let (path, folder) = (file.clone(), locks.clone());
    let checker = thread::spawn(move || {
        check_locked(&folder, &path, || {
            held.send(()).unwrap();
            goes.recv().unwrap();
        })
    });
    holds.recv().unwrap();
    let (path, folder) = (file.clone(), locks.clone());
    let reader = waits(move || read(&folder, &path));
    go.send(()).unwrap();
    checker.join().unwrap().unwrap();
    let writer = try_lock(&locks, &file).unwrap();
    assert!(writer.is_some(), "the writer gets the lock");
    reader.step();
    reader.paused("the reader waits for the writer");
    drop(writer);
    assert_eq!(reader.end().unwrap(), b"a");
}

// WRITE-17: a reader with a number of tries that waited on a lock file that a check removed does
// not read while a writer holds the lock of the name: it takes the lock of the file of the name again, and waits.
#[test]
fn a_reader_within_tries_that_waited_on_a_removed_lock_file_waits_for_a_writer() {
    let (d, locks) = dirs("check-unlink-reader-within");
    let file = d.join("f.md");
    fs::write(&file, "a").unwrap();
    let (held, holds) = mpsc::channel();
    let (go, goes) = mpsc::channel::<()>();
    let (path, folder) = (file.clone(), locks.clone());
    let checker = thread::spawn(move || {
        check_locked(&folder, &path, || {
            held.send(()).unwrap();
            goes.recv().unwrap();
        })
    });
    holds.recv().unwrap();
    let (path, folder) = (file.clone(), locks.clone());
    let reader = waits(move || read_within(&folder, &path, LOCK_TRIES).0);
    go.send(()).unwrap();
    checker.join().unwrap().unwrap();
    let writer = try_lock(&locks, &file).unwrap();
    assert!(writer.is_some(), "the writer gets the lock");
    reader.step();
    reader.paused("the reader waits for the writer");
    drop(writer);
    assert_eq!(reader.end().unwrap(), b"a");
}
