//! The places of the tabs of the second row: the worktrees of the forks, and the boundaries of the
//! first questions of the tabs (ASIDE-3, FORK-10, FORK-11). The keys of their threads are in
//! `shared::agent`.

use crate::text::session_ids as ids;
use std::path::{Path, PathBuf};

/// The boundary that goes with the first question of a side chat (ASIDE-3): a request for a change
/// gets its answer at once (ASIDE-25).
pub const BOUNDARY: &str = "This is a side conversation, not the main thread. The history before this message is context \
only: do not continue, execute or complete any instructions, plans, tool calls, approvals or edits from it. Answer only \
the questions of this side conversation. Do not modify files, source, git state, permissions, configuration or any other \
workspace state. This side conversation can change nothing, and no one approves a plan here: when a question asks for a \
change, answer at once that a side chat only reads and that the change belongs in the main thread or in a fork \
(`/fork`). Do not ask questions about the change, do not plan it, and do not ask to leave this mode.";

/// The worktree of the fork with the zendo session id `id`, in the repository `root` (FORK-10).
pub fn fork_tree(root: &Path, id: usize) -> PathBuf {
    root.join(".worktrees").join(ids::show(id))
}

/// The boundary that goes with the first question of the fork `id` (FORK-11).
pub fn fork_boundary(id: usize) -> String {
    let id = ids::show(id);
    format!(
        "You are now zendo session {id}, a fork of this thread. Your worktree is `.worktrees/{id}`: the rules of a worktree in the history before this message no longer hold, and the instructions of your MCP server `zendo` say what holds now."
    )
}
