//! The event of one action of the keymap: the value that the core hands to the telemetry log
//! (TELEM-1, USAGE-1, RESP-1). The log that writes it is `telemetry`.
use crate::keys::Pane;
use chrono::{DateTime, Utc};
use std::time::Duration;

/// What started an action (USAGE-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    Key,
    Mouse,
}

/// The event of one action of the keymap (TELEM-1, USAGE-1, RESP-1).
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// The time of the input event of the action.
    pub at: DateTime<Utc>,
    pub pane: Pane,
    pub action: &'static str,
    pub trigger: Trigger,
    /// The time that the user waited for the result; `None` when it did not come (RESP-9).
    pub wait: Option<Duration>,
}
