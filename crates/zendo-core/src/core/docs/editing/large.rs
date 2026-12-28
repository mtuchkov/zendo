//! A large document whose text stays on disk (A6b draft, the read off the loop): the owners of the
//! windows of the documents (`text::windows`), one for each document, in a registry that routes
//! the answers of the runtime to them (`registry`). An owner asks the runtime for one streaming
//! scan of the file, then for the reads of the head and the tail, of the place round the view, and
//! of the place ahead of it; each read is a command with a ticket, off the loop (`owner`), and its
//! answer goes into the windows (`answer`).
//!
//! The scan gives the stamp of the file (size, times, device and inode) and a sum of the bytes of
//! each block of the index; each read names the stamp and the sums of its blocks, and a read of a
//! file that is not the file of the scan answers `Failure::Changed` (A6W-2, A6W-22). The owner then
//! scans again. A file that only grew is news, not a change (A6W-31): a read of it answers its text
//! with `grown`, a scan that saw it grow answers what it read with `more`, and the next scan
//! extends the index once the blocks of the windows, of the read that saw the last change, of a
//! spot that goes round the file, the last whole block and the last part still have their sums: the
//! windows stay (A6W-20, A6W-30, A6W-40, A6W-41). A file that changes at each scan is told as a
//! failure after `RETRIES` changes in a row, and is scanned again only when the watch tells that it
//! changed (`touched`); a touch while a scan runs waits for it (A6W-43). A late read never pushes
//! the window of the view out of the ring (A6W-3, A6W-21). The text of a read is copied into the
//! ring on the loop: the ring is one buffer of the model, which a thread of the runtime cannot
//! write (MODEL-2).
use crate::core::shared::Ticket;
pub use crate::core::shared::large_draw::Row;
#[cfg(test)]
use crate::text::windows::{LineIndex, Read};

mod answer;
mod asks;
mod draw;
mod editing;
mod owner;
mod owner_copy;
mod owner_save;
mod place;
mod queries;
mod registry;
mod routes;
mod steps;
mod view;
mod write;

pub use crate::core::shared::large_doc::{Edit, Move, Part, Step};
pub use crate::core::shared::large_draft::{Draft, Saved, Written};
pub use crate::core::shared::large_read::{Check, Cmd, Failure, News, Out, Scan, Stamp};
pub use owner::Large;
pub use registry::{LargeDocs, Msg};
pub use view::View;
pub use write::Writing;

/// The changes of the file in a row, with no good read of the part whose read saw the last change
/// between them, after which the owner stops and tells `CHANGING` (A6W-20, A6W-40).
pub const RETRIES: u32 = 3;

/// The cancel of the request `ticket` of `part` of `doc`, when there is one: a field gives it with
/// a new request or with the end of the one that waits.
fn cancel(doc: u64, part: Part, ticket: Option<Ticket>) -> Option<Out> {
    ticket.map(|ticket| Out::Cancel { doc, part, ticket })
}

#[cfg(test)]
#[path = "large_tests.rs"]
mod tests;
