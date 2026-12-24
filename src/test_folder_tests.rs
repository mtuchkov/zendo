//! AGENTS.md, Tests: a test removes its folder at its end and the leftovers of an interrupted
//! earlier run at its start.
use super::{PathBuf, TAKEN, lock_of, locks, own, real_parent, tag, temp, waits_for};
use crate::testing::waits;
use std::os::unix::fs as unix_fs;
use std::path::Path;
use std::thread::Builder;
use std::{env, fs as std_fs};

/// Make `dir` a git repository as git sees one, with no program: a `.git` folder with `HEAD`,
/// `objects` and `refs` (ZENDO-8). The tests of each layer make their repositories so.
pub(crate) fn make_repo(dir: &Path) {
    let git = dir.join(".git");
    std_fs::create_dir_all(git.join("objects")).unwrap();
    std_fs::create_dir_all(git.join("refs")).unwrap();
    std_fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
}

// The name of a folder is the same in each run, so the start of a test finds what an earlier
// run left; the end of the test, here the end of its thread, removes the folder, also after a
// failure.
#[test]
fn a_test_removes_what_an_earlier_run_left_and_its_folder_at_its_end() {
    let run = |fails: bool| {
        Builder::new()
            .name("a test of the folders".into())
            .spawn(move || {
                let dir = temp("zendo-test-folder");
                let left = dir.join("left").exists();
                std_fs::create_dir_all(&dir).unwrap();
                std_fs::write(dir.join("left"), "").unwrap();
                assert_eq!(
                    temp("zendo-test-folder"),
                    dir,
                    "the same folder for the same test"
                );
                assert!(
                    dir.join("left").exists(),
                    "a second call in the test removes nothing"
                );
                assert!(!fails, "the test fails");
                (dir, left)
            })
    };
    let (dir, left) = run(false).unwrap().join().unwrap();
    assert!(
        !left && !dir.exists(),
        "the end of the test removes its folder"
    );
    // An interrupted run leaves its folder: no end of the test ran.
    std_fs::create_dir_all(&dir).unwrap();
    std_fs::write(dir.join("left"), "").unwrap();
    TAKEN.lock().unwrap().as_mut().unwrap().remove(&dir);
    let (again, left) = run(false).unwrap().join().unwrap();
    assert_eq!(again, dir, "the next run has the same folder");
    assert!(
        !left,
        "the start of the test removes what the earlier run left"
    );
    TAKEN.lock().unwrap().as_mut().unwrap().remove(&dir);
    assert!(run(true).unwrap().join().is_err(), "the test failed");
    assert!(!dir.exists(), "a test that fails removes its folder too");
}

// Two tests, and the same test in two checkouts or two test programs, have folders of their own.
#[test]
fn each_test_has_a_number_of_its_own() {
    let of = |name: &str| {
        Builder::new()
            .name(name.into())
            .spawn(tag)
            .unwrap()
            .join()
            .unwrap()
    };
    assert_eq!(of("one"), of("one"));
    assert_ne!(of("one"), of("two"));
}

// AGENTS.md, Tests (D27-6): a second run of the same test, as in another process, waits for the
// first one to end before it takes the folder: the start of the second run removes nothing that
// the first one still uses.
#[test]
fn a_second_run_of_a_test_waits_for_the_first() {
    use std::sync::mpsc::{TryRecvError, channel};
    let name = "a test of the lock";
    let (held, end) = (channel(), channel::<()>());
    let first = Builder::new().name(name.into()).spawn(move || {
        let dir = temp("zendo-test-lock");
        std_fs::create_dir_all(&dir).unwrap();
        std_fs::write(dir.join("in use"), "").unwrap();
        held.0.send(dir).unwrap();
        end.1.recv().unwrap();
    });
    let dir = held.1.recv().unwrap();
    // A run in another process: the folder is not taken there.
    TAKEN.lock().unwrap().as_mut().unwrap().remove(&dir);
    let got = channel();
    let second = Builder::new().name(name.into()).spawn(move || {
        let dir = temp("zendo-test-lock");
        got.0.send(dir.join("in use").exists()).unwrap();
    });
    // The lock of the folder holds the second run back: it waits for that lock, so it has sent
    // nothing.
    waits::wait_until("the second run waits for the lock of the folder", || {
        waits_for(&lock_of(&dir))
    });
    assert_eq!(
        got.1.try_recv(),
        Err(TryRecvError::Empty),
        "the second run waits"
    );
    assert!(
        dir.join("in use").exists(),
        "the files of the first run stay while it runs"
    );
    end.0.send(()).unwrap();
    first.unwrap().join().unwrap();
    assert_eq!(
        got.1.recv_timeout(waits::WITHIN),
        Ok(false),
        "the second run goes on after the first, in a clean folder"
    );
    second.unwrap().join().unwrap();
}

// AGENTS.md, Tests (D27-8): the lock of a folder of a test is a file in one folder of the locks of
// the checkout, not a file beside the folder in the temporary folder of the system.
#[test]
fn the_locks_of_a_checkout_are_in_one_folder() {
    let (dir, lock) = Builder::new()
        .name("a test of the place of the locks".into())
        .spawn(|| {
            let dir = env::temp_dir().join(format!("zendo-test-lock-place-{:016x}", tag()));
            // A lock beside the folder that an older run of the test left.
            let _ = std_fs::remove_file(format!("{}.lock", dir.display()));
            let real = real_parent(dir.clone());
            assert_eq!(temp("zendo-test-lock-place"), real);
            (dir, lock_of(&real))
        })
        .unwrap()
        .join()
        .unwrap();
    let mut beside = dir.into_os_string();
    beside.push(".lock");
    assert!(!PathBuf::from(beside).exists(), "no lock beside the folder");
    assert!(
        lock.exists() && lock.parent() == Some(locks().as_path()),
        "the lock in the folder of the locks: {lock:?}"
    );
    assert_eq!(locks().parent(), Some(env::temp_dir().as_path()));
    assert!(
        locks()
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("zendo-test-locks-"))
    );
}

// AGENTS.md, Tests (D27-6): a folder whose parent is not there yet, as at the first run, also
// comes by its real path, so two runs through a linked folder take the lock of one path.
#[test]
fn a_folder_under_a_new_parent_comes_by_its_real_path() {
    let (real, link) = Builder::new()
        .name("a test of a new parent behind a link".into())
        .spawn(|| {
            let base = temp("zendo-test-new-parent");
            let (real, link) = (base.join("real"), base.join("link"));
            std_fs::create_dir_all(&real).unwrap();
            unix_fs::symlink(&real, &link).unwrap();
            assert_eq!(
                own(link.join("new/folder")),
                real.join("new/folder"),
                "the path in the real parent"
            );
            assert!(real.join("new").is_dir(), "the parent is made");
            (real, link)
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(
        !real.exists() && std_fs::symlink_metadata(&link).is_err(),
        "the end of the test removes its folders"
    );
}
