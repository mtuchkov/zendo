//! The paths of the worktrees of the agent sessions, `.worktrees/<id>` (SESSIONS-21): the data of
//! the file tree is `core::shared::tree::worktree`, the worktree on the disk `docs::tree::worktree`.
use super::paths::lexical;
use std::path::{Path, PathBuf};

/// The folder of the worktree of agent session `n`, from the repo root: the id of the session is the
/// number of its worktree (SESSIONS-23).
pub fn rel(n: usize) -> PathBuf {
    Path::new(".worktrees").join(n.to_string())
}

/// `.worktrees/3/src/main.rs` → (`.worktrees/3`, `src/main.rs`); `None` outside a worktree.
pub fn split(rel: &str) -> Option<(&str, &str)> {
    let id = rel.strip_prefix(".worktrees/")?.split('/').next()?;
    let end = ".worktrees/".len() + id.len();
    Some((&rel[..end], rel.get(end + 1..).filter(|r| !r.is_empty())?))
}

/// `.worktrees/3/src/main.rs` → `src/main.rs`, for the top line (FILES-34); any other path as it is.
pub fn in_worktree(rel: &str) -> String {
    split(rel).map_or_else(|| rel.to_string(), |(_, rest)| rest.to_string())
}

/// The path of the file `p` of the repository `root` without its worktree, in its lexical form:
/// `.worktrees/1/docs/a.md` → `docs/a.md`. None outside the repository, also for a path that
/// leaves it through `..` (FILES-38, FILES-48).
pub fn doc_rel(root: &Path, p: &Path) -> Option<String> {
    let rel = lexical(p)
        .strip_prefix(root)
        .ok()?
        .to_string_lossy()
        .into_owned();
    Some(in_worktree(&rel))
}

#[cfg(test)]
#[path = "worktree_tests.rs"]
mod tests;
