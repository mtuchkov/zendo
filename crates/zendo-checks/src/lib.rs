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

/// The source folder of the crate `zendo-base` (ADR 0049). Its modules keep the paths that they
/// have in the root crate (`core::shared`, `text`, `keys`, `testing`), so that its folder stands
/// for `src`: `crates/zendo-base/src/core/shared.rs` is the file `src/core/shared.rs` of the app.
pub const BASE_SRC: &str = "crates/zendo-base/src";

/// The folders of the app that hold the folder `folder` of `src` (such as `src/core` or
/// `src/text`): the one of the root crate, then the one of base, each where it is there. A check
/// that reads a folder of `src` reads each of them, so that no file of base leaves it.
pub fn app_folders(folder: &str) -> Vec<PathBuf> {
    let rest = folder.strip_prefix("src").unwrap_or(folder);
    [
        PathBuf::from(folder),
        PathBuf::from(format!("{BASE_SRC}{rest}")),
    ]
    .into_iter()
    .filter(|path| at(path).exists())
    .collect()
}

/// The path of `file` in `src` of the app: a file of base is the file of `src` that it stands
/// for; any other path stays as it is.
pub fn in_app_src(file: &Path) -> PathBuf {
    file.strip_prefix(BASE_SRC)
        .map_or_else(|_| file.to_path_buf(), |rest| Path::new("src").join(rest))
}
