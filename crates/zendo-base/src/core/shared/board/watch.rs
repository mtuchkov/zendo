//! What the source of the board watches (ADR 0021): a base type, so that the runtime and the groups
//! of the agent read it with no type of a child (ADR 0043, step S6).
use super::SessionInfo;
use std::path::PathBuf;

/// What the source of the board watches: the journal in `dir`, and the processes of the posts
/// of this repository. The source writes the heartbeat of this zendo each second, with the
/// state of each session (BOARD-10, BOARD-22).
#[derive(Clone, Debug, PartialEq)]
pub struct BoardWatch {
    pub dir: PathBuf,
    pub repo: String,
    /// The ID of each live post of this repository, its process, and the start of the process.
    pub posts: Vec<(String, u32, Option<u64>)>,
    pub sessions: Vec<SessionInfo>,
}
