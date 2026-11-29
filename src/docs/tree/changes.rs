//! The worktree changed view shows what git tells: the files that differ from the base, or the
//! error of git (ADR 0009). The scan itself runs away from the UI loop (see `scan.rs`).
use super::worktree::Change;
use super::*;

/// The state of git for the worktree changed view.
#[derive(Default)]
pub(super) struct Changes {
    /// The worktree whose changes or error the view shows.
    pub(super) shown: Option<PathBuf>,
    /// The error of git for that worktree.
    error: Option<String>,
}

impl Tree {
    /// Forget git: the view is another one now, or the session has no worktree.
    pub(super) fn drop_changes(&mut self) {
        self.git = Changes::default();
    }

    /// The answer of git for the worktree `wt`: its changed and deleted files, or its error.
    pub(super) fn take_changes(&mut self, wt: PathBuf, answer: Result<Vec<Change>, String>) {
        self.files.clear();
        self.deleted.clear();
        self.git.error = answer.as_ref().err().cloned();
        for c in answer.unwrap_or_default() {
            let rel = wt.join(&c.rel);
            if c.deleted {
                self.deleted.insert(rel.clone());
            }
            self.files.push(rel);
        }
        self.git.shown = Some(wt);
    }

    /// While a scan runs, its answer selects `rel` too: the rows of now may not hold it yet.
    pub(super) fn reveal_later(&mut self, rel: &Path) {
        if self.pending.is_some() {
            self.reveal = Some(rel.to_path_buf());
        }
    }

    /// Git reads the changes of the worktree now.
    pub fn scanning(&self) -> bool {
        matches!(&self.pending, Some(Scan { want: Want::Changes { .. }, .. }))
    }

    /// The error of git in the worktree changed view.
    pub fn error(&self) -> Option<&str> {
        self.git.error.as_deref()
    }
}
