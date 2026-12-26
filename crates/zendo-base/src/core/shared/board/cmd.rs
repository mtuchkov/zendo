//! What the board asks of the runtime: one command for each ask of the journal, a base type, so
//! that the runtime reads it with no type of a pillar (ADR 0021, ADR 0043, step S6).
use super::Event;
use std::path::PathBuf;

/// A command of the board for the runtime: one ask of the journal in `dir`, with its ticket. The
/// journal worker of the runtime keeps the place in the journal, and answers the ask with its
/// ticket after the new lines of the journal (COMP-6, TICKET-1, ADR 0021).
#[derive(Clone, Debug)]
pub struct Cmd {
    pub dir: PathBuf,
    pub ticket: u64,
    pub ask: BoardAsk,
}

/// One thing that the model asks of the journal. The runtime does the asks in their order, under
/// the lock of the journal where it counts (BOARD-28).
#[derive(Clone, Debug)]
pub enum BoardAsk {
    /// Read the new lines of the journal: its source told that it changed.
    Poll,
    /// Claim each message for its session; only one zendo wins a message.
    Claim(Vec<(usize, Vec<String>)>),
    Append(Vec<Event>),
    /// The messages that the session took land: its turn ended (BOARD-9).
    Land {
        session: usize,
        ids: Vec<String>,
    },
    /// zendo quits: no heartbeat stays behind.
    Unbeat,
}
