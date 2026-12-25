//! The session view that waits for the end of a turn, as a plain fact (HANDOFF-1): the agent pillar
//! tells it, and the root and the view read it.
use std::time::Instant;

/// The first prompt of Claude Code after a stop of the turn that the session view waited for
/// (HANDOFF-5): the agent pillar tells that the turn stopped, and the root starts Claude Code with
/// it.
pub const CONTINUE: &str = "The last turn was stopped. Continue it.";

/// The session view that waits for the end of a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    /// The slot of the terminal of the session view.
    pub n: usize,
    /// When the user pressed the key of the hold.
    pub pressed: Instant,
    /// When the user stopped the turn.
    pub stopped: Option<Instant>,
}
