//! What a watch of the runtime tells, as plain facts: the stop of the watch of the tree at the
//! limit of the watches of the system (FILES-104), and a watch that did not start (FAIL-1). The
//! mechanisms of the platform send them and name no owner (PILLAR-18); the runtime root gives each
//! to its owner, whose message carries it (ADR 0043).

/// The limit of the watches of the system stopped the watch of the tree: the folders that it
/// would follow, and the limit then; none: the system tells no limit (FILES-104).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchStop {
    pub folders: usize,
    pub limit: Option<u64>,
}

/// A watch did not start, with why; the work goes on without it (FAIL-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WatchFailed {
    /// A watch of the folders of the tree (FILES-104).
    Tree(String),
    /// A watch of the folder of the notes or of the open document (WRITE-16, S75-7).
    Disk(String),
}
