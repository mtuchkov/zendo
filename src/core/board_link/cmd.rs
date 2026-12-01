//! What the board asks of the runtime: one command, with the asks of the journal in it.
use crate::board::Event;
use std::path::PathBuf;

/// A command of the board for the runtime: the journal in `dir`, read from `at` (the offset and
/// the id of the file), with the asks of the model, in their order.
#[derive(Clone, Debug)]
pub struct Cmd {
    pub dir: PathBuf,
    pub repo: String,
    pub at: (u64, u64),
    pub asks: Vec<BoardAsk>,
}

/// One thing that the model asks of the journal. The runtime does the asks of a command in
/// their order, under the lock of the journal where it counts (BOARD-28).
#[derive(Clone, Debug)]
pub enum BoardAsk {
    /// Read the new lines of the journal: its source told that it changed.
    Poll,
    /// Claim each message for its session; only one zendo wins a message.
    Claim(Vec<(usize, Vec<String>)>),
    Append(Vec<Event>),
    /// The messages that the session took land: its turn ended (BOARD-9).
    Land { session: usize, ids: Vec<String> },
    /// zendo quits: no heartbeat stays behind.
    Unbeat,
}
