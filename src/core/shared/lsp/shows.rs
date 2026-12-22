//! What the right end of the tab row shows of the language servers (NAV-4, LSP-16): plain data
//! that the servers give, and that the code group and the root pass on to the screen (VIEW-1,
//! COMP-2).
use std::time::{Duration, Instant};

/// What the right end of the tab row shows of the servers of the active checkout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shows {
    /// The server reads the code, since `since` (NAV-4).
    Reading {
        name: String,
        percent: Option<u32>,
        since: Instant,
    },
    /// The server starts again at `next` (LSP-16).
    Waits { name: String, next: Instant },
}

impl Shows {
    /// The text at `now`, without the animation: `rust-analyzer 42%`, `rust-analyzer: starts
    /// again in 42 s`.
    pub fn text(&self, now: Instant) -> String {
        match self {
            Shows::Reading {
                name,
                percent: Some(p),
                ..
            } => format!("{name} {p}%"),
            Shows::Reading {
                name,
                percent: None,
                ..
            } => name.clone(),
            Shows::Waits { name, next } => format!(
                "{name}: starts again in {} s",
                seconds(next.saturating_duration_since(now))
            ),
        }
    }

    /// The short text at `now` for a narrow tab row: `42%`, `↻ 42 s`.
    pub fn short(&self, now: Instant) -> String {
        match self {
            Shows::Reading { percent, .. } => percent.map(|p| format!("{p}%")).unwrap_or_default(),
            Shows::Waits { next, .. } => {
                format!("↻ {} s", seconds(next.saturating_duration_since(now)))
            }
        }
    }
}

/// The whole seconds of `d`, rounded up.
pub fn seconds(d: Duration) -> u64 {
    d.as_millis().div_ceil(1000) as u64
}
