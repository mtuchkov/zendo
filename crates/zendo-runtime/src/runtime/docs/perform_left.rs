//! The folders of deletes that did not finish (FILES-151): the delete of a folder moves it aside to
//! `.<name>.zendo-delete-<pid>-<n>` before its removal, and a crash in between leaves it there.
//! Here the disk is read for them; the core decides, and `perform_files` moves one back.
use crate::board;
use crate::core::shared::library_io::{Left, LeftDelete, News};
use crate::procs;
use std::path::{Path, PathBuf};
use std::{fs, process};

/// The words in the hidden name of a folder of a delete, between its name and its process.
const ASIDE: &str = ".zendo-delete-";

/// The folders of deletes that did not finish under `roots`, at any depth, with whether a process
/// of their number runs, which may still delete them, and whether their name is free. The walk
/// skips what git ignores, and goes into no such folder.
pub(in crate::runtime) fn found(roots: &[PathBuf]) -> News {
    let left = roots.iter().flat_map(|root| under(root)).collect();
    News::Left(Left::Found(left))
}

/// The folders of deletes that did not finish under `root`.
fn under(root: &Path) -> Vec<LeftDelete> {
    let mut walk = ignore::WalkBuilder::new(root);
    walk.hidden(false)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .require_git(false)
        .filter_entry(|entry| {
            let inside = entry.path().parent().and_then(left_of).is_some();
            !inside && entry.file_name() != ".git"
        });
    let dirs = walk.build().flatten();
    let dirs = dirs.filter(|entry| entry.file_type().is_some_and(|kind| kind.is_dir()));
    dirs.filter_map(|entry| left_of(entry.path())).collect()
}

/// The folder `aside` as a folder of a delete that did not finish: `.<name>.zendo-delete-<pid>-<n>`.
fn left_of(aside: &Path) -> Option<LeftDelete> {
    let hidden = aside.file_name()?.to_str()?.strip_prefix('.')?;
    let (name, numbers) = hidden.rsplit_once(ASIDE)?;
    let (pid, n) = numbers.split_once('-')?;
    let pid: u32 = pid.parse().ok()?;
    n.parse::<u32>().ok()?;
    let path = aside.with_file_name(name);
    let running =
        pid == process::id() || runs_as_zendo(board::proc_there(pid), || procs::name(pid));
    Some(LeftDelete {
        aside: aside.to_path_buf(),
        free: fs::symlink_metadata(&path).is_err(),
        path,
        running,
    })
}

/// A process that may still delete its folder, from whether it is `there` and its `name`: a
/// process of the number whose program is zendo, or whose name zendo cannot read, or a process of
/// another user (`there` none), whom zendo may not see. Another program that has the number now
/// does not count.
fn runs_as_zendo(there: Option<bool>, name: impl FnOnce() -> Option<String>) -> bool {
    match there {
        None => true,
        Some(false) => false,
        Some(true) => name().is_none_or(|name| name.contains("zendo")),
    }
}

#[cfg(test)]
#[path = "perform_left_tests.rs"]
mod tests;
