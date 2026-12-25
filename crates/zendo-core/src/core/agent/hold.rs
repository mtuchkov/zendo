//! The waiting view as a component (COMP-1, COMP-4; docs/zendo/handoff.md): `ctrl-o` while the
//! chat answers waits for the end of the turn, `ctrl-o` again stops the turn, and then Claude Code
//! starts. One writer for a thread: Claude Code starts only after the agent ends its turn. The
//! parent knows the keys, the threads and the agent (COMP-7).
use crate::core::shared::agent::Held;
use std::time::{Duration, Instant};

/// The time for the second `ctrl-o`, and the time that a stopped turn has to end (HANDOFF-4,
/// HANDOFF-6).
pub const HOLD_AGAIN: Duration = Duration::from_secs(5);

/// The first prompt of Claude Code after a stop (HANDOFF-5).
pub const CONTINUE: &str = "The last turn was stopped. Continue it.";

/// The session view that waits for the end of a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hold {
    /// The agent session.
    n: usize,
    /// The last `ctrl-o`.
    pressed: Instant,
    /// When the user stopped the turn.
    stopped: Option<Instant>,
}

/// A message of the waiting view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    /// `ctrl-o` while the chat of agent session `n` answers (HANDOFF-1, HANDOFF-2).
    Start { n: usize, at: Instant },
    /// `ctrl-o` in the waiting view: a second one within 5 s stops the turn; a later one counts as
    /// the first (HANDOFF-4).
    Again(Instant),
    /// The leave key, or a key of another session (HANDOFF-9, HANDOFF-10).
    Leave,
    /// The turn of agent session `n` ended (HANDOFF-3).
    TurnEnded(usize),
    /// The time is `at`: a stopped turn that did not end within 5 s (HANDOFF-6).
    Tick(Instant),
}

/// What the waiting view tells its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// Stop the turn of agent session `n`.
    Cancel(usize),
    /// Start Claude Code for agent session `n`, with the prompt to continue after a stop
    /// (HANDOFF-5, HANDOFF-11).
    Start { n: usize, stopped: bool },
    /// The stopped turn did not end in time: it counts as stopped, and Claude Code starts anyway.
    Late(usize),
}

/// The waiting view gets a message; none: no waiting view.
pub fn update(hold: &mut Option<Hold>, msg: Msg) -> Vec<Out> {
    match msg {
        Msg::Start { n, at } => {
            *hold = Some(Hold {
                n,
                pressed: at,
                stopped: None,
            })
        }
        Msg::Again(at) => {
            let Some(h) = hold.as_mut().filter(|h| h.stopped.is_none()) else {
                return Vec::new();
            };
            if at.saturating_duration_since(h.pressed) > HOLD_AGAIN {
                h.pressed = at;
            } else {
                h.stopped = Some(at);
                return vec![Out::Cancel(h.n)];
            }
        }
        Msg::Leave => *hold = None,
        Msg::TurnEnded(n) if hold.is_some_and(|h| h.n == n) => {
            let h = hold.take().expect("a waiting view");
            return vec![Out::Start {
                n,
                stopped: h.stopped.is_some(),
            }];
        }
        Msg::TurnEnded(_) => {}
        Msg::Tick(at) => {
            let late = hold.filter(|h| {
                h.stopped
                    .is_some_and(|t| at.saturating_duration_since(t) > HOLD_AGAIN)
            });
            if let Some(h) = late {
                *hold = None;
                return vec![
                    Out::Late(h.n),
                    Out::Start {
                        n: h.n,
                        stopped: true,
                    },
                ];
            }
        }
    }
    Vec::new()
}

#[cfg(test)]
#[path = "hold_tests.rs"]
mod tests;

impl Hold {
    /// When the hold stopped the session.
    pub fn stopped(&self) -> Option<Instant> {
        self.stopped
    }

    /// The hold as a fact (HANDOFF-1).
    pub fn held(&self) -> Held {
        Held {
            n: self.n,
            pressed: self.pressed,
            stopped: self.stopped,
        }
    }
}
