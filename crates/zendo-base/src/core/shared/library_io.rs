//! The plain data of the commands of the library of documents and of the news that the runtime
//! answers (ADR 0008, COMP-6): a load of the documents, an open, the folders of a question, a look
//! at the disk, the hashes of files and of a note, the changes of a worktree. The runtime does the
//! work; the library decides. No model lives here.
use crate::core::shared::disk::{Look, Seen};
use crate::core::shared::note::Note;
use crate::core::shared::{Ticket, Visible, Wrap};
use crate::text::markdown;
use crate::text::shared::Shared;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A command of the library, which the runtime does (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Read the documents of load `ticket`: the notes of `dir`, the files `extra`, and the open
    /// note `open` whatever its size (TICKET-1, A6W-91).
    LoadNotes {
        ticket: Ticket,
        dir: PathBuf,
        extra: Vec<PathBuf>,
        open: Option<PathBuf>,
    },
    /// Read, parse and wrap the document `path` for the open `ticket`, from `text` when the library
    /// has it, at the wrap `wrap`, with the part of the screen `visible` (DOC-9).
    OpenDocument {
        ticket: u64,
        path: PathBuf,
        text: Option<String>,
        wrap: Wrap,
        visible: Visible,
    },
    /// List the folders in the folder `parent` of the repository `root`.
    ListFolders { root: PathBuf, parent: String },
    /// Look at the disk: the facts beside the documents.
    LookAtDisk(Look),
    /// Which files of `known` (path from `root`, hash of the text) changed, for the marks of the
    /// tree (TICKET-4).
    HashFiles {
        ticket: Ticket,
        root: PathBuf,
        known: Vec<(String, String)>,
    },
    /// The hash of a text of the library (BUDGET-1).
    HashNote { body: Shared },
    /// The changes of the worktree `wt` of the repository `root` against the merge base with
    /// `base`, the chosen one or none for the default, with the name of the base for the prompt
    /// (FILES-93, FILES-97).
    WorktreeDiff {
        root: PathBuf,
        wt: PathBuf,
        base: Option<String>,
        name: String,
    },
}

impl Cmd {
    /// The command goes with the commands of the root, in the order of the step, as the root sent
    /// it before the docs group; the other ones go after them.
    pub fn with_root(&self) -> bool {
        matches!(
            self,
            Cmd::ListFolders { .. }
                | Cmd::LookAtDisk(_)
                | Cmd::HashFiles { .. }
                | Cmd::WorktreeDiff { .. }
        )
    }

    /// The order of the command among the commands of its kind counts: a load reads after the
    /// writes that were asked for before it; a walk of git or of a large repository must not hold
    /// a write (ADR 0009).
    pub fn in_order(&self) -> bool {
        matches!(self, Cmd::LoadNotes { .. })
    }

    /// The ticket of a request that a cancel names: of a load of the documents, and of an ask of
    /// the marks of the tree (TICKET-6).
    pub fn ticket(&self) -> Option<(Asked, Ticket)> {
        match self {
            Cmd::LoadNotes { ticket, .. } => Some((Asked::Notes, *ticket)),
            Cmd::HashFiles { ticket, .. } => Some((Asked::Marks, *ticket)),
            Cmd::OpenDocument { .. }
            | Cmd::ListFolders { .. }
            | Cmd::LookAtDisk(_)
            | Cmd::HashNote { .. }
            | Cmd::WorktreeDiff { .. } => None,
        }
    }
}

/// The requests of the library that a newer one makes old (TICKET-6, TICKET-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// The documents of a load.
    Notes,
    /// The marks of the tree.
    Marks,
    /// The other version that a held key shows.
    Peek,
}

/// What the runtime tells the library: the answers of its commands and the label of the sync of
/// the notes (COMP-6).
#[derive(Clone, Debug)]
pub enum News {
    /// The documents of load `ticket`, the newest first; `gone`: the files from outside the notes
    /// folder that are there no more; `busy`: the reads that a second zendo held.
    Loaded {
        ticket: Ticket,
        notes: Vec<Note>,
        gone: Vec<PathBuf>,
        busy: Vec<PathBuf>,
    },
    /// The load of the documents failed: the notes folder cannot be read (FAIL-1).
    LoadFailed { ticket: Ticket, error: String },
    /// The hash of a text of the library (BUDGET-1).
    Hashed { body: Shared, hash: String },
    /// The answer of the open `ticket` of `path`: the note of its file, when the open read it, and
    /// the blocks of its body; no blocks: it could not be read (DOC-9). `refused`: why a file that
    /// is there could not be read, without its name (S71-21, S71-28).
    Opened {
        ticket: u64,
        path: PathBuf,
        read: Option<Box<Note>>,
        kept: Option<Box<markdown::Kept>>,
        refused: Option<String>,
    },
    /// The answer of the open `ticket` of `path`, a file longer than `budget`: it opens from the
    /// windows of a large document, on a screen of the `height` lines that the open asked with
    /// (DOC-27).
    LargeOpened {
        ticket: u64,
        path: PathBuf,
        budget: u64,
        height: usize,
    },
    /// The folders in a folder of the repository.
    Folders { parent: String, names: Vec<PathBuf> },
    /// What a look at the disk found.
    Seen(Box<Seen>),
    /// The files whose text differs from the last visit that counted, for the ask `ticket`.
    Marked {
        ticket: Ticket,
        marks: BTreeSet<PathBuf>,
    },
    /// What the sync of the notes repository wants the user to know now; none: nothing.
    Sync(Option<String>),
    /// The changes of a worktree, for its recap.
    WorktreeDiff {
        wt: PathBuf,
        diff: String,
        name: String,
        base: Option<String>,
    },
}

impl News {
    /// The blocks of the body of an open, with its path, for the editor (DOC-9); none for another
    /// news, or once taken.
    pub fn take_blocks(&mut self) -> Option<(PathBuf, Box<markdown::Kept>)> {
        match self {
            News::Opened { path, kept, .. } => kept.take().map(|kept| (path.clone(), kept)),
            _ => None,
        }
    }
}
