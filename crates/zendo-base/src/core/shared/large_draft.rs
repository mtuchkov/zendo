//! The edits of a large document bound to the scan whose lines they count (A6b, the user
//! 2026-12-09; A6W-102). The line numbers of the edits are lines of the file as one scan saw it:
//! the draft keeps the bytes of that scan (its length, its block and the sum of each block), and a
//! new scan does not change them. The save writes only over a file that still has those bytes
//! (WRITE-10); a draft over a scan that is not the scan of the file now is a conflict, never a
//! write, also when the file has as many lines as before.

use crate::core::shared::large_doc::Waiting;
use crate::core::shared::large_read::{Scan, Stamp};
use crate::text::windows::Edits;
use std::mem;

/// What the save of a draft did (DOC-31).
#[derive(Debug)]
pub enum Saved {
    /// The file holds the edited text: the bytes that the save wrote.
    Written(Written),
    /// The file is not the file that the edits are over, or is gone: nothing is written.
    Changed,
    /// A backup `name~~` waits for the choice of the user: nothing is written (WRITE-26).
    Waits(Waiting),
    /// The file is not the base: it keeps the bytes from outside, and the edited text is in a new
    /// backup `name~~`, which waits for the choice of the user (DOC-38, DOC-43, WRITE-19).
    Kept(Waiting),
    /// The file is not the base: the edits merged with it by lines, and the file holds these bytes
    /// (DOC-38, WRITE-12).
    Merged(Written),
}

/// The copy of the base of a draft in the folder of the copies (DOC-37, ADR 0053): the save merges
/// over the copy `held`, and puts the bytes that it writes into the copy `next`. A save with no copy
/// keeps the edits beside a file only when it grew (DOC-43). The core names the copies; the runtime
/// names their files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Copy {
    pub held: u64,
    pub next: u64,
}

/// The bytes that a save wrote, as a scan sees them: their length and the sum of each block of
/// `block` bytes. The draft starts over the scan after the save only when that scan saw these
/// bytes: a change from outside after the write is a conflict, not a base (A6W-132).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub len: u64,
    pub block: u64,
    pub sums: Vec<u64>,
    /// The copy `next` of the save holds these bytes (DOC-37).
    pub copied: bool,
    /// The words of the failure of the renewal of the copy, when the save had a copy and wrote the
    /// file but could not renew it (DOC-40).
    pub copy_failed: Option<String>,
}

impl Written {
    /// Whether `scan` saw the bytes that the save wrote.
    pub fn is_of(&self, scan: &Scan) -> bool {
        scan.stamp.len == self.len && scan.index.block() == self.block && scan.sums == self.sums
    }
}

/// The bytes of the file that the edits of a draft are over: the stamp of the scan, the bytes of a
/// block of its index, and the sum of each block, the last block as far as the file goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base {
    stamp: Stamp,
    block: u64,
    sums: Vec<u64>,
}

impl Base {
    /// The stamp of the scan: its length is the length of the file.
    pub fn stamp(&self) -> &Stamp {
        &self.stamp
    }

    /// The bytes of a block.
    pub fn block(&self) -> u64 {
        self.block
    }

    /// The sum of each block, from the first one.
    pub fn sums(&self) -> &[u64] {
        &self.sums
    }
}

/// The edits of a large document and the base whose lines they count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    base: Base,
    edits: Edits,
    /// The edits over the same base that a save already merged into the file: the next merge is
    /// over the text that they make, so that only the edits made since meet the changes from
    /// outside (DOC-38).
    merged: Option<Edits>,
}

impl Draft {
    /// No edit yet over the file of `scan`.
    pub fn new(scan: &Scan) -> Self {
        let base = Base {
            stamp: scan.stamp,
            block: scan.index.block(),
            sums: scan.sums.clone(),
        };
        Self {
            base,
            edits: Edits::new(scan.index.lines()),
            merged: None,
        }
    }

    /// No edit yet over the bytes `written` that a save wrote, of `lines` lines: the base of the
    /// keys typed during that save when the scan after it saw other bytes (DOC-44).
    pub fn over_written(written: &Written, lines: usize) -> Self {
        let base = Base {
            stamp: Stamp {
                len: written.len,
                ..Stamp::default()
            },
            block: written.block,
            sums: written.sums.clone(),
        };
        Self {
            base,
            edits: Edits::new(lines),
            merged: None,
        }
    }

    pub fn base(&self) -> &Base {
        &self.base
    }

    pub fn edits(&self) -> &Edits {
        &self.edits
    }

    /// The edits, to edit: the lines of the file that they are over stay those of the base.
    pub fn edits_mut(&mut self) -> &mut Edits {
        &mut self.edits
    }

    /// The edits that a save already merged into the file (DOC-38).
    pub fn merged(&self) -> Option<&Edits> {
        self.merged.as_ref()
    }

    /// The edits `merged` are in the file now, or none is.
    pub fn set_merged(&mut self, merged: Option<Edits>) {
        self.merged = merged;
    }

    /// Whether `scan` saw the bytes of the base: the same length, the same blocks and the same
    /// sums. The times of the stamp are not compared: a file whose bytes did not change is no
    /// change (WRITE-10). A scan that saw other bytes, also with as many lines, makes the edits a
    /// conflict.
    pub fn is_over(&self, scan: &Scan) -> bool {
        scan.stamp.len == self.base.stamp.len
            && scan.index.block() == self.base.block
            && scan.sums == self.base.sums
    }

    /// The memory that the draft holds: the edits and the sums of the base.
    pub fn memory(&self) -> usize {
        self.edits.memory()
            + self.merged.as_ref().map_or(0, Edits::memory)
            + self.base.sums.capacity() * mem::size_of::<u64>()
    }
}

#[cfg(test)]
#[path = "large_draft_tests.rs"]
mod tests;
