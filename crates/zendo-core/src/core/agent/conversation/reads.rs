//! The facts of the session view that waits and of the image names (COMP-11).
use super::Conversation;
use super::hold::{HOLD_AGAIN, Hold};
use crate::core::shared::agent::Held;
use std::time::Instant;

impl Conversation {
    /// The session view that waits for the end of a turn (HANDOFF-1).
    pub(in crate::core::agent) fn hold(&self) -> Option<Held> {
        self.hold.as_ref().map(Hold::held)
    }

    /// The time from which a second `ctrl-o` holds again after a stop: the screen wakes then
    /// (HANDOFF-1, VIEW-9).
    pub(in crate::core::agent) fn hold_again_at(&self) -> Option<Instant> {
        let stopped = self.hold.as_ref().and_then(Hold::stopped)?;
        Some(stopped + HOLD_AGAIN)
    }
}

/// What the tests of the agent group read of the image names.
#[cfg(test)]
impl Conversation {
    /// No question for the name of an image runs or waits.
    pub(in crate::core::agent) fn images_idle(&self) -> bool {
        self.images.idle()
    }
}
