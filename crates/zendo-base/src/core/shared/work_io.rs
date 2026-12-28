//! The plain data of the commands of the work on a document and of the news that the runtime
//! answers (WORK-8, WORK-14, COMP-6): a diff of the delta pane, the text of its changes, the text
//! of its base, and what the work tells its parent. The runtime does the work; the work decides.
//! No model lives here.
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

/// What the delta and the visit tell their parent.
#[derive(Debug)]
pub enum Out {
    /// The pane is open, or closed.
    Open(bool),
    /// A command for the runtime, in the order of the commands of the step.
    Do(Cmd),
    /// The read of the text at the base with this ticket is old: a new one replaced it, or the
    /// pane closed (TICKET-6, TICKET-7).
    Cancel(Ticket),
    /// A visit of `path` that counted as work ended, with its scrolls and clicks and whether it
    /// edited the document (WORK-1, WORK-4).
    Ended {
        path: PathBuf,
        interactions: u32,
        edited: bool,
    },
    /// The changes of the note against `label` came: the chat asks about them (WORK-8).
    Changes { label: String, diff: String },
    /// The note has no changes to ask about.
    NoChanges,
    /// Let the visit follow the note on screen (WORK-1).
    SyncVisit,
    /// The diff of the input `key` of `path`, at `width`, needs an ask: the cache has none, and no
    /// ask runs (ASYNC-4, VIEW-4).
    DiffWanted {
        path: PathBuf,
        key: u64,
        width: usize,
    },
    /// The document of the visit that counts as work, if any (WORK-1).
    CountedVisit(Option<PathBuf>),
    /// The default base `main` of the worktree `dir` is missing, and `origin/main` is there to make
    /// it from (FILES-147).
    NeedMain(PathBuf),
}
