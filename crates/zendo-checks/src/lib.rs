//! The checks of the repository (ADR 0049): the test program `governance` of this crate. This
//! library finds the files that the checks read.
use std::fs;
use std::path::{Path, PathBuf};

/// The root of the repository, two folders above this crate: each check finds each file from it.
pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the crate of the checks is in crates/ of the repository")
}

/// The path `path` from the root of the repository; an absolute path stays as it is.
pub fn at(path: impl AsRef<Path>) -> PathBuf {
    root().join(path)
}

/// The folder of each crate of the workspace, by its path from the root: the root package (an
/// empty path) and each folder of `crates/`, sorted.
pub fn crates() -> Vec<PathBuf> {
    let mut members: Vec<PathBuf> = fs::read_dir(at("crates"))
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.path().join("Cargo.toml").is_file())
                .map(|entry| Path::new("crates").join(entry.file_name()))
                .collect()
        })
        .unwrap_or_default();
    members.sort();
    members.insert(0, PathBuf::new());
    members
}

/// The folder `folder` (such as `src` or `tests`) of each crate of the workspace that has one, by
/// its path from the root: `src`, then `crates/<name>/src` for each crate.
pub fn folders(folder: &str) -> Vec<PathBuf> {
    crates()
        .into_iter()
        .map(|krate| krate.join(folder))
        .filter(|path| at(path).is_dir())
        .collect()
}
