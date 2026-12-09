//! The owners of the large documents that are open, by their numbers: the registry gives each
//! document that opens a new number, never one that it gave before, so that a late answer for a
//! closed document finds no owner, and the abort handles of two documents never share a key
//! (A6W-25). It routes each answer of the runtime to the owner of its document (A6W-26).
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

use super::{Large, LargeMsg};
use crate::core::app::Cmd;
use crate::text::windows::Shape;

#[derive(Debug, Default)]
pub struct LargeDocs {
    /// The number of the next document.
    next: u64,
    owners: BTreeMap<u64, Large>,
}

impl LargeDocs {
    /// Opens the document at `path`: its number, and the command of its scan.
    pub fn open(&mut self, path: PathBuf, shape: Shape) -> (u64, Vec<Cmd>) {
        let doc = self.next;
        self.next += 1;
        let (owner, cmds) = Large::open(doc, path, shape);
        self.owners.insert(doc, owner);
        (doc, cmds)
    }

    pub fn get(&self, doc: u64) -> Option<&Large> {
        self.owners.get(&doc)
    }

    /// The view of the document `doc` shows `view`.
    pub fn show(&mut self, doc: u64, view: Range<usize>) -> Vec<Cmd> {
        self.owners.get_mut(&doc).map(|owner| owner.show(view)).unwrap_or_default()
    }

    /// The view of the document `doc` will show `lines` soon: read them ahead.
    pub fn ahead(&mut self, doc: u64, lines: Range<usize>) -> Vec<Cmd> {
        self.owners.get_mut(&doc).map(|owner| owner.ahead(lines)).unwrap_or_default()
    }

    /// The document `doc` closes: its owner goes, and the requests that wait are cancelled.
    pub fn close(&mut self, doc: u64) -> Vec<Cmd> {
        self.owners.remove(&doc).map(|mut owner| owner.close()).unwrap_or_default()
    }

    /// An answer of the runtime goes to the owner of its document; an answer for a document that
    /// closed is dropped.
    pub fn update(&mut self, msg: LargeMsg) -> Vec<Cmd> {
        self.owners.get_mut(&msg.doc()).map(|owner| owner.update(msg)).unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
