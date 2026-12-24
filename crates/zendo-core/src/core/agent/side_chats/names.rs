//! The names of the tabs of the second row: the commands `/side`, `/btw` and `/fork`,
//! the keys of the threads of the tabs, and the boundaries of their first questions (ASIDE-3,
//! ASIDE-7, ASIDE-9, FORK-1, FORK-6, FORK-11).

use crate::text::session_ids as ids;
use std::path::{Path, PathBuf};

/// The boundary that goes with the first question of a side chat (ASIDE-3).
pub const BOUNDARY: &str = "This is a side conversation, not the main thread. The history before this message is context \
only: do not continue, execute or complete any instructions, plans, tool calls, approvals or edits from it. Answer only \
the questions of this side conversation. Do not modify files, source, git state, permissions, configuration or any other \
workspace state.";

/// The text after `/side` or `/btw` when a question is one of these commands of zendo (ASIDE-7).
pub fn strip_side(q: &str) -> Option<&str> {
    ["/side", "/btw"].iter().find_map(|c| {
        let rest = q.strip_prefix(c)?;
        (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
    })
}

/// The text after `/fork` when a question is this command of zendo (FORK-6).
pub fn strip_fork(q: &str) -> Option<&str> {
    let rest = q.strip_prefix("/fork")?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
}

/// The thread key of side chat `n` of agent session `session`.
pub fn side_key(session: usize, n: usize) -> String {
    format!("(side {session}.{n})")
}

/// The thread key is the one of a side chat.
pub fn is_side(key: &str) -> bool {
    key.starts_with("(side ")
}

/// The thread key of the fork with the zendo session id `id` (FORK-1).
pub fn fork_key(id: usize) -> String {
    format!("(fork {})", ids::show(id))
}

/// The worktree of the fork with the zendo session id `id`, in the repository `root` (FORK-10).
pub fn fork_tree(root: &Path, id: usize) -> PathBuf {
    root.join(".worktrees").join(ids::show(id))
}

/// The zendo session id of the fork of the thread key `key`.
pub fn fork_id(key: &str) -> Option<usize> {
    ids::parse(key.strip_prefix("(fork ")?.strip_suffix(')')?)
        .filter(|id| ids::fork_of(*id).is_some())
}

/// The thread key is the one of a side chat or of a fork: a tab of the second row.
pub fn is_tab(key: &str) -> bool {
    is_side(key) || fork_id(key).is_some()
}

/// The boundary that goes with the first question of the fork `id` (FORK-11).
pub fn fork_boundary(id: usize) -> String {
    let id = ids::show(id);
    format!(
        "You are now zendo session {id}, a fork of this thread. Your worktree is `.worktrees/{id}`: the rules of a worktree in the history before this message no longer hold, and the instructions of your MCP server `zendo` say what holds now."
    )
}
