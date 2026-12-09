//! The backup that waits on real files, each test in a folder of its own, with its lock files in a
//! folder of their own beside it. A stop of zendo at a step is a panic in the disk of the test: no
//! code of the step after it runs.
use super::*;
use crate::atomic::{lock, try_lock};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The folder of the files of the test `name`, and the folder of its lock files; an earlier run
/// of the test leaves nothing.
fn dirs(name: &str) -> (PathBuf, PathBuf) {
    let top = crate::runtime::test_folder::temp(&format!("zendo-backup-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("files")).unwrap();
    (top.join("files"), top.join("locks"))
}

/// The file `a.md` with "outside\n", and the folder of the locks.
fn file(name: &str) -> (PathBuf, PathBuf) {
    let (dir, locks) = dirs(name);
    fs::write(dir.join("a.md"), "outside\n").unwrap();
    (dir.join("a.md"), locks)
}

fn backup(path: &Path) -> PathBuf {
    crate::atomic::backup_of(path)
}

/// A disk that stops zendo during its step number `at`, from 0: a write of that step puts half of
/// its content, and nothing after it happens.
fn stops_at(at: usize) -> impl Fn(Step) -> io::Result<()> {
    let n = AtomicUsize::new(0);
    move |step: Step| {
        if n.fetch_add(1, Ordering::SeqCst) != at {
            return disk(step);
        }
        let _ = match step {
            Step::Backup(path, content) => disk(Step::Backup(path, &content[..content.len() / 2])),
            Step::Put(path, content) => disk(Step::Put(path, &content[..content.len() / 2])),
            Step::Folder(_) | Step::Link(..) => Ok(()),
        };
        panic!("zendo stops");
    }
}

/// `act` on a disk that stops zendo at each of its steps, one run for each, and `check` of the
/// two files after each stop; then the run with no stop. Each run starts from `start`.
fn stops_at_each_step(path: &Path, locks: &Path, start: impl Fn(), act: impl Fn(&Locked, Disk) -> io::Result<()>, check: impl Fn(&str)) {
    for at in 0.. {
        start();
        let stop = stops_at(at);
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| act(&lock(locks, path).unwrap(), &stop)));
        check(&format!("a stop at step {at}"));
        if let Ok(done) = ran {
            done.unwrap();
            return;
        }
    }
}

// WRITE-23: the file and its backup are read under the lock, as they are.
#[test]
fn the_versions_are_the_file_and_its_backup() {
    let (path, locks) = file("versions");
    let locked = lock(&locks, &path).unwrap();
    assert_eq!(locked.versions().unwrap(), (Some(b"outside\n".to_vec()), None));
    fs::write(backup(&path), "zendo\n").unwrap();
    assert_eq!(locked.versions().unwrap(), (Some(b"outside\n".to_vec()), Some(b"zendo\n".to_vec())));
    fs::remove_file(&path).unwrap();
    assert_eq!(locked.versions().unwrap(), (None, Some(b"zendo\n".to_vec())));
}

// WRITE-19, WRITE-5: the text of zendo goes into a new backup with the permissions of the file;
// the file keeps the version from outside.
#[test]
fn the_text_of_zendo_goes_beside_the_file() {
    let (path, locks) = file("keep");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    lock(&locks, &path).unwrap().keep_beside(b"zendo\n").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "outside\n");
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
    let mode = fs::metadata(backup(&path)).unwrap().permissions().mode();
    assert_eq!(mode & 0o707, 0o604, "the owner and the others as the file; the group may have no access: {mode:o}");
}

// WRITE-19, WRITE-30: a backup that is there stays as it is: the text of zendo does not go over it.
#[test]
fn the_text_of_zendo_does_not_go_over_a_backup() {
    let (path, locks) = file("keep-over");
    fs::write(backup(&path), "older\n").unwrap();
    assert!(lock(&locks, &path).unwrap().keep_beside(b"zendo\n").is_err());
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "older\n");
    let names: Vec<String> = fs::read_dir(path.parent().unwrap()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(), 2, "no new file stays: {names:?}");
}

// WRITE-19: a file that went keeps its place empty; the text of zendo is in the backup.
#[test]
fn the_text_of_zendo_goes_beside_a_file_that_went() {
    let (path, locks) = file("keep-gone");
    fs::remove_file(&path).unwrap();
    lock(&locks, &path).unwrap().keep_beside(b"zendo\n").unwrap();
    assert!(!path.exists());
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
}

// WRITE-19, FAIL-7 (S74-8): a stop of zendo at each step of the keep loses the version from outside
// never; a backup that is there holds the whole text of zendo.
#[test]
fn a_stop_during_the_keep_loses_no_version() {
    let (path, locks) = file("keep-stops");
    let start = || {
        let _ = fs::remove_file(backup(&path));
        fs::write(&path, "outside\n").unwrap();
    };
    let check = |when: &str| {
        assert_eq!(fs::read_to_string(&path).unwrap(), "outside\n", "{when}");
        // S74-8: the backup is whole or not there: a part of the text of zendo is no version.
        let kept = fs::read(backup(&path)).ok();
        assert!(kept.is_none() || kept.as_deref() == Some(b"zendo\n".as_slice()), "{when}: {kept:?}");
    };
    stops_at_each_step(&path, &locks, start, |locked, disk| locked.keep_beside_with(b"zendo\n", disk), check);
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
}

// WRITE-29: the choice of the backup puts its text in place: the file keeps its identity, and the
// backup goes.
#[test]
fn the_choice_of_the_backup_puts_it_in_the_file() {
    let (path, locks) = file("put");
    let link = path.with_file_name("link.md");
    fs::hard_link(&path, &link).unwrap();
    fs::write(backup(&path), "zendo\n").unwrap();
    lock(&locks, &path).unwrap().choose_backup().unwrap();
    assert_eq!(fs::read_to_string(&link).unwrap(), "zendo\n", "the second link has it too");
    assert!(!backup(&path).exists());
}

