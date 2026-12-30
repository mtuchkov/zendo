//! What the root reads of the tabs of the agent sessions, as plain values, and the probe of a
//! change of the tabs (TABS-3, TABS-8, TABS-13, HIST-1, TABS-21, TABS-22): the group holds the
//! tabs and decides on them; the root names no model of the tabs (PILLAR-4, step S6).
use super::{Docs, Msg};
use crate::core::shared::Ticket;
use crate::core::shared::saved_tabs::Saved;
use crate::core::shared::state::LastDoc;
use crate::core::shared::tab_row::{TabsView, Whose};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

impl Docs {
    /// The message, a message of the tabs of one session, would open, close or show a tab: the
    /// root leaves write mode only for such a change (TABS-8, TABS-11). The tabs stay as they are.
    pub fn tabs_change(&self, msg: &Msg) -> bool {
        let Msg::Editing(msg) = msg else {
            return false;
        };
        self.editing.tabs_change(msg)
    }

    /// The active tab of agent session `session`, when it has tabs (TABS-3, TABS-24).
    pub fn active_tab(&self, session: usize) -> Option<&LastDoc> {
        self.editing.active_tab(session)
    }

    /// What the tab row draws of the tabs of agent session `session`, when it has tabs (TABS-5).
    pub fn tabs_view(&self, session: usize) -> Option<TabsView> {
        self.editing.tabs_view(session)
    }

    /// The tabs of each agent session as the state file keeps them (TABS-13, HIST-6).
    pub fn tabs_saved(&self) -> BTreeMap<usize, Saved> {
        self.editing.tabs_saved()
    }

    /// The agent sessions that have tabs.
    pub fn tab_sessions(&self) -> impl Iterator<Item = usize> + '_ {
        self.editing.tab_sessions()
    }

    /// The documents of the tabs and then of the navigation history of each agent session, with
    /// the session (TABS-19, HIST-7).
    pub fn tab_files(&self) -> Vec<(usize, &str)> {
        self.editing.tab_files()
    }

    /// The documents of the places of the navigation history of agent session `session`, the
    /// first first (HIST-7).
    pub fn tab_history_paths(&self, session: usize) -> Vec<&str> {
        self.editing.tab_history_paths(session)
    }

    /// The line where the last move into the document `key` landed, while that place is the
    /// current one of the history of agent session `session` (JUMP-1).
    pub fn tab_landing(&self, session: usize, key: &str) -> Option<u32> {
        self.editing.tab_landing(session, key)
    }

    /// Whose the file `file` of the tab `path` of agent session `session` in the checkout
    /// `checkout` is, when an answer of the runtime named it (TABS-21, TABS-22).
    pub fn tab_whose(
        &self,
        session: usize,
        checkout: &Path,
        path: &str,
        file: &Path,
    ) -> Option<Whose> {
        self.editing.tab_whose(session, checkout, path, file)
    }

    /// The files of the rules of git that the colors of the tabs of agent session `session` depend
    /// on, as the last answer listed them (TABS-22).
    pub fn tab_rules(&self, session: usize) -> Vec<PathBuf> {
        self.editing.tab_rules(session)
    }

    /// The question of the colors that waits, of each agent session, with its ticket (TICKET-7).
    pub fn tabs_waiting(&self) -> Vec<(usize, Ticket)> {
        self.editing.tabs_waiting()
    }
}

#[cfg(test)]
#[path = "tabs_queries_tests.rs"]
mod tests;
