//! The session view that waits for the end of a turn, as a plain fact (HANDOFF-1): the agent pillar
//! tells it, and the root and the view read it.
use std::time::Instant;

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
