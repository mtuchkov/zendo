//! The undo lists as their file holds them (UNDO-4, ADR 0014): for each workspace, for each
//! document, by its repository path, the operations of undo and redo, the head, and the text at the
//! head, and the list of the file tree (FILES-136). A copy of a loglet shares its text and its
//! operations: the runtime makes the text of the file from a
//! copy, so that the loop copies no text of a document (BUDGET-1). `core::docs::logs` keeps the
//! loglets; `setup::logs` reads their file, and the runtime writes it
//! (`runtime::perform`).
use crate::core::shared::TreeEntry;
use crate::text::loglet::Loglet;
use crate::text::shared::Shared;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::fmt::{Debug, Formatter};
use std::ops::Deref;
use std::sync::Arc;

/// The loglet of one document.
#[derive(Clone, Serialize, Deserialize)]
pub struct DocLog {
    /// The text at the head of the loglet: the file of the last save. A file that differs from
    /// it changed outside zendo (UNDO-6).
    pub text: Shared,
    pub log: Loglet,
    /// The last save of the document.
    pub at: DateTime<Local>,
}

/// The loglet of one document, shared: a copy shares its text and its operations (BUDGET-1).
/// Nothing changes the loglet after it is made, so no thread writes what another one reads, as
/// with `Shared` (MODEL-2).
#[derive(Clone)]
pub struct SharedLog(Arc<DocLog>);

impl SharedLog {
    pub fn new(doc: DocLog) -> Self {
        Self(Arc::new(doc))
    }
}

impl Deref for SharedLog {
    type Target = DocLog;

    fn deref(&self) -> &DocLog {
        &self.0
    }
}

impl Serialize for SharedLog {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}

impl<'de> Deserialize<'de> for SharedLog {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        DocLog::deserialize(d).map(Self::new)
    }
}

/// The undo lists of one workspace, the agent session that F5 to F10 switch to: the loglet of each
/// document that it changed, and the list of the actions of the file tree (UNDO-4, FILES-136).
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Lists {
    #[serde(default)]
    pub docs: BTreeMap<String, SharedLog>,
    #[serde(default)]
    pub tree: Vec<TreeEntry>,
}

/// What zendo says when another run of zendo wrote the file after this run (FILES-146).
pub const ANOTHER: &str = "another zendo keeps the undo history of this project";

/// The form of the file that this zendo writes; a file with no form is of an older zendo, with no
/// workspaces (UNDO-19).
pub const VERSION: u32 = 1;

/// The undo lists in their file: `v` the form, `gen` the number of the write, which a second run
/// of zendo in the project sees, `base` the write that it goes over (FILES-146), and the lists of
/// each workspace. `v`, `gen` and `base` come first in the text, so that the runtime reads them
/// from its start.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Loglets {
    #[serde(default)]
    pub v: u32,
    #[serde(default, rename = "gen")]
    pub generation: u64,
    /// The number of the write that this run read at its start, and the run that wrote the text:
    /// a write goes only over a file of that number, a file of the same run, or a file with no
    /// number, so a failed write of this run makes no later one look like another run (FILES-146).
    #[serde(default)]
    pub base: u64,
    #[serde(default)]
    pub run: i64,
    #[serde(default)]
    ws: BTreeMap<usize, Lists>,
    /// The loglets of the file of an older zendo, by document: read, never written (UNDO-19).
    #[serde(default, skip_serializing)]
    docs: BTreeMap<String, SharedLog>,
}

impl Debug for Loglets {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let docs = self.ws.values().flat_map(|lists| lists.docs.keys());
        f.debug_list()
            .entries(docs.chain(self.docs.keys()))
            .finish()
    }
}

impl Loglets {
    /// The file of the loglets `docs` of the workspace 0.
    pub fn of(docs: BTreeMap<String, SharedLog>) -> Self {
        let lists = Lists {
            docs,
            tree: Vec::new(),
        };
        Self::of_workspaces(BTreeMap::from([(0, lists)]), (0, 0, 0))
    }

    /// The file of the lists `ws` of each workspace, as the write `generation` of the run `run`,
    /// which read the write `base` at its start (FILES-146).
    pub fn of_workspaces(
        ws: BTreeMap<usize, Lists>,
        (generation, base, run): (u64, u64, i64),
    ) -> Self {
        Self {
            v: VERSION,
            generation,
            base,
            run,
            ws,
            docs: BTreeMap::new(),
        }
    }

    /// The number of the write and the lists of each workspace; the loglets of a file of an older
    /// zendo go to the workspace `last`, active at the last run, with no loss (UNDO-19).
    pub fn into_workspaces(self, last: usize) -> (u64, BTreeMap<usize, Lists>) {
        let mut ws = self.ws;
        if !self.docs.is_empty() {
            ws.entry(last).or_default().docs.extend(self.docs);
        }
        (self.generation, ws)
    }

    /// The loglets as the text of their file.
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The loglet of the document `rel` in the first workspace that has one.
    pub fn get(&self, rel: &str) -> Option<&DocLog> {
        let mut docs = self
            .ws
            .values()
            .map(|lists| &lists.docs)
            .chain([&self.docs]);
        docs.find_map(|docs| docs.get(rel)).map(|doc| &**doc)
    }

    /// The number of the loglets in all workspaces.
    pub fn len(&self) -> usize {
        let docs = self.ws.values().map(|lists| lists.docs.len());
        docs.sum::<usize>() + self.docs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
#[path = "loglets_tests.rs"]
mod tests;
