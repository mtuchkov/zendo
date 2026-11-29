//! The clock of the runtime: the one place that reads the time for the core (MSG-3).
use std::time::Instant;

use chrono::Local;

use crate::app::At;

/// The time now, for a message.
pub fn now() -> At {
    at(Instant::now())
}

/// The time of an event that a thread stamped when it read it.
pub fn at(instant: Instant) -> At {
    At { instant, local: Local::now() }
}

/// A model that no message came to yet has the time of its making.
impl Default for At {
    fn default() -> Self {
        now()
    }
}
