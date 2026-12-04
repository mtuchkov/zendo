//! AGENTS.md, Tests (D27-6): a second run of a test waits for the first.
use super::*;

// AGENTS.md, Tests (D27-6): a second run of the same test, as in another process, waits for the
// first one to end before it cleans the folder; a second call in the same test does not wait.
#[test]
fn a_second_run_of_a_test_waits_for_the_first() {
    use std::sync::mpsc::{RecvTimeoutError, channel};
    use std::time::Duration;
    let (held, end) = (channel(), channel::<()>());
    let first = std::thread::spawn(move || {
        let dir = folder("lock");
        assert_eq!(folder("lock"), dir, "a second call in the test");
        std::fs::write(dir.join("in use"), "").unwrap();
        held.0.send(dir).unwrap();
        end.1.recv().unwrap();
    });
    let dir = held.1.recv().unwrap();
    let got = channel();
    let second = std::thread::spawn(move || got.0.send(folder("lock").join("in use").exists()).unwrap());
    assert_eq!(got.1.recv_timeout(Duration::from_millis(300)), Err(RecvTimeoutError::Timeout), "the second run waits");
    assert!(dir.join("in use").exists(), "the files of the first run stay while it runs");
    end.0.send(()).unwrap();
    first.join().unwrap();
    assert_eq!(got.1.recv_timeout(Duration::from_secs(30)), Ok(false), "the second run goes on after the first, in a clean folder");
    second.join().unwrap();
}

// AGENTS.md, Tests (D27-8): the lock of the folder of a test is in one folder of the locks of the
// checkout, not beside the folder.
#[test]
fn the_lock_of_a_folder_is_in_the_folder_of_the_locks() {
    let mut beside = std::env::temp_dir().join(format!("zendo-tea-demo-lock-place-{:016x}", checkout())).into_os_string();
    beside.push(".lock");
    // A lock beside the folder that an older run of the test left.
    let _ = std::fs::remove_file(&beside);
    let dir = folder("lock-place");
    assert!(!PathBuf::from(beside).exists(), "no lock beside the folder");
    assert!(lock_of(&dir).exists() && lock_of(&dir).parent().is_some_and(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("zendo-test-locks-"))));
}
