//! What zendo takes for a git repository: the rules of git, read from the files of git with no
//! program (ZENDO-8, ZENDO-9). The manual of git has the rules: `gitrepository-layout(5)` for the
//! git directory and the `.git` file, and "Environment Variables" of `git(1)` for
//! `GIT_CEILING_DIRECTORIES` and `GIT_DISCOVERY_ACROSS_FILESYSTEM`.

use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::{env, fs, iter};

/// The limits of the search for a repository, which git reads from its environment (ZENDO-9).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    /// The folders of `GIT_CEILING_DIRECTORIES`: the search does not go up into them.
    pub ceilings: Vec<PathBuf>,
    /// `GIT_DISCOVERY_ACROSS_FILESYSTEM`: the search goes on to another file system.
    pub across_filesystems: bool,
}

impl Limits {
    /// The limits of this process.
    pub fn from_env() -> Self {
        Self::parse(
            env::var_os("GIT_CEILING_DIRECTORIES").as_deref(),
            env::var_os("GIT_DISCOVERY_ACROSS_FILESYSTEM").as_deref(),
        )
    }

    /// The limits from the values of the two variables. A ceiling is an absolute path; a ceiling
    /// that is a link counts as the folder that it names, but not after an empty entry of the list.
    pub fn parse(ceilings: Option<&OsStr>, across: Option<&OsStr>) -> Self {
        let mut resolve = true;
        let mut list = Vec::new();
        for entry in ceilings.map(env::split_paths).into_iter().flatten() {
            if entry.as_os_str().is_empty() {
                resolve = false;
            } else if entry.is_absolute() {
                list.push(if resolve {
                    entry.canonicalize().unwrap_or(entry)
                } else {
                    entry
                });
            }
        }
        let on = |v: &OsStr| {
            matches!(
                v.to_string_lossy().to_ascii_lowercase().as_str(),
                "true" | "yes" | "on" | "1"
            )
        };
        Limits {
            ceilings: list,
            across_filesystems: across.is_some_and(on),
        }
    }

    fn is_ceiling(&self, folder: &Path) -> bool {
        !self.ceilings.is_empty() && {
            let real = folder.canonicalize();
            self.ceilings
                .iter()
                .any(|c| c == folder || real.as_ref().is_ok_and(|r| c == r))
        }
    }
}

/// The git directory of the repository whose work tree is `folder`: its `.git` folder, or the
/// folder that its `.git` file names. None when git would not take it: the directory needs a valid
/// `HEAD`, and `objects` and `refs` in it or in its common directory (ZENDO-8).
pub fn git_dir(folder: &Path) -> Option<PathBuf> {
    let dot = folder.join(".git");
    let dir = if dot.is_dir() {
        dot
    } else {
        let text = fs::read_to_string(&dot).ok()?;
        folder.join(text.lines().find_map(|l| l.strip_prefix("gitdir:"))?.trim())
    };
    let common = fs::read_to_string(dir.join("commondir"))
        .map_or_else(|_| dir.clone(), |c| dir.join(c.trim()));
    (head_is_valid(&dir.join("HEAD"))
        && common.join("objects").is_dir()
        && common.join("refs").is_dir())
    .then_some(dir)
}

/// `HEAD` is one that git takes: a link, a reference to a name in `refs/`, or the hash of a commit.
fn head_is_valid(head: &Path) -> bool {
    if head.is_symlink() {
        return true;
    }
    let Ok(text) = fs::read_to_string(head) else {
        return false;
    };
    let text = text.trim_end();
    let hash = matches!(text.len(), 40 | 64) && text.bytes().all(|b| b.is_ascii_hexdigit());
    hash || text
        .strip_prefix("ref:")
        .is_some_and(|name| name.trim_start().starts_with("refs/"))
}

/// `folder` is the work tree of a git repository (ZENDO-8).
pub fn is_repo(folder: &Path) -> bool {
    git_dir(folder).is_some()
}

/// The repository of `start`: the nearest folder at or above it that is a repository, within the
/// limits of this process (ZENDO-9).
pub fn root(start: &Path) -> Option<PathBuf> {
    root_within(start, &Limits::from_env())
}

/// The repository of `start` within `limits`. The start folder is always read; a folder above it
/// is not read when it is a ceiling, or on another file system that the limits do not allow.
pub fn root_within(start: &Path, limits: &Limits) -> Option<PathBuf> {
    let device = device(start);
    let allowed = |p: &Path| {
        !limits.is_ceiling(p) && (limits.across_filesystems || self::device(p) == device)
    };
    let above = start.ancestors().skip(1).take_while(|p| allowed(p));
    iter::once(start)
        .chain(above)
        .find(|p| is_repo(p))
        .map(Path::to_path_buf)
}

/// The file system of `path`; None when it cannot be read, and where zendo cannot tell.
fn device(path: &Path) -> Option<u64> {
    #[cfg(unix)]
    {
        MetadataExt::dev(&fs::metadata(path).ok()?).into()
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        None
    }
}

#[cfg(test)]
#[path = "repo_tests.rs"]
pub(crate) mod tests;
