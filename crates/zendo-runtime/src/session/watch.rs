//! What a terminal tells the loop by itself (ASYNC-1, ASYNC-7): the thread of the looks of the
//! terminal looks at its facts on its own wakes, and sends a change only. Times come in as
//! values, so the rules here are pure.
use crate::core::shared::session::output::Output;
use crate::core::shared::session::{Message, State};
use std::time::{Duration, Instant};

/// A session that reported *works* and printed nothing for this long is idle (SESSIONS-17).
const QUIET: Duration = Duration::from_secs(3);
/// A session with no hook that printed nothing for this long is idle (SESSIONS-17).
const QUIET_NO_HOOK: Duration = Duration::from_secs(1);
/// A program that printed and was quiet this long waits at its prompt.
const READY_QUIET: Duration = Duration::from_millis(150);
/// A program that printed nothing this long after its start waits at its prompt too.
const READY_START: Duration = Duration::from_secs(3);

/// What the model knows of a terminal from its thread.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub state: State,
    /// A shell runs a command.
    pub busy: bool,
    /// The result of the last command of a shell (TERM-23).
    pub result: Option<Output>,
}

impl Seen {
    /// What a terminal shows at its start: a shell is idle, a session works.
    pub fn start(shell: bool) -> Seen {
        Seen {
            state: if shell { State::Idle } else { State::Works },
            busy: false,
            result: None,
        }
    }
}

/// A change of a terminal, for the loop.
#[derive(Debug)]
pub enum Change {
    Seen(Seen),
    /// The turn or the command ended (ATTN-1).
    Finished,
    /// The prompt waits for the text that waits for it.
    Ready,
    /// The prompts and answers of Claude Code (CLIMSG-1).
    Messages(Vec<Message>),
    /// The program ended.
    Ended,
}

/// What the thread of a terminal read at a look.
#[derive(Clone, Debug)]
pub struct Look {
    pub now: Instant,
    /// The word of a hook, when the file of the state changed.
    pub hook: Option<State>,
    /// A program of a command runs in the shell.
    pub busy: bool,
    pub result: Option<Output>,
    /// Text waits for the prompt.
    pub wants_ready: bool,
}

/// The rules of the facts of one terminal, and what it told last.
pub struct Watch {
    shell: bool,
    started: Instant,
    /// The time of the last output.
    printed: Option<Instant>,
    /// The last word of a hook.
    reported: Option<State>,
    /// A hook reported *works*, or the shell ran a command, since the last end (ATTN-1, ATTN-6).
    worked: bool,
    told: Seen,
}

impl Watch {
    pub fn new(shell: bool, started: Instant) -> Watch {
        Watch {
            shell,
            started,
            printed: None,
            reported: None,
            worked: false,
            told: Seen::start(shell),
        }
    }

    /// The program printed at `at`.
    pub fn printed(&mut self, at: Instant) {
        self.printed = Some(at);
    }

    /// The changes since the last look.
    pub fn look(&mut self, look: Look) -> Vec<Change> {
        self.reported = look.hook.or(self.reported);
        let seen = Seen {
            state: self.state(&look),
            busy: self.shell && look.busy,
            result: look.result.clone(),
        };
        let told = (seen != self.told).then(|| {
            self.told = seen.clone();
            Change::Seen(seen)
        });
        let finished = self.finished(look.busy).then_some(Change::Finished);
        let ready = (look.wants_ready && self.ready(look.now)).then_some(Change::Ready);
        [told, finished, ready].into_iter().flatten().collect()
    }

    /// The state of a shell follows its command; the state of a session is the word of its hook,
    /// or the output while it has none (SESSIONS-17).
    fn state(&self, look: &Look) -> State {
        if self.shell {
            return if look.busy { State::Works } else { State::Idle };
        }
        let quiet = look
            .now
            .saturating_duration_since(self.printed.unwrap_or(self.started));
        match self.reported {
            Some(State::Works) | None if quiet > QUIET => State::Idle,
            None if quiet > QUIET_NO_HOOK => State::Idle,
            None => State::Works,
            Some(state) => state,
        }
    }

    /// The turn or the command ended since the last look: a hook reported *works* and then *idle*
    /// or *waits*, or the shell ran a command and is free again. A state that no hook reported
    /// does not count (ATTN-1, ATTN-6).
    fn finished(&mut self, busy: bool) -> bool {
        let (works, stopped) = if self.shell {
            (busy, !busy)
        } else {
            (
                self.reported == Some(State::Works),
                matches!(self.reported, Some(State::Idle | State::Waits)),
            )
        };
        self.worked |= works;
        let end = self.worked && stopped;
        self.worked &= !end;
        end
    }

    /// The program printed and then was quiet for a moment, or printed nothing for a while since
    /// its start: its prompt is ready for input.
    fn ready(&self, now: Instant) -> bool {
        match self.printed {
            Some(at) => now.saturating_duration_since(at) > READY_QUIET,
            None => now.saturating_duration_since(self.started) > READY_START,
        }
    }
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
