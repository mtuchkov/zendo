//! What the board link tells its parent (BOARD, ADR 0021): a base type, so that the groups of
//! the agent read it with no type of a child (ADR 0043, step S6).
use super::{Cmd, Msg};

/// What the board tells its parent.
#[derive(Debug)]
pub enum BoardOut {
    /// This zendo won these messages for session `session`.
    Won { session: usize, msgs: Vec<Msg> },
    /// The fuse holds the messages of session `session`: tell the user once (BOARD-37).
    Held(usize),
    /// A message that a watch printed, for the chat of session `session`, once (BOARD-21).
    Watched { session: usize, msg: Msg },
    /// A task without a target: the chat of its session asks which session takes it (BOARD-10).
    Ask { request: u64, msg: Msg },
    /// The reply was for a question of the board.
    Replied,
    /// The command of one ask of the journal, at once, also while another one runs.
    Command(Cmd),
    /// The posts for the next question of a session.
    Context(String),
}
