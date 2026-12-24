//! The tabs of the note pane of one agent session as the state file keeps them (TABS-13;
//! docs/zendo/panes/tabs.md, ADR 0031): data with no IO. The model of the tabs is
//! `core::docs::tabs::Tabs`, which reads and gives this form (`core::docs::tabs::saved`).
use super::state::LastDoc;
use serde::{Deserialize, Serialize};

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
/// docs/zendo/panes/history.md). The model is `core::docs::tabs::history::History`.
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
