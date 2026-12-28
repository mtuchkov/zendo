//! The plain data of a scan, a read and a save of a large document whose text stays on disk (A6b
//! draft, the read off the loop): the commands that the large documents give the runtime and the
//! news that it answers, with the stamp of the file, its scan and the failures of a read (A6W-2,
//! A6W-22, A6W-23), and what the large documents tell their parent. The runtime reads and writes
//! the file; the large documents decide. No model lives here.
use std::ops::Range;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::core::shared::Ticket;
use crate::core::shared::large_doc::{Part, Waiting};
use crate::core::shared::large_draft::{Base, Copy, Draft, Saved};
use crate::text::windows::{LineIndex, Read};

/// The failure of a file that changes while zendo reads it.
pub const CHANGING: &str = "the file changes while zendo reads it";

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
    /// that only grew since the scan `known` is read from its old end, once the bytes `held` (of
    /// the windows, of the read that saw the last change, and of the spot) have their sums (A6W-20,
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
        copy: Option<Copy>,
    },
    /// Copy the file `path` into the copy `key` of the document, if it has the bytes of `base`
    /// (DOC-37, ADR 0053). It goes in order with the saves.
    Keep {
        doc: u64,
        ticket: Ticket,
        path: PathBuf,
        base: Box<Base>,
        key: u64,
    },
    /// Remove the copy `key` of the document, if it is there (DOC-37). In order with the saves.
    Forget { doc: u64, key: u64 },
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
    /// Whether the copy `key` holds the base: false when the file is not the base any more; or
    /// the words of its failure (DOC-37, DOC-40).
    Kept {
        doc: u64,
        ticket: Ticket,
        key: u64,
        answer: Result<bool, String>,
    },
    /// A copy was removed, or a removal failed: the core waits for neither.
    Forgot { doc: u64 },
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
            Cmd::Keep {
                doc, ticket, key, ..
            } => News::Kept {
                doc,
                ticket,
                key,
                answer: Err(error),
            },
            // A copy that a removal leaves goes at the next start (DOC-41).
            Cmd::Forget { doc, .. } => News::Forgot { doc },
        }
    }
}

impl News {
    /// The document that the answer is for.
    pub fn doc(&self) -> u64 {
        match self {
            News::Indexed { doc, .. }
            | News::Read { doc, .. }
            | News::Saved { doc, .. }
            | News::Kept { doc, .. }
            | News::Forgot { doc } => *doc,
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
    /// A save kept the text of zendo in a new backup `name~~`, which waits for the choice of the
    /// user: the backups ask about it as about the backup of a conflict of a note (WRITE-19).
    Kept(Waiting),
    /// The view went to the line `line` of a place of an open that a later scan counted: the words
    /// that the file has no such line go (A6W-120).
    Reached(usize),
    /// Edits are in no file, or a save did not write, so zendo may not leave with them (WRITE-7,
    /// WRITE-34). It is told for each such answer or exit, also when no quit is pending; the
    /// sender decides what it means: a pending quit stays open once, else nothing.
    Stays,
}
