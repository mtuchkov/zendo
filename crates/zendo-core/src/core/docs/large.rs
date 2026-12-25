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
use crate::core::shared::Ticket;
pub use crate::core::shared::large_draw::Row;
#[cfg(test)]
use crate::text::windows::{LineIndex, Read};

mod answer;
mod asks;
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
pub use crate::core::shared::large_draft::{Base, Draft, Saved, Written};
pub use crate::core::shared::large_read::{CHANGING, Check, Cmd, Failure, News, Scan, Stamp};
pub use editing::CONFLICT;
pub use owner::Large;
pub use registry::{LargeDocs, Msg};
pub use view::View;
pub use write::{Op, Writing};

/// The changes of the file in a row, with no good read of the part whose read saw the last change
/// between them, after which the owner stops and tells `CHANGING` (A6W-20, A6W-40).
pub const RETRIES: u32 = 3;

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
