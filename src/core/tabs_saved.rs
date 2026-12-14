//! The tabs of the note pane of one agent session as the state file keeps them (TABS-13;
//! docs/zendo/panes/tabs.md, ADR 0031): data with no IO. The model of the tabs is
//! `core::tabs::Tabs`, which reads and gives this form; `setup::state` reads and writes the file.
use super::history::History as HistoryModel;
use super::{Tabs, whose};
use crate::setup::state::LastDoc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    #[serde(default)]
    pub docs: Vec<LastDoc>,
    #[serde(default)]
    pub active: usize,
    /// For each tab, the time it was last made active, on the clock of `clock` (TABS-17).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub used: Vec<u64>,
    #[serde(default)]
    pub clock: u64,
    /// The navigation history of the session (HIST-1, HIST-6).
    #[serde(default, skip_serializing_if = "History::is_empty")]
    pub history: History,
}

/// The navigation history of an agent session as the state file keeps it, with its tabs (HIST-6;
/// docs/zendo/panes/history.md). The model is `core::tabs::history::History`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct History {
    #[serde(default)]
    pub places: Vec<Visit>,
    /// The index of the current place.
    #[serde(default)]
    pub at: usize,
}

impl History {
    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
    }
}

/// A place of the history: the document, the cursor in the text and the first row on the screen;
/// for a place where a move landed, its line from 1, where the back button stands (JUMP-1).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Visit {
    #[serde(flatten)]
    pub place: LastDoc,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landed: Option<u32>,
}

impl From<&Saved> for Tabs {
    fn from(saved: &Saved) -> Tabs {
        let mut tabs = Tabs {
            docs: saved.docs.clone(),
            active: saved.active,
            used: saved.used.clone(),
            clock: saved.clock,
            history: HistoryModel::from(&saved.history),
            whose: whose::Classes::default(),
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
