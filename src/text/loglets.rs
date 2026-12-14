//! The loglets of the documents as their file holds them (UNDO-4, ADR 0014): for each document,
//! by its repository path, the operations of undo and redo, the head, and the text at the head.
//! A copy of a loglet shares its text and its operations: the runtime makes the text of the file
//! from a copy, so that the loop copies no text of a document (BUDGET-1). `core::logs` keeps the
//! loglets, and `setup::logs` reads and writes their file.
use crate::text::loglet::Loglet;
use crate::text::shared::Shared;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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

    /// The last save of the document.
    pub fn at(&self) -> DateTime<Local> {
        self.0.at
    }
}

impl std::ops::Deref for SharedLog {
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

/// The loglets of the documents in their file.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Loglets {
    #[serde(default)]
    docs: BTreeMap<String, SharedLog>,
}

impl std::fmt::Debug for Loglets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.docs.keys()).finish()
    }
}

impl Loglets {
    /// The file of the loglets `docs`.
    pub fn of(docs: BTreeMap<String, SharedLog>) -> Self {
        Self { docs }
    }

    /// The loglets of the file, by document.
    pub fn into_docs(self) -> BTreeMap<String, SharedLog> {
        self.docs
    }

    /// The loglets as the text of their file.
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn get(&self, rel: &str) -> Option<&DocLog> {
        self.docs.get(rel).map(|doc| &**doc)
    }

    pub fn len(&self) -> usize {
        self.docs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.docs.is_empty()
    }
}

#[cfg(test)]
#[path = "loglets_tests.rs"]
mod tests;
