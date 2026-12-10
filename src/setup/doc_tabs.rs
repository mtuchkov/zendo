//! The tabs of the note pane of one agent session as the state file keeps them (TABS-13;
//! docs/zendo/panes/tabs.md, ADR 0031). The model of the tabs is `core::tabs::Tabs`, which reads
//! and gives this form.
use super::state::LastDoc;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tabs {
    #[serde(default)]
    pub docs: Vec<LastDoc>,
    #[serde(default)]
    pub active: usize,
    /// For each tab, the time it was last made active, on the clock of `clock` (TABS-17).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub used: Vec<u64>,
    #[serde(default)]
    pub clock: u64,
}
