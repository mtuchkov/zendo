//! The questions about the checkouts of the forks for the runtime (FORK-7, FORK-10, FORK-19): base
//! types, so that the runtime reads them with no type of a pillar (ADR 0043, step S6).
use super::Choice;
use std::path::PathBuf;

/// A question about the checkouts of the forks, for the runtime.
#[derive(Clone, Debug)]
pub enum ForkCmd {
    /// The first number from `start` up whose worktree `.worktrees/<parent>-<n>` is not there,
    /// for a new fork of agent session `parent` (FORK-7).
    Number {
        parent: usize,
        start: usize,
        ticket: u64,
    },
    /// Which of the checkouts `dirs` has changes that are not committed (FORK-19, HISTORY-12).
    Dirty { dirs: Vec<PathBuf>, ticket: u64 },
    /// Whether an edit of a fork stays in its worktree (FORK-10).
    Edit(Box<ForkEdit>),
}

/// A permission request of the agent of a fork, and the paths that it changes.
#[derive(Clone, Debug)]
pub struct ForkEdit {
    pub key: String,
    pub request: u64,
    pub title: String,
    pub choices: Vec<Choice>,
    /// The worktree of the fork.
    pub tree: PathBuf,
    /// The files of the edit, as the agent names them.
    pub paths: Vec<PathBuf>,
    /// An edit that names no file: it may go anywhere.
    pub blind: bool,
}
