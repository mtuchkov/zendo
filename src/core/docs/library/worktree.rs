//! What the library keeps of the worktree views of the file tree: a file action that waits for
//! the popup while the agent of the session answers (FILES-37), and when zendo last looked
//! whether the recap of the worktree is out of date (FILES-29).
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// zendo looks this often whether the changes of the worktree differ from its last recap.
pub const RECAP_EVERY: Duration = Duration::from_secs(10 * 60);

/// The worktree views as the library keeps them.
#[derive(Default)]
pub struct WorktreeUi {
    /// A file action that waits for the popup, while the agent of the session answers.
    pub confirm: Option<TreeAct>,
    /// When zendo last looked whether the recap of the worktree is out of date.
    pub recap_check: Option<Instant>,
}

/// A file action from the tree: `d`, `r` or `m` on a file, or a new file or folder.
#[derive(Clone, Debug)]
pub enum TreeAct {
    File(Option<PathBuf>, char),
    New { folder: bool },
}

impl TreeAct {
    pub(in crate::core) fn name(&self) -> &'static str {
        match self {
            TreeAct::File(_, 'd') => "delete",
            TreeAct::File(_, 'r') => "rename",
            TreeAct::File(..) => "move",
            TreeAct::New { folder: true } => "new folder",
            TreeAct::New { folder: false } => "new file",
        }
    }
}
