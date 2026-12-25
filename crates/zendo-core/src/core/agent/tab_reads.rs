//! The facts of the tabs of the second row, which the root and the view read: the side chats and
//! the forks of each agent session (ASIDE, FORK, COMP-11).
use super::Agent;
use crate::core::shared::agent::Tab;

impl Agent {
    /// The tabs of agent session `s`, in their order (ASIDE-9).
    pub fn side_tabs(&self, s: usize) -> Vec<Tab> {
        self.sides.tabs(s)
    }

    /// The tab `key`, if it is open.
    pub fn side_tab(&self, key: &str) -> Option<Tab> {
        self.sides.tab(key)
    }

    /// The key of the tab that shows in agent session `s`; none: its thread (ASIDE-11).
    pub fn side_shown(&self, s: usize) -> Option<String> {
        self.sides.shown(s).map(str::to_string)
    }

    /// The agent session of the tab `key`.
    pub fn side_session(&self, key: &str) -> Option<usize> {
        self.sides.session_of(key)
    }

    /// The zendo sessions of the tabs of forks, also of a fork whose first question did not go yet
    /// (ATTN-13).
    pub fn fork_tabs(&self) -> Vec<usize> {
        self.sides.fork_tabs()
    }
}

#[cfg(test)]
#[path = "tab_reads_tests.rs"]
mod tests;
