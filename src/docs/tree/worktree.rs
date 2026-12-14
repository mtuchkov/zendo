//! The worktree of an agent session, `.worktrees/<id>` (SESSIONS-21): its files (FILES-26), and the
//! files that differ from the merge base of its branch and `main` (FILES-27). Git tells them in
//! `runtime::tree_git`.
use super::{Path, PathBuf, Row, Tree, View};
use crate::repo;


/// The folder of the worktree of agent session `n`, from the repo root: the id of the session is the
/// number of its worktree (SESSIONS-23).
pub fn rel(n: usize) -> PathBuf {
    Path::new(".worktrees").join(n.to_string())
}

/// The worktree of agent session `n`, when git made it: it is a repository (ZENDO-8). Agent session 0 works
/// in the main checkout and has none (SESSIONS-23).
pub fn of(root: &Path, n: usize) -> Option<PathBuf> {
    if n == 0 {
        return None;
    }
    let rel = rel(n);
    repo::is_repo(&root.join(&rel)).then_some(rel)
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

/// The kind of the change of a file (FILES-83). A moved or renamed file has two places: the old
/// one names the new one, and the new one the old one (FILES-84, FILES-85).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    /// The old place of a move, with its new place.
    MovedTo(PathBuf),
    /// The new place of a move, with its old place.
    MovedFrom(PathBuf),
}

impl ChangeKind {
    /// The letter of `git status` (FILES-83).
    pub fn letter(&self) -> char {
        match self {
            ChangeKind::Added => 'A',
            ChangeKind::Modified => 'M',
            ChangeKind::Deleted => 'D',
            ChangeKind::MovedTo(_) | ChangeKind::MovedFrom(_) => 'R',
        }
    }
}

/// A file that differs from the base, from the worktree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub rel: PathBuf,
    pub kind: ChangeKind,
}

impl Change {
    /// The change with its paths in the folder `outer`: a file of a submodule (FILES-111).
    pub(crate) fn under(self, outer: &Path) -> Change {
        let kind = match self.kind {
            ChangeKind::MovedTo(to) => ChangeKind::MovedTo(outer.join(to)),
            ChangeKind::MovedFrom(from) => ChangeKind::MovedFrom(outer.join(from)),
            kind => kind,
        };
        Change { rel: outer.join(self.rel), kind }
    }
}

impl Tree {
    /// The folder whose changes the changed view shows, from the repo root: the worktree of the
    /// session, or the main checkout (the empty path) for agent session 0 (FILES-81).
    pub fn changes_dir(&self) -> Option<PathBuf> {
        self.worktree.clone().or_else(|| self.main_checkout.then(PathBuf::new))
    }

    /// The rows of a worktree view: the folders and files in the worktree, without the folder of the
    /// worktree itself.
    pub(super) fn worktree_rows(&self) -> Vec<Row> {
        let wt = if self.view == View::WorktreeChanged { self.changes_dir() } else { self.worktree.clone() };
        let Some(wt) = wt.as_deref() else { return Vec::new() };
        self.listing.bare().at(wt).map(|n| n.rows(&self.opened, wt, 0)).unwrap_or_default()
    }
}
