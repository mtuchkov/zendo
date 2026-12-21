//! A large document whose text stays on disk (A6b draft, the read off the loop): the owners of the
//! windows of the documents (`text::windows`), one for each document, in a registry that routes
//! the answers of the runtime to them (`registry`). An owner asks the runtime for one streaming
//! scan of the file, then for the reads of the head and the tail, of the place round the view, and
//! of the place ahead of it; each read is a command with a ticket, off the loop (`owner`), and its
//! answer goes into the windows (`answer`).
//!
//! The scan gives the stamp of the file (size, times, device and inode) and a sum of the bytes of
//! each block of the index; each read names the stamp and the sums of its blocks, and a read of a
//! file that is not the file of the scan answers `Failure::Changed` (A6W-2, A6W-22). The owner
//! then scans again. A file that only grew is news, not a change (A6W-31): a read of it answers
//! its text with `grown`, a scan that saw it grow answers what it read with `more`, and the next
//! scan extends the index once the blocks of the windows, of the read that saw the last change, of
//! a spot that goes round the file, the last whole block and the last part still have their sums:
//! the windows stay (A6W-20, A6W-30, A6W-40, A6W-41). A file that changes at each scan is told as a
//! failure after `RETRIES` changes in a row, and is scanned again only when the watch tells that
//! it changed (`touched`); a touch while a scan runs waits for it (A6W-43). A late read never pushes the window of the view out of the
//! ring (A6W-3, A6W-21). The text of a read is copied into the ring on the loop: the ring is one
//! buffer of the model, which a thread of the runtime cannot write (MODEL-2).
use std::ops::Range;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::core::shared::Ticket;
pub use crate::core::shared::large_draw::Row;
use crate::text::windows::{Kind, LineIndex, Read};

mod answer;
mod asks;
mod draft;
mod draw;
mod editing;
mod owner;
mod owner_save;
mod place;
mod queries;
mod registry;
mod routes;
mod steps;
mod view;
mod write;

pub use crate::core::shared::large_doc::{Edit, Move, Part, Sized, Step, Waiting};
pub use draft::{Base, Draft, Saved, Written};
pub use editing::CONFLICT;
pub use owner::Large;
pub use registry::{LargeDocs, Msg};
pub use view::View;
pub use write::{Op, Writing};

/// The changes of the file in a row, with no good read of the part whose read saw the last change
/// between them, after which the owner stops and tells `CHANGING` (A6W-20, A6W-40).
pub const RETRIES: u32 = 3;

/// The failure of a file that changes while zendo reads it.
pub const CHANGING: &str = "the file changes while zendo reads it";

impl From<Kind> for Part {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Head => Part::Head,
            Kind::Tail => Part::Tail,
            Kind::Place => Part::Place,
        }
    }
}

/// The file as a scan saw it (A6W-2, A6W-22): its bytes, the time of its last change, the time of
/// the last change of its inode (which `touch -r` and `cp -p` do not set back), with nanoseconds,
/// and its device and inode, which a file put in its place by a rename changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    pub len: u64,
    pub modified: Option<SystemTime>,
    pub changed: Option<(i64, i64)>,
    pub file: Option<(u64, u64)>,
}

/// A scan of the file: its line index, the sum of the bytes of each block of the index (the last
/// block as far as the file goes), and its stamp.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    pub index: LineIndex,
    pub sums: Vec<u64>,
    pub stamp: Stamp,
}

/// What a read checks: the stamp of the scan, and the sums of the blocks of the read from the
/// block `first`, each of `block` bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Check {
    pub stamp: Stamp,
    pub block: u64,
    pub first: u64,
    pub sums: Vec<u64>,
}

/// Why a scan or a read gave no text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The file is not the file of the scan: another stamp, other bytes, a short read, or no file.
    Changed,
    /// The read asked for bytes past the end of the file of the scan, or for too many: a defect
    /// of the plan, not a change (A6W-23).
    Past { end: u64, len: u64 },
    /// The file does not read, with the words of the error.
    Failed(String),
}

impl Failure {
    /// The words for the view.
    pub fn words(&self) -> String {
        match self {
            Failure::Changed => CHANGING.into(),
            Failure::Past { end, len } => {
                format!("a read to byte {end} is past the end of the file, {len} bytes")
            }
            Failure::Failed(words) => words.clone(),
        }
    }
}

