//! The questions about the checkouts of the forks for the runtime (FORK-7, FORK-10, FORK-19), its
//! answers, and the permission request of the agent of a fork: base types, so that the runtime and
//! the groups of the agent read them with no type of a child (ADR 0043, step S6).
use super::{Choice, DiffView};
use std::path::PathBuf;

/// The requests of the questions that ask the user for an edit of a fork outside its worktree: the
/// request of the permission of the agent, from here up (FORK-10).
pub const FORK_ASK: u64 = 1 << 61;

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

/// The answer of the runtime to a `ForkCmd`, which the root and the agent group give down to the
/// side chats (COMP-6).
#[derive(Clone, Debug)]
pub enum ForkTold {
    /// The number of the fork; none when no number is left.
    Number { n: Option<usize>, ticket: u64 },
    /// The first checkout that has changes that are not committed; none: no checkout has them.
    Dirty { dirty: Option<PathBuf>, ticket: u64 },
    /// The edit goes outside the worktree of the fork, or it cannot be told.
    Edit { edit: Box<ForkEdit>, outside: bool },
    /// The question `ticket` failed, and has no answer (FAIL-1).
    Failed { ticket: u64 },
}

/// A permission request of the agent of the fork `id`, as the agent told it, and the root of the
/// repository: plain data that the agent group sends and the side chats turn into a `ForkEdit`.
#[derive(Clone, Debug)]
pub struct ForkPermission {
    pub id: usize,
    pub root: PathBuf,
    pub key: String,
    pub request: u64,
    pub title: String,
    pub kind: String,
    pub diffs: Vec<DiffView>,
    pub choices: Vec<Choice>,
}
