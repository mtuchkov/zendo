//! What the root reads of the tabs of the agent sessions through the docs group and the editing
//! group, as plain values, and the probe of a change of the tabs (TABS-3, TABS-8, TABS-13, HIST-1,
//! TABS-21, TABS-22): the group holds the tabs and decides on them; the root names no model of the
//! tabs (PILLAR-4, step S6).
use super::{Editing, Msg, tabs};
use crate::core::shared::saved_tabs::Saved;
use crate::core::shared::state::LastDoc;
use crate::core::shared::tab_row::{TabsView, Whose};
use crate::core::shared::{Task, Ticket};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

impl Editing {
    /// The message, a message of the tabs of one session, would open, close or show a tab: the
    /// root leaves write mode only for such a change (TABS-8, TABS-11). The tabs stay as they are.
    pub(in crate::core::docs) fn tabs_change(&self, msg: &Msg) -> bool {
        let Msg::Tabs(tabs::Msg::Of { session, msg }) = msg else {
            return false;
        };
        let mut probe = self.tabs.get(session).cloned().unwrap_or_default();
        probe.update(msg.clone()) == tabs::Out::Changed
    }

    /// The active tab of agent session `session`, when it has tabs (TABS-3, TABS-24).
    pub(in crate::core::docs) fn active_tab(&self, session: usize) -> Option<&LastDoc> {
        self.tabs.get(&session).and_then(tabs::Tabs::active)
    }

    /// What the tab row draws of the tabs of agent session `session`, when it has tabs (TABS-5).
    pub(in crate::core::docs) fn tabs_view(&self, session: usize) -> Option<TabsView> {
        self.tabs.get(&session).map(tabs::Tabs::view)
    }

    /// The tabs of each agent session as the state file keeps them (TABS-13, HIST-6).
    pub(in crate::core::docs) fn tabs_saved(&self) -> BTreeMap<usize, Saved> {
        let saved = self.tabs.iter().map(|(n, tabs)| (*n, tabs.saved()));
        saved.collect()
    }

    /// The agent sessions that have tabs.
    pub(in crate::core::docs) fn tab_sessions(&self) -> impl Iterator<Item = usize> + '_ {
        self.tabs.keys().copied()
    }

    /// The documents of the tabs and then of the navigation history of each agent session, with
    /// the session (TABS-19, HIST-7).
    pub(in crate::core::docs) fn tab_files(&self) -> Vec<(usize, &str)> {
        let docs = self.tabs.iter().flat_map(|(n, tabs)| {
            let places = tabs.history().places().0.iter().map(|v| &v.place);
            tabs.docs()
                .iter()
                .chain(places)
                .map(|d| (*n, d.path.as_str()))
        });
        docs.collect()
    }

    /// The documents of the places of the navigation history of agent session `session`, the
    /// first first (HIST-7).
    pub(in crate::core::docs) fn tab_history_paths(&self, session: usize) -> Vec<&str> {
        let places = self.tabs.get(&session).map(|t| t.history().places().0);
        let paths = places.unwrap_or_default().iter();
        paths.map(|v| v.place.path.as_str()).collect()
    }

    /// The line where the last move into the document `key` landed, while that place is the
    /// current one of the history of agent session `session` (JUMP-1).
    pub(in crate::core::docs) fn tab_landing(&self, session: usize, key: &str) -> Option<u32> {
        self.tabs.get(&session)?.history().landing(key)
    }

    /// Whose the file `file` of the tab `path` of agent session `session` in the checkout
    /// `checkout` is, when an answer of the runtime named it (TABS-21, TABS-22).
    pub(in crate::core::docs) fn tab_whose(
        &self,
        session: usize,
        checkout: &Path,
        path: &str,
        file: &Path,
    ) -> Option<Whose> {
        self.tabs
            .get(&session)?
            .whose()
            .view()
            .of(checkout, path, file)
    }

    /// The files of the rules of git that the colors of the tabs of agent session `session` depend
    /// on, as the last answer listed them (TABS-22).
    pub(in crate::core::docs) fn tab_rules(&self, session: usize) -> Vec<PathBuf> {
        let rules = self.tabs.get(&session).map(|t| t.whose().rules());
        rules.unwrap_or_default().to_vec()
    }

    /// The question of the colors that waits, of each agent session, with its ticket (TICKET-7).
    pub(in crate::core::docs) fn tabs_waiting(&self) -> Vec<(usize, Ticket)> {
        let waiting = self.tabs.iter();
        waiting
            .filter_map(|(n, tabs)| tabs.whose().waiting().map(|ticket| (*n, ticket)))
            .collect()
    }

    /// Each question of the tabs that waits, with its ticket: the colors and the files (TICKET-7).
    pub(super) fn tabs_asked(&self) -> Vec<(Task, Ticket)> {
        let colors = self.tabs_waiting().into_iter();
        let colors = colors.map(|(n, ticket)| (Task::TabsWhose(n), ticket));
        let files = self.tabs.iter();
        let files = files.filter_map(|(n, t)| Some((Task::TabsFiles(*n), t.files_asked()?)));
        colors.chain(files).collect()
    }
}