// WRITE-29: the choice of the file deletes only the backup.
#[test]
fn the_choice_of_the_file_deletes_the_backup() {
    let (path, locks) = file("drop");
    fs::write(backup(&path), "zendo\n").unwrap();
    lock(&locks, &path).unwrap().choose_file().unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "outside\n");
    assert!(!backup(&path).exists());
}

// WRITE-29, FAIL-7: a stop of zendo at each step of the choice of the backup keeps its text: in the
// backup until the file has it whole.
#[test]
fn a_stop_during_the_choice_of_the_backup_loses_no_version() {
    let (path, locks) = file("put-stops");
    let start = || {
        fs::write(&path, "outside\n").unwrap();
        fs::write(backup(&path), "zendo\n").unwrap();
    };
    let check = |when: &str| {
        let file = fs::read_to_string(&path).unwrap();
        let kept = fs::read_to_string(backup(&path)).ok();
        assert!(kept.as_deref() == Some("zendo\n") || file == "zendo\n", "{when}: {file:?} {kept:?}");
        assert!(kept.is_some() || file == "zendo\n", "{when}");
    };
    stops_at_each_step(&path, &locks, start, |locked, disk| locked.choose_backup_with(disk), check);
    assert_eq!(fs::read_to_string(&path).unwrap(), "zendo\n");
    assert!(!backup(&path).exists());
}

// WRITE-29, FAIL-7: a stop of zendo at each step of the choice of the file keeps the file.
#[test]
fn a_stop_during_the_choice_of_the_file_loses_no_version() {
    let (path, locks) = file("drop-stops");
    let start = || {
        fs::write(&path, "outside\n").unwrap();
        fs::write(backup(&path), "zendo\n").unwrap();
    };
    let check = |when: &str| assert_eq!(fs::read_to_string(&path).unwrap(), "outside\n", "{when}");
    stops_at_each_step(&path, &locks, start, |locked, disk| locked.choose_file_with(disk), check);
    assert!(!backup(&path).exists());
}

// WRITE-23, WRITE-17: the look of a backup does not wait for a second zendo that writes the file:
// its backup is no backup that waits.
#[test]
fn the_look_does_not_wait_for_a_second_zendo() {
    let (path, locks) = file("try");
    let held = lock(&locks, &path).unwrap();
    assert!(try_lock(&locks, &path).unwrap().is_none());
    drop(held);
    assert!(freed(|| try_lock(&locks, &path).unwrap().is_some()), "the lock is held by {:?}", holders(&locks));
}

/// The processes that have a lock file of `locks` open, with their command lines and their state:
/// the message of a lock that stays held names them.
fn holders(locks: &Path) -> Vec<String> {
    let names: Vec<PathBuf> = fs::read_dir(locks).into_iter().flatten().flatten().filter_map(|entry| fs::canonicalize(entry.path()).ok()).collect();
    let holds = |process: &Path| fs::read_dir(process.join("fd")).into_iter().flatten().flatten().any(|fd| fs::read_link(fd.path()).is_ok_and(|target| names.contains(&target)));
    let processes = fs::read_dir("/proc").into_iter().flatten().flatten().map(|entry| entry.path()).filter(|process| holds(process));
    processes.map(|process| format!("{} {}", fs::read_to_string(process.join("cmdline")).unwrap_or_default().replace('\0', " "), fs::read_to_string(process.join("stat")).unwrap_or_default())).collect()
}

/// True when `free` holds within 10 s. A lock that a test let go can stay held a moment: a
/// program that another test of the process starts holds the open lock file from its fork to its
/// exec, and the lock is free again once that program runs.
fn freed(mut free: impl FnMut() -> bool) -> bool {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !free() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    free()
}

// WRITE-23 (W72-5): the backup of a link is beside the file that the link names.
#[test]
fn the_backup_of_a_link_is_beside_its_target() {
    let (path, _) = file("link-backup");
    let away = path.parent().unwrap().join("away");
    fs::create_dir_all(&away).unwrap();
    let link = away.join("link.md");
    std::os::unix::fs::symlink(&path, &link).unwrap();
    assert_eq!(crate::atomic::backup_for(&link), backup(&fs::canonicalize(&path).unwrap()));
}

// WRITE-19, WRITE-30 (S74-18, m11): a file system with no links gets the backup by a rename,
// whole, while no backup is there; a backup that is there stays.
#[test]
fn with_no_links_the_backup_comes_by_a_rename() {
    let (path, locks) = file("no-links");
    let no_links = |step: Step| match step {
        Step::Link(..) => Err(io::Error::new(io::ErrorKind::Unsupported, "no links")),
        step => disk(step),
    };
    lock(&locks, &path).unwrap().keep_beside_with(b"zendo\n", &no_links).unwrap();
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
    assert!(lock(&locks, &path).unwrap().keep_beside_with(b"again\n", &no_links).is_err());
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "zendo\n", "the backup that is there stays");
    let names: Vec<String> = fs::read_dir(path.parent().unwrap()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(), 2, "no new file stays: {names:?}");
}

// WRITE-17, WRITE-23 (S74-11, S74-18 m12): the look of a file that a second zendo writes does not
// wait after its one try.
#[test]
fn the_look_of_a_busy_file_does_not_wait() {
    let (path, locks) = file("try-fast");
    let _held = lock(&locks, &path).unwrap();
    let start = std::time::Instant::now();
    assert!(try_lock(&locks, &path).unwrap().is_none());
    assert!(start.elapsed() < std::time::Duration::from_millis(15), "{:?}", start.elapsed());
}
