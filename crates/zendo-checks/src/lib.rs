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

/// The path `path` from the root of the repository; an absolute path stays as it is. A path of
/// `src` that the root package does not hold is the file of the crate of `MEMBER_SRCS` that holds
/// it (ADR 0049), so that a check names each file of the app by its path in `src`
/// (`in_app_src`): `src/core/app/mod.rs` is `crates/zendo-core/src/core/app/mod.rs`.
pub fn at(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    let rooted = root().join(path);
    if rooted.exists() {
        return rooted;
    }
    let rest = path.strip_prefix("src").ok();
    let held = rest.and_then(|rest| {
        MEMBER_SRCS
            .iter()
            .map(|src| root().join(src).join(rest))
            .find(|held| held.exists())
    });
    held.unwrap_or(rooted)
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

/// The source folders of the crates of the app below the root package (ADR 0049), from the top
/// layer down: the runtime, the platform, the core and base. Their modules keep the paths that
/// they have in the root crate (`runtime`, `setup` without doctor and the other modules of IO;
/// `runtime::platform`, `atomic`; `core`, `responsiveness`; `core::shared`, `text`, `keys`,
/// `testing`), so that each folder stands for `src`: `crates/zendo-base/src/core/shared.rs` is the
/// file `src/core/shared.rs` of the app. A folder that two crates hold, as `src/core` or
/// `src/runtime`, is the one of the higher crate for `at`.
pub const MEMBER_SRCS: [&str; 4] = [
    "crates/zendo-runtime/src",
    "crates/zendo-platform/src",
    "crates/zendo-core/src",
    "crates/zendo-base/src",
];

/// The folders of the app that hold the folder `folder` of `src` (such as `src/core` or
/// `src/text`): the one of the root crate, then the one of each crate of `MEMBER_SRCS`, each where
/// it is there. A check that reads a folder of `src` reads each of them, so that no file of a
/// member crate leaves it.
pub fn app_folders(folder: &str) -> Vec<PathBuf> {
    let rest = folder.strip_prefix("src").unwrap_or(folder);
    let members = MEMBER_SRCS
        .iter()
        .map(|src| PathBuf::from(format!("{src}{rest}")));
    [PathBuf::from(folder)]
        .into_iter()
        .filter(|path| root().join(path).exists())
        .chain(members.filter(|path| root().join(path).exists()))
        .collect()
}

/// The path of `file` in `src` of the app: a file of a crate of `MEMBER_SRCS` is the file of `src`
/// that it stands for; any other path stays as it is.
pub fn in_app_src(file: &Path) -> PathBuf {
    MEMBER_SRCS
        .iter()
        .find_map(|src| file.strip_prefix(src).ok())
        .map_or_else(|| file.to_path_buf(), |rest| Path::new("src").join(rest))
}
