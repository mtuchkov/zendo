//! The paths of the worktrees of the agent sessions, `.worktrees/<id>` (SESSIONS-21): the data of
//! the file tree is `core::shared::tree::worktree`, the worktree on the disk `docs::tree::worktree`.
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

#[cfg(test)]
#[path = "worktree_tests.rs"]
mod tests;
