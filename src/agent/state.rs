//! The state that the sides of the ACP link share: the `serve` task, and the handlers of the
//! notifications and the requests of the agent. One lock guards all of it (#193): no side takes
//! two locks, so no order of locks can deadlock, and a panic that holds the lock leaves the state
//! to the later users of the link.
use super::*;
use std::collections::HashSet;
use std::sync::{MutexGuard, PoisonError};

pub(super) struct Shared {
    pub(super) events: UnboundedSender<Event>,
    pub(super) next: AtomicU64,
    state: Mutex<State>,
}

#[derive(Default)]
pub(super) struct State {
    /// Session id → note key.
    pub(super) keys: HashMap<String, String>,
    pub(super) answers: HashMap<u64, Answer>,
    /// The open questions of the agent and their replies (ACT-4).
    pub(super) replies: HashMap<u64, super::questions::Reply>,
    /// While a session is loading, its replayed messages carry this key.
    pub(super) loading: Option<String>,
    /// The slash commands that the agent listed.
    /// `None` until the agent sends its list.
    pub(super) commands: Option<Vec<Command>>,
    /// Session id → its settings of the model and of the effort (AGENTSET-1).
    pub(super) settings: HashMap<String, Vec<super::settings::Setting>>,
    /// The settings of the last session that the agent opened: zendo lists commands for them.
    pub(super) listed: Vec<super::settings::Setting>,
    /// The read-only forks, also closed ones: zendo answers no to each of their permissions (ASIDE-2).
    pub(super) read_only: HashSet<String>,
    /// The thread keys of forks: a fork that is gone never comes back as a new session (ASIDE-2).
    pub(super) forks: HashSet<String>,
}

impl Shared {
    pub(super) fn new(events: UnboundedSender<Event>) -> Self {
        Shared { events, next: AtomicU64::new(1), state: Mutex::new(State::default()) }
    }

    /// The state, for one short step. The caller drops the guard before it awaits, calls back into
    /// `Shared`, or runs an answer of the user. A panic that held the guard leaves the state as it
    /// was at the panic, and the link goes on with it.
    pub(super) fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn key_of(&self, id: &SessionId) -> String {
        let id = id.0.to_string();
        let s = self.state();
        s.keys.get(&id).or(s.loading.as_ref()).cloned().unwrap_or(id)
    }

    pub(super) fn emit(&self, e: Event) {
        let _ = self.events.send(e);
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
pub(super) mod tests;
