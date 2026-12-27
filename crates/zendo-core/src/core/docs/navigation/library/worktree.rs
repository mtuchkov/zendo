//! What the library keeps of the worktree views of the file tree: a file action that waits for
//! the popup while the agent of the session answers (FILES-37), and when zendo last looked
//! whether the recap of the worktree is out of date (FILES-29).
pub use crate::core::shared::file_op::TreeAct;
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
