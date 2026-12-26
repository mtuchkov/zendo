//! The files of a submodule in the worktree changed view and in the delta, against the commit of
//! the submodule that the base records: its gitlink (FILES-111 to FILES-115). Git runs away from
//! the UI loop: only the scan of the changes and the read of a base call it.
use super::tree_git::changes_at;
use crate::core::shared::tree::worktree::Change;
use crate::setup::sync::git;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Git in a submodule gets this long.
const LIMIT: Duration = Duration::from_secs(5);
/// The mode of git for a submodule in a tree: a gitlink.
pub(crate) const GITLINK: &str = "160000";

/// A changed or new submodule of a diff, with the commit that the base records for it: none for a
/// submodule that the base does not have (FILES-114).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::runtime) struct Link {
    pub rel: PathBuf,
    pub base: Option<String>,
}

impl Link {
    /// The link of a line of `git diff --raw` with the modes `old` and `new`, the old id `id`, and
    /// the path `rel`: a submodule that was one at the base and is one now, or a new one. A
    /// deleted submodule and a folder that became one are no link: they stay one row (FILES-115).
    pub(in crate::runtime) fn of(old: &str, new: &str, id: &str, rel: &str) -> Option<Link> {
        let base = match (old, new) {
            (GITLINK, GITLINK) => Some(id.to_string()),
            ("000000", GITLINK) => None,
            _ => return None,
        };
        Some(Link {
            rel: rel.into(),
            base,
        })
    }
}

/// The id of the empty tree in the repository `dir`, whatever its hash: the base of a submodule
/// that the base of its checkout does not have (FILES-114).
pub(in crate::runtime) fn empty_tree(dir: &Path) -> Result<String, String> {
    git(dir, &["hash-object", "-t", "tree", "--stdin"], LIMIT)
}

/// A submodule whose files git can list: its folder has its repository.
fn checked_out(sub: &Path) -> bool {
    sub.join(".git").exists()
}

/// The changes `found` of the checkout `dir`, with the files of each submodule of `links` in place
/// of its row (FILES-111). A submodule that is not checked out, or whose repository cannot tell
/// its changes, as when it lacks the recorded commit, stays one row (FILES-115).
pub(in crate::runtime) fn expand(dir: &Path, found: Vec<Change>, links: Vec<Link>) -> Vec<Change> {
    let mut opened: HashMap<PathBuf, Vec<Change>> =
        links.into_iter().filter_map(|l| opened(dir, l)).collect();
    found
        .into_iter()
        .flat_map(|c| opened.remove(&c.rel).unwrap_or_else(|| vec![c]))
        .collect()
}

/// The changes of the files of the submodule of `link`, under its folder.
fn opened(dir: &Path, link: Link) -> Option<(PathBuf, Vec<Change>)> {
    let sub = dir.join(&link.rel);
    let inner = checked_out(&sub)
        .then(|| changes_at(&sub, link.base.as_deref()).ok())
        .flatten()?;
    let under = inner.into_iter().map(|c| c.under(&link.rel)).collect();
    Some((link.rel, under))
}

/// The outermost submodule of the checkout `dir` that holds the file `rel`: its folder and the
/// path of the file in it (FILES-112). A folder with a repository of its own counts; the commit
/// that is read tells whether it records a submodule there. A folder that ends in `.` or `..`, or
/// is empty, is no submodule: `./a.md` names the checkout itself; a path with `..` is read as
/// before, as it may leave the submodule.
pub(crate) fn holder(dir: &Path, rel: &str) -> Option<(String, String)> {
    if rel.split('/').any(|s| s == "..") {
        return None;
    }
    let mut splits = rel
        .match_indices('/')
        .map(|(i, _)| (&rel[..i], &rel[i + 1..]));
    let named = |outer: &str| !matches!(outer.rsplit('/').next(), Some("" | "."));
    splits
        .find(|(outer, _)| named(outer) && checked_out(&dir.join(outer)))
        .map(|(o, r)| (o.to_string(), r.to_string()))
}

#[cfg(test)]
#[path = "tree_git_submodule_tests.rs"]
mod tests;
