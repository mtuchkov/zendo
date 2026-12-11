//! AGENTS.md, Tests (D27-6): a second run of a test waits for the first.
use super::*;

// AGENTS.md, Tests (D27-6): a second run of the same test, as in another process, waits for the
// first one to end before it cleans the folder; a second call in the same test does not wait.
#[test]
fn a_second_run_of_a_test_waits_for_the_first() {
    use std::sync::mpsc::{TryRecvError, channel};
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
    // The lock of the folder holds the second run back: it waits for that lock, so it has sent
    // nothing.
    wait_until("the second run waits for the lock of the folder", || waits_for(&lock_of(&dir)));
    assert_eq!(got.1.try_recv(), Err(TryRecvError::Empty), "the second run waits");
    assert!(dir.join("in use").exists(), "the files of the first run stay while it runs");
    end.0.send(()).unwrap();
    first.join().unwrap();
    assert_eq!(got.1.recv_timeout(WITHIN), Ok(false), "the second run goes on after the first, in a clean folder");
    second.join().unwrap();
}

/// True when a thread of this process waits for a lock of the file `lock`: the lock holds it back.
/// It reads the list of the locks of the system, `/proc/locks` of Linux (the tests and CI run on
/// Linux): a waiter is a line `N: -> FLOCK ADVISORY WRITE <pid> <major>:<minor>:<inode> ...`,
/// with the pid of this process and the device and the inode of the file. On btrfs the device
/// of a file is the one of its subvolume, which `/proc/locks` does not show: the tests run on
/// ext4 and xfs. The demo has its own
/// copy of `testing::waits::lock_waits` of zendo: it uses no zendo code (TEA-1).
fn waits_for(lock: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(file) = std::fs::metadata(lock) else { return false };
    let (dev, pid) = (file.dev(), std::process::id().to_string());
    // The major and the minor number of a device number of Linux.
    let (major, minor) = (((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff), (dev & 0xff) | ((dev >> 12) & 0xffff_ff00));
    let place = format!("{major:02x}:{minor:02x}:{}", file.ino());
    let locks = std::fs::read_to_string("/proc/locks").unwrap_or_default();
    locks.lines().map(|line| line.split_whitespace().collect::<Vec<_>>()).any(|words| words.get(1) == Some(&"->") && words.get(5) == Some(&pid.as_str()) && words.get(6) == Some(&place.as_str()))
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
