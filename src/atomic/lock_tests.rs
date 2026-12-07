//! The lock of zendo on real files, each test with its files and its lock files in a folder of
//! its own.
use super::*;
use crate::atomic::in_place;
use std::time::Instant;

/// The folder of the files of the test `name`, and the folder of its lock files; an earlier run
/// of the test leaves nothing.
fn dirs(name: &str) -> (PathBuf, PathBuf) {
    let top = crate::runtime::test_folder::temp(&format!("zendo-lock-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("files")).unwrap();
    (top.join("files"), top.join("locks"))
}

/// The names of the files in `d`.
fn names(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

/// Runs `job` on a thread, and checks that it still waits after 150 ms.
fn waits<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> std::thread::JoinHandle<T> {
    let thread = std::thread::spawn(job);
    std::thread::sleep(Duration::from_millis(150));
    assert!(!thread.is_finished(), "it did not wait for the lock");
    thread
}

#[test]
fn the_lock_keeps_a_second_writer_out() {
    // WRITE-17: while a second zendo holds the lock of the file, the write waits; it goes when
    // the lock goes, and a lock that is held too long fails the write, which changes nothing.
    let (d, locks) = dirs("second-writer");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    let held = lock(&locks, &file).unwrap();
    let (path, folder, waited) = (file.clone(), locks.clone(), Instant::now());
    let writer = waits(move || in_place(&folder, &path, "two"));
    assert_eq!(text(&file), "one");
    drop(held);
    writer.join().unwrap().unwrap();
    assert!(waited.elapsed() >= Duration::from_millis(150));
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
    assert!(File::open(&file).unwrap().try_lock().is_ok(), "the file of the user has no lock");
    drop(held);
    assert_eq!(names(&locks).len(), 1, "one lock file, in the folder of the locks");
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
    writer.join().unwrap().unwrap();
    assert_eq!(text(&file), "three");
}

#[test]
fn a_link_and_its_target_have_one_lock() {
    // WRITE-17: a write through a link waits for the lock of the file that the link names.
    let (d, locks) = dirs("link");
    let file = d.join("note.md");
    fs::write(&file, "one").unwrap();
    std::os::unix::fs::symlink("note.md", d.join("link.md")).unwrap();
    let held = lock(&locks, &file).unwrap();
    let (path, folder) = (d.join("link.md"), locks.clone());
    let writer = waits(move || in_place(&folder, &path, "two"));
    drop(held);
    writer.join().unwrap().unwrap();
    assert_eq!(text(&file), "two");
}

#[test]
fn two_lock_folders_do_not_share_a_lock() {
    // WRITE-17, AGENTS.md (Tests): each test, and each runtime, names its folder of the lock
    // files. Two writers of a file with one name in two folders, each with its lock folder, do
    // not wait for each other, and each lock file is in its own lock folder.
    let ((one, one_locks), (two, two_locks)) = (dirs("folders-one"), dirs("folders-two"));
    let held = lock(&one_locks, &one.join("a.md")).unwrap();
    let started = Instant::now();
    in_place(&two_locks, &two.join("a.md"), "two").unwrap();
    assert!(started.elapsed() < Duration::from_millis(500), "the write waited for the lock of another folder");
    drop(held);
    in_place(&one_locks, &one.join("a.md"), "one").unwrap();
    assert_eq!((text(&one.join("a.md")), text(&two.join("a.md"))), ("one".to_string(), "two".to_string()));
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
    assert_eq!(reader.join().unwrap(), b"the new text");
}
