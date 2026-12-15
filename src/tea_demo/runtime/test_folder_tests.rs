//! AGENTS.md, Tests (D27-6): a second run of a test waits for the first.
use super::{Path, PathBuf, WAITING, WITHIN, checkout, folder, lock_of, wait_until};
use std::sync::PoisonError;
use std::{env, fs, thread};

// AGENTS.md, Tests (D27-6): a second run of the same test, as in another process, waits for the
// first one to end before it cleans the folder; a second call in the same test does not wait.
#[test]
fn a_second_run_of_a_test_waits_for_the_first() {
    use std::sync::mpsc::{TryRecvError, channel};
    let (held, end) = (channel(), channel::<()>());
    let first = thread::spawn(move || {
        let dir = folder("lock");
        assert_eq!(folder("lock"), dir, "a second call in the test");
        fs::write(dir.join("in use"), "").unwrap();
        held.0.send(dir).unwrap();
        end.1.recv().unwrap();
    });
    let dir = held.1.recv().unwrap();
    let got = channel();
    let second = thread::spawn(move || got.0.send(folder("lock").join("in use").exists()).unwrap());
    // The lock of the folder holds the second run back: it waits for that lock, so it has sent
    // nothing.
    wait_until("the second run waits for the lock of the folder", || {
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
    first.join().unwrap();
    assert_eq!(
        got.1.recv_timeout(WITHIN),
        Ok(false),
        "the second run goes on after the first, in a clean folder"
    );
    second.join().unwrap();
}

/// True while a thread of this process waits for the lock file `lock`, which another run holds:
/// the lock holds the thread back.
fn waits_for(lock: &Path) -> bool {
    WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .any(|w| w == lock)
}

// AGENTS.md, Tests (D27-8): the lock of the folder of a test is in one folder of the locks of the
// checkout, not beside the folder.
#[test]
fn the_lock_of_a_folder_is_in_the_folder_of_the_locks() {
    let mut beside = env::temp_dir()
        .join(format!("zendo-tea-demo-lock-place-{:016x}", checkout()))
        .into_os_string();
    beside.push(".lock");
    // A lock beside the folder that an older run of the test left.
    let _ = fs::remove_file(&beside);
    let dir = folder("lock-place");
    assert!(!PathBuf::from(beside).exists(), "no lock beside the folder");
    assert!(
        lock_of(&dir).exists()
            && lock_of(&dir).parent().is_some_and(|p| p
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("zendo-test-locks-")))
    );
}
