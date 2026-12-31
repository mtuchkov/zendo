//! The tabs of the note pane of one agent session as the state file keeps them (TABS-13;
//! docs/zendo/panes/tabs.md, ADR 0031): data with no IO. The model of the tabs is
//! `core::docs::tabs::Tabs`, which reads and gives this form (`shared::saved_tabs`); `setup::state`
//! reads and writes the file.
use super::history::History as HistoryModel;
use super::{Tabs, whose};
use crate::core::shared::Latest;
pub use crate::core::shared::saved_tabs::{History, Saved, Visit};
use std::collections::{BTreeMap, BTreeSet};

impl From<&Saved> for Tabs {
    fn from(saved: &Saved) -> Tabs {
        let mut tabs = Tabs {
            docs: saved.docs.clone(),
            active: saved.active,
            used: saved.used.clone(),
            clock: saved.clock,
            history: HistoryModel::from(&saved.history),
            whose: whose::Classes::default(),
            same: Latest::default(),
            fresh: BTreeMap::new(),
            leaving: false,
        };
        // The paths of an older state file that name one file are one tab (TABS-2).
        let mut seen = BTreeSet::new();
        if !tabs.docs.iter().all(|d| seen.insert(d.path.clone())) {
            tabs.dedupe();
        }
        tabs
    }
}

impl Tabs {
    /// The tabs as the state file keeps them, with the history (TABS-13, HIST-6).
    pub fn saved(&self) -> Saved {
        Saved {
            docs: self.docs.clone(),
            active: self.active,
            used: self.used.clone(),
            clock: self.clock,
            history: self.history.saved(),
        }
    }
}
