//! What the library keeps of the worktree views of the file tree: a file action that waits for
//! the popup while the agent of the session answers (FILES-37), and when zendo last looked
//! whether the recap of the worktree is out of date (FILES-29).
use super::msg::Cmd;
use super::{Library, Out};
pub use crate::core::shared::file_op::TreeAct;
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

impl Library {
    /// The worktree `wt` of the worktree view at `at`: the runtime reads its changes at most every
    /// `RECAP_EVERY` (FILES-29).
    pub(super) fn recap(
        &mut self,
        wt: PathBuf,
        base: Option<String>,
        name: String,
        at: Instant,
    ) -> Option<Out> {
        let since = |t: Instant| at.saturating_duration_since(t);
        let check = self.worktree.recap_check;
        if check.is_some_and(|t| since(t) < RECAP_EVERY) {
            return None;
        }
        self.worktree.recap_check = Some(at);
        let root = self.store.root.clone();
        Some(Out::Do(Cmd::WorktreeDiff {
            root,
            wt,
            base,
            name,
        }))
    }
}
