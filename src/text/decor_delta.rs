//! The diffs of the delta pane in the cache of the view (VIEW-4, ASYNC-4, WORK-5): `update` asks
//! for the diff of the input of the pane, the runtime makes its rows with no theme away from the
//! loop of the UI and keeps them here under the key of the input, with no ticket (TICKET-9). The
//! last diffs stay, so that the view shows the old one until the model takes the new one (VIEW-7).
use super::Decor;
use crate::text::ink::Row;
use std::path::PathBuf;
use std::sync::Arc;

/// The diffs that the cache keeps: the one that the model shows and the newer ones.
const KEEP: usize = 4;

/// An ask for the diff of the delta pane: the key of its input, the document, what the diff
/// compares with, the two texts and the width of the rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffAsk {
    pub key: u64,
    pub path: PathBuf,
    pub label: String,
    pub old: String,
    pub new: String,
    pub width: usize,
}

/// A diff of the delta pane: what it compares with, the lines added and removed, and its rows
/// with no theme; none: no change.
#[derive(Debug, PartialEq, Eq)]
pub struct Diff {
    pub label: String,
    pub added: usize,
    pub removed: usize,
    pub rows: Option<Vec<Row>>,
}

impl Decor {
    /// The diff of the input with the key `key`, when the cache has it.
    pub fn diff(&self, key: u64) -> Option<&Diff> {
        self.diffs.iter().find(|(k, _)| *k == key).map(|(_, d)| &**d)
    }

    /// The diff `diff` of the input with the key `key` is in the cache, the newest one.
    pub fn keep_diff(&mut self, key: u64, diff: Diff) {
        self.diffs.retain(|(k, _)| *k != key);
        if self.diffs.len() >= KEEP {
            self.diffs.pop_front();
        }
        self.diffs.push_back((key, Arc::new(diff)));
    }
}
