//! The diffs of the delta pane in the cache of the view (VIEW-4, ASYNC-4, WORK-5): `update` asks
//! for the diff of the input of the pane, the runtime makes its rows with no theme away from the
//! loop of the UI and keeps them here under the key of the input, with no ticket (TICKET-9). The
//! last diffs stay, so that the view shows the old one until the model takes the new one (VIEW-7).
use super::Decor;
use crate::text::ink::{Ink, Row};
use std::mem;
use std::path::PathBuf;
use std::sync::Arc;

/// The diffs that the cache keeps: the two that the model names (the last one of the document
/// that shows and of the one before it) and a newer one, which comes before the model takes it.
const KEEP: usize = 3;

/// The bytes that the diffs of the cache hold at most, but the two newest: a rewrite of 20,000
/// lines is a diff of about 25 MB (D26-6). The one before the newest stays, so that the pane shows
/// it until the model takes the newest (D26-11).
const BYTES: usize = 64 << 20;

/// The newest diffs that the bound of the bytes does not drop.
const NEWEST: usize = 2;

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

/// An ask for the text of the changes of a note, for a question about them (WORK-8): what the
/// delta compares with, the path of the note, and the two texts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeltaText {
    pub label: String,
    pub rel: String,
    pub old: String,
    pub new: String,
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
        self.diffs
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, d)| &**d)
    }

    /// The diff `diff` of the input with the key `key` is in the cache, the newest one: the keys of
    /// the diffs that the cache keeps, the oldest first.
    pub fn keep_diff(&mut self, key: u64, diff: Diff) -> Vec<u64> {
        self.keep_within(key, diff, BYTES)
    }

    /// The diff of the input with the key `key` that the cache has comes again, as the newest one:
    /// its rows, and the keys of the diffs that the cache keeps (VIEW-7, BUDGET-1).
    pub fn reuse_diff(&mut self, key: u64) -> Option<(Option<usize>, Vec<u64>)> {
        let at = self.diffs.iter().position(|(k, _)| *k == key)?;
        let entry = self.diffs.remove(at)?;
        let rows = entry.1.rows.as_ref().map(Vec::len);
        self.diffs.push_back(entry);
        Some((rows, self.diff_keys()))
    }

    /// `keep_diff` with the diffs bound by `bytes`: the oldest go while the diffs are heavier, the
    /// two newest stay.
    fn keep_within(&mut self, key: u64, diff: Diff, bytes: usize) -> Vec<u64> {
        self.diffs.retain(|(k, _)| *k != key);
        self.diffs.push_back((key, Arc::new(diff)));
        while self.diffs.len() > KEEP
            || (self.diffs.len() > NEWEST
                && self.diffs.iter().map(|(_, d)| weight(d)).sum::<usize>() > bytes)
        {
            self.diffs.pop_front();
        }
        self.diff_keys()
    }

    fn diff_keys(&self) -> Vec<u64> {
        self.diffs.iter().map(|(k, _)| *k).collect()
    }
}

/// The bytes that a diff holds, about: each row, its text and its inks.
fn weight(diff: &Diff) -> usize {
    let row = |r: &Row| {
        mem::size_of::<Row>() + r.text.len() + r.inks.len() * mem::size_of::<(usize, usize, Ink)>()
    };
    diff.rows
        .as_ref()
        .map_or(0, |rows| rows.iter().map(row).sum())
}

#[cfg(test)]
#[path = "decor_delta_tests.rs"]
mod tests;
