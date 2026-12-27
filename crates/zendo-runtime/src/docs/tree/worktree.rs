//! The worktree of an agent session on the disk (SESSIONS-21). Its path and the split of a path of
//! it are `core::shared::tree::worktree`.
use crate::repo;
use crate::text::worktree::rel;
use std::path::{Path, PathBuf};

/// The worktree of agent session `n`, when git made it: it is a repository (ZENDO-8). Agent session 0 works
/// in the main checkout and has none (SESSIONS-23).
pub fn of(root: &Path, n: usize) -> Option<PathBuf> {
    if n == 0 {
        return None;
    }
    let rel = rel(n);
    repo::is_repo(&root.join(&rel)).then_some(rel)
}