/// What the owner of a large document asks the runtime: it answers with a `News`.
#[derive(Clone, Debug)]
pub enum Cmd {
    /// Scan the file `path` once, as a stream, for its line index, its sums and its stamp; a file
    /// that only grew since the scan `known` is read from its old end, once the bytes `held` (of the
    /// windows, of the read that saw the last change, and of the spot) have their sums (A6W-20,
    /// A6W-30, A6W-40, A6W-41).
    Index {
        doc: u64,
        ticket: Ticket,
        path: PathBuf,
        known: Option<Box<Scan>>,
        held: Vec<Range<u64>>,
    },
    /// Read the bytes of `read` of the file `path`, and only them, for `part`, if the file is
    /// still the file that `check` names.
    Read {
        doc: u64,
        part: Part,
        ticket: Ticket,
        path: PathBuf,
        read: Read,
        check: Box<Check>,
    },
    /// Save the edits of `draft` over the file `path` if it still has the bytes of the base of the
    /// draft (DOC-31, A6W-102). It goes in order with the writes of the documents (WRITE-1).
    Save {
        doc: u64,
        ticket: Ticket,
        path: PathBuf,
        draft: Box<Draft>,
    },
}

/// The answer of a `Cmd`, with its document and ticket.
#[derive(Debug)]
pub enum News {
    /// `grown`: the scan extended the index of its `known` scan; `more`: the file grew while the
    /// scan read it, and the scan holds the bytes up to the length at its start (A6W-31).
    Indexed {
        doc: u64,
        ticket: Ticket,
        answer: Result<Box<Scan>, Failure>,
        grown: bool,
        more: bool,
    },
    /// `grown`: the file grew since the scan; the text of the read is right all the same.
    Read {
        doc: u64,
        part: Part,
        ticket: Ticket,
        read: Read,
        answer: Result<Vec<u8>, Failure>,
        grown: bool,
    },
    /// What the save of `path` did, or the words of its failure.
    Saved {
        doc: u64,
        ticket: Ticket,
        path: PathBuf,
        answer: Result<Saved, String>,
    },
}

impl Cmd {
    /// The answer of the command when it did not run to its end, with the words `error`.
    pub fn failed(self, error: String) -> News {
        match self {
            Cmd::Index { doc, ticket, .. } => News::Indexed {
                doc,
                ticket,
                answer: Err(Failure::Failed(error)),
                grown: false,
                more: false,
            },
            Cmd::Read {
                doc,
                part,
                ticket,
                read,
                ..
            } => News::Read {
                doc,
                part,
                ticket,
                read,
                answer: Err(Failure::Failed(error)),
                grown: false,
            },
            Cmd::Save {
                doc, ticket, path, ..
            } => News::Saved {
                doc,
                ticket,
                path,
                answer: Err(error),
            },
        }
    }
}

impl News {
    /// The document that the answer is for.
    pub fn doc(&self) -> u64 {
        match self {
            News::Indexed { doc, .. } | News::Read { doc, .. } | News::Saved { doc, .. } => *doc,
        }
    }
}

/// What the large documents tell their parent (COMP-3): a command for the runtime, the cancel of
/// a request that is not needed any more, or words for the status line.
#[derive(Debug)]
pub enum Out {
    /// A scan, a read or a save for the runtime.
    Do(Cmd),
    /// The request `ticket` of `part` of the document `doc` waits no more (TICKET-7).
    Cancel {
        doc: u64,
        part: Part,
        ticket: Ticket,
    },
    /// Words for the status line.
    Flash(String),
    /// A save met a backup that waits for the choice of the user: the docs group, the parent of
    /// the large documents and of the backups, gives it to the backups (COMP-3, WRITE-26).
    Backup(Waiting),
    /// The view went to the line `line` of a place of an open that a later scan counted: the words
    /// that the file has no such line go (A6W-120).
    Reached(usize),
    /// Edits are in no file, or a save did not write, so zendo may not leave with them (WRITE-7,
    /// WRITE-34). It is told for each such answer or exit, also when no quit is pending; the
    /// sender decides what it means: a pending quit stays open once, else nothing.
    Stays,
}

impl Out {
    /// The cancel of the request `ticket` of `part` of `doc`, when there is one: a field gives it
    /// with a new request or with the end of the one that waits.
    pub fn cancel(doc: u64, part: Part, ticket: Option<Ticket>) -> Option<Out> {
        ticket.map(|ticket| Out::Cancel { doc, part, ticket })
    }
}

#[cfg(test)]
#[path = "large_tests.rs"]
mod tests;
