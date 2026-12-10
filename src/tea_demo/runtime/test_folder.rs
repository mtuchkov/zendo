//! A folder for the files of one test.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::path::{Path, PathBuf};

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
    let dir = std::env::temp_dir().join(format!("zendo-tea-demo-{name}-{:016x}", checkout()));
    if !LOCKS.with_borrow(|locks| locks.contains_key(&dir)) {
        let name = lock_of(&dir);
        std::fs::create_dir_all(name.parent().unwrap()).unwrap();
        let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(name).unwrap();
        lock.lock().unwrap();
        LOCKS.with_borrow_mut(|locks| locks.insert(dir.clone(), lock));
    }
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The number of the checkout.
fn checkout() -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(env!("CARGO_MANIFEST_DIR"))
}

/// The lock file of the folder `dir`, in the folder of the locks of the checkout.
fn lock_of(dir: &Path) -> PathBuf {
    let locks = std::env::temp_dir().join(format!("zendo-test-locks-{:016x}", checkout()));
    locks.join(format!("{:016x}.lock", BuildHasherDefault::<DefaultHasher>::default().hash_one(dir)))
}

#[cfg(test)]
#[path = "test_folder_tests.rs"]
mod tests;
