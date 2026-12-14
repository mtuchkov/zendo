//! The edits of a large document bound to the scan whose lines they count (A6b, the user
//! 2026-12-09; A6W-102). The line numbers of the edits are lines of the file as one scan saw it:
//! the draft keeps the bytes of that scan (its length, its block and the sum of each block), and a
//! new scan does not change them. The save writes only over a file that still has those bytes
//! (WRITE-10); a draft over a scan that is not the scan of the file now is a conflict, never a
//! write, also when the file has as many lines as before.
use std::path::PathBuf;

use super::{Scan, Stamp};
use crate::core::shared::BaseHash;
use crate::text::windows::Edits;
use crate::core::conflicts;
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
}

/// The bytes that a save wrote, as a scan sees them: their length and the sum of each block of
/// `block` bytes. The draft starts over the scan after the save only when that scan saw these
/// bytes: a change from outside after the write is a conflict, not a base (A6W-132).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub len: u64,
    pub block: u64,
    pub sums: Vec<u64>,
}

impl Written {
    /// Whether `scan` saw the bytes that the save wrote.
    pub fn is_of(&self, scan: &Scan) -> bool {
        scan.stamp.len == self.len && scan.index.block() == self.block && scan.sums == self.sums
    }
}

/// A backup that stops a save, without the text of the two files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub path: PathBuf,
    pub backup: PathBuf,
    /// The file; none when it is not there.
    pub file: Option<Sized>,
    /// The backup; none when it does not read as a file.
    pub kept: Option<Sized>,
}

impl Waiting {
    /// The two files as the question of a backup shows them: the bytes and the hash of each, not
    /// their text (A6W-110).
    pub fn found(&self) -> conflicts::Found {
        use crate::core::conflicts::{Found, Version, Versions};
        let version = |sized: &Option<Sized>| sized.as_ref().map_or(Version::Missing, |sized| Version::Large { len: sized.len, hash: sized.hash.clone() });
        Found::Both(Versions { file: version(&self.file), backup: version(&self.kept) })
    }
}

/// One of the two files of a backup that waits: its bytes, and the hash of its bytes, the hash that
/// a choice of the user names (`conflicts::Cmd::Choose`, WRITE-29).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sized {
    pub len: u64,
    pub hash: BaseHash,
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
}

impl Draft {
    /// No edit yet over the file of `scan`.
    pub fn new(scan: &Scan) -> Self {
        let base = Base { stamp: scan.stamp, block: scan.index.block(), sums: scan.sums.clone() };
        Self { base, edits: Edits::new(scan.index.lines()) }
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

    /// Whether `scan` saw the bytes of the base: the same length, the same blocks and the same
    /// sums. The times of the stamp are not compared: a file whose bytes did not change is no
    /// change (WRITE-10). A scan that saw other bytes, also with as many lines, makes the edits a
    /// conflict.
    pub fn is_over(&self, scan: &Scan) -> bool {
        scan.stamp.len == self.base.stamp.len && scan.index.block() == self.base.block && scan.sums == self.base.sums
    }

    /// The memory that the draft holds: the edits and the sums of the base.
    pub fn memory(&self) -> usize {
        self.edits.memory() + self.base.sums.capacity() * mem::size_of::<u64>()
    }
}

#[cfg(test)]
#[path = "draft_tests.rs"]
mod tests;
