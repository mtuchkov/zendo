//! The plain data of the commands of the work on a document and of the news that the runtime
//! answers (WORK-8, WORK-14, COMP-6): a diff of the delta pane, the text of its changes, the text
//! of its base. The runtime does the work; the work decides. No model lives here.
use crate::core::shared::Ticket;
use crate::core::shared::tree::base::{AtBase, Rev};
use crate::text::decor::{DeltaText, DiffAsk};
use std::path::PathBuf;

/// Scrolls and clicks that make a visit count, when there is no edit (WORK-1).
pub const ENGAGED: u32 = 12;

/// A diff of the delta pane that the cache of the view has: the key of its input, its document,
/// and its rows; none: no change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diffed {
    pub key: u64,
    pub path: PathBuf,
    pub rows: Option<usize>,
}

/// What the runtime tells the work: the root gives it on through the docs group (COMP-6).
#[derive(Debug)]
pub enum News {
    /// A diff came into the cache of the view, which keeps the diffs with these keys.
    Diffed(Box<Diffed>, Vec<u64>),
    /// The diff of the input with this key failed (FAIL-1).
    DiffFailed(u64),
    /// The text `diff` of the changes of the note, against `label`, came (WORK-8).
    Told { label: String, diff: String },
    /// The text of `rel` at the base came for `ticket`; none inside: a new file, or why the base
    /// was not read (WORK-14, WORK-17).
    Read {
        rel: String,
        ticket: Ticket,
        read: Box<AtBase>,
    },
}

/// A command of the work, which the root gives to the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// The diff of the delta pane into the cache of the view (ASYNC-4).
    Diff(Box<DiffAsk>),
    /// The text of the changes of the note, for the chat (WORK-8).
    DeltaText(Box<DeltaText>),
    /// The text of `rel` in the repository `root` at the commit `rev`, for `ticket`; none: git
    /// HEAD (WORK-14).
    Read {
        rel: String,
        ticket: Ticket,
        root: PathBuf,
        rev: Option<Rev>,
    },
}
