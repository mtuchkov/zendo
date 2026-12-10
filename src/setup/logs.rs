//! The loglets of the documents in `.zendo/db.log.json` (UNDO-4, ADR 0014): for each document, by
//! its repository path, the operations of undo and redo, the head, and the text at the head. The
//! chat input and the text fields keep their loglets in memory (UNDO-5). A copy of the loglets
//! shares their texts and their operations: the runtime makes the text of the file from it, so
//! that the loop copies no text of a document (BUDGET-1).
use crate::text::loglet::Loglet;
use crate::text::shared::Shared;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

/// The most documents that the file keeps; the documents that the user changed last stay.
pub const MAX_DOCS: usize = 64;

pub const FILE: &str = "db.log.json";

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Logs {
    #[serde(default, with = "shared_docs")]
    docs: BTreeMap<String, Arc<DocLog>>,
}

/// The loglets of the documents in the file as the documents with their loglets, each one shared
/// in the model.
mod shared_docs {
    use super::{Arc, BTreeMap, DocLog};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(docs: &BTreeMap<String, Arc<DocLog>>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(docs.iter().map(|(rel, doc)| (rel, &**doc)))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, Arc<DocLog>>, D::Error> {
        BTreeMap::<String, DocLog>::deserialize(d).map(|docs| docs.into_iter().map(|(rel, doc)| (rel, Arc::new(doc))).collect())
    }
}

impl std::fmt::Debug for Logs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.docs.keys()).finish()
    }
}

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

impl Logs {
    /// The loglets of the repository; none when the file is not there or is broken (UNDO-11).
    pub fn load(root: &Path) -> Self {
        fs::read_to_string(super::state::dir(root).join(FILE)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    /// The loglets as the text of their file.
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Write the file atomically: a temp file, then a rename.
    pub fn save(&self, root: &Path) {
        let d = super::state::dir(root);
        if fs::create_dir_all(&d).is_err() {
            return;
        }
        super::state::ignore(&d);
        if let Ok(s) = serde_json::to_string(self) {
            let tmp = d.join(format!("{FILE}.tmp"));
            if fs::write(&tmp, s).is_ok() {
                let _ = fs::rename(&tmp, d.join(FILE));
            }
        }
    }

    pub fn get(&self, rel: &str) -> Option<&DocLog> {
        self.docs.get(rel).map(|doc| &**doc)
    }

    /// The loglet of the document `rel` and the text at its head. An empty loglet takes the
    /// document out; over MAX_DOCS, the document saved first goes.
    /// `at` is the time of the save: the caller brings it (MSG-3).
    pub fn put(&mut self, rel: &str, log: Loglet, text: Shared, at: chrono::DateTime<Local>) {
        if log.is_empty() {
            self.docs.remove(rel);
            return;
        }
        self.docs.insert(rel.to_string(), Arc::new(DocLog { text, log, at }));
        while self.docs.len() > MAX_DOCS {
            let oldest = self.docs.iter().min_by_key(|(_, d)| d.at).map(|(k, _)| k.clone());
            oldest.map(|k| self.docs.remove(&k));
        }
    }

    /// The document `rel` is gone. True when it had a loglet.
    pub fn remove(&mut self, rel: &str) -> bool {
        self.docs.remove(rel).is_some()
    }

    /// The document `old` is `new` now. True when it had a loglet.
    pub fn rename(&mut self, old: &str, new: &str) -> bool {
        let log = self.docs.remove(old);
        log.map(|log| self.docs.insert(new.to_string(), log)).is_some()
    }

    pub fn len(&self) -> usize {
        self.docs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.docs.is_empty()
    }
}

#[cfg(test)]
#[path = "logs_tests.rs"]
mod tests;
