//! A folder for the files of one test.

use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::path::PathBuf;

/// A clean folder for the test `name`. Its name holds no process id, so this setup step removes
/// what an interrupted earlier run of the same test left behind. It holds a number of the
/// checkout, so the same test in a second checkout, such as the worktree of a zendo session, has
/// a folder of its own.
pub fn folder(name: &str) -> PathBuf {
    let checkout = BuildHasherDefault::<DefaultHasher>::default().hash_one(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("zendo-tea-demo-{name}-{checkout:016x}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
