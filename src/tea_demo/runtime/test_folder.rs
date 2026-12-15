//! A folder for the files of one test, and the wait of a test for another thread. The demo has
//! its own: it uses no zendo code (TEA-1).

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

/// The deadline of a wait of a test for another thread: far above its time, also on a loaded
/// machine.
pub const WITHIN: Duration = Duration::from_secs(30);

/// Waits until `done` holds, trying again each 10 ms, at most `WITHIN`; the failure names `what`.
pub fn wait_until(what: &str, done: impl Fn() -> bool) {
    let end = Instant::now() + WITHIN;
    while !done() {
        assert!(Instant::now() < end, "not within {WITHIN:?}: {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

thread_local! {
    /// The locks of the folders of the test of this thread, held until the test ends.
    static LOCKS: RefCell<HashMap<PathBuf, File>> = RefCell::default();
}

/// A clean folder for the test `name`. Its name holds no process id, so this setup step removes
/// what an interrupted earlier run of the same test left behind. It holds a number of the
/// checkout, so the same test in a second checkout, such as the worktree of a zendo session, has
/// a folder of its own. A lock of it, held until the test ends, makes a second run of the same
/// test, in another process, wait for the first before it cleans the folder. The locks of a
/// checkout are files in one folder of their own (D27-8).
pub fn folder(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("zendo-tea-demo-{name}-{:016x}", checkout()));
    if !LOCKS.with_borrow(|locks| locks.contains_key(&dir)) {
        let name = lock_of(&dir);
        fs::create_dir_all(name.parent().unwrap()).unwrap();
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&name)
            .unwrap();
        if lock.try_lock().is_err() {
            wait_for(&lock, name);
        }
        LOCKS.with_borrow_mut(|locks| locks.insert(dir.clone(), lock));
    }
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The lock files that a thread of this process found held by another run and waits for.
static WAITING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Takes the lock `lock` at `name`, which another run holds, when that run lets it go; while the
/// thread waits, the test sees it in `WAITING`.
fn wait_for(lock: &File, name: PathBuf) {
    let waiting = || WAITING.lock().unwrap_or_else(PoisonError::into_inner);
    waiting().push(name.clone());
    let locked = lock.lock();
    waiting().retain(|w| *w != name);
    locked.unwrap();
}

/// The number of the checkout.
fn checkout() -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(env!("CARGO_MANIFEST_DIR"))
}

/// The lock file of the folder `dir`, in the folder of the locks of the checkout.
fn lock_of(dir: &Path) -> PathBuf {
    let locks = env::temp_dir().join(format!("zendo-test-locks-{:016x}", checkout()));
    locks.join(format!(
        "{:016x}.lock",
        BuildHasherDefault::<DefaultHasher>::default().hash_one(dir)
    ))
}

#[cfg(test)]
#[path = "test_folder_tests.rs"]
mod tests;
