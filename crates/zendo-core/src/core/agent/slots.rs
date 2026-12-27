//! The thread of a slot of the terminals and the slot of a thread, which the agent group gives the
//! session view that waits (FORK-20, HANDOFF-1).
use super::Agent;
use crate::core::shared::agent::{self, fork_id, session_of};

impl Agent {
    /// The key of the thread whose terminal is slot `n`.
    pub(super) fn key_of_slot(&self, n: usize) -> String {
        agent::key_of_id(self.sessions.zendo_id(n))
    }

    /// The slot of the thread `key`: of a fork, the one that its terminal has (FORK-20).
    pub(super) fn slot_of_key(&self, key: &str) -> usize {
        fork_id(key)
            .and_then(|zid| self.sessions.slot_of_fork(zid))
            .unwrap_or_else(|| session_of(key))
    }
}
