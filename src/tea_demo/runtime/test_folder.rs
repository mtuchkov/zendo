//! A folder for the files of one test.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::path::PathBuf;

thread_local! {
    /// The locks of the folders of the test of this thread, held until the test ends.
    static LOCKS: RefCell<HashMap<PathBuf, File>> = RefCell::default();
}

/// A clean folder for the test `name`. Its name holds no process id, so this setup step removes
/// what an interrupted earlier run of the same test left behind. It holds a number of the
/// checkout, so the same test in a second checkout, such as the worktree of a zendo session, has
/// a folder of its own. A lock beside it, held until the test ends, makes a second run of the same
/// test, in another process, wait for the first before it cleans the folder.
pub fn folder(name: &str) -> PathBuf {
    let checkout = BuildHasherDefault::<DefaultHasher>::default().hash_one(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("zendo-tea-demo-{name}-{checkout:016x}"));
    if !LOCKS.with_borrow(|locks| locks.contains_key(&dir)) {
        let mut name = dir.clone().into_os_string();
        name.push(".lock");
        let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(name).unwrap();
        lock.lock().unwrap();
        LOCKS.with_borrow_mut(|locks| locks.insert(dir.clone(), lock));
    }
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(test)]
#[path = "test_folder_tests.rs"]
mod tests;
