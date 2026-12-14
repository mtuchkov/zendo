//! What a sub-state asks the app to do in the other sub-states (ADR 0008). A sub-state changes its
//! own fields directly; an effect is only for what it cannot reach.
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Show a message in the status bar.
    Flash(String),
    /// A file is gone: the thread and the session of its key go with it.
    Deleted(String),
    /// A file has a new path: its thread, its session and its place in the recent files follow.
    /// `done` is the word for the message: "renamed" or "moved".
    Moved {
        old: PathBuf,
        target: PathBuf,
        done: &'static str,
    },
    /// A new file: it opens to write.
    MadeFile(PathBuf),
    /// Ask for the open of `path` with the ticket `ticket`, and the text that the library has
    /// (DOC-9).
    Open {
        ticket: u64,
        path: PathBuf,
        text: Option<String>,
    },
    /// The answer of the open of now came: its document shows; `write`: write mode starts on it
    /// (DOC-9, FILES-19).
    Shown { write: bool },
    /// Another note shows: a step through the notes moved.
    Stepped,
    /// zendo looks now whether the recap of the worktree is out of date (FILES-29).
    RecapDue,
    /// A new folder: the tree shows it.
    MadeFolder(PathBuf),
    /// Ask the runtime for an operation on a file; its answer comes as a message.
    Do(super::FileOp),
    /// The move of `old` to `target` that the model asked for is done: the editors and the writes
    /// that wait follow the file now, and the runtime can forget the old name (S76-26).
    Followed { old: PathBuf, target: PathBuf },
    /// The runtime did not do the operation.
    Refused {
        op: super::FileOp,
        refusal: super::Refusal,
    },
    /// The documents of the newest load came: the editors and the place of the open document
    /// follow them.
    Loaded,
    /// The number of the next look at the disk.
    Look(u64),
    /// The look watches paths that it did not know.
    Watched,
    /// What a look changed.
    Seen(super::files_state::disk::Changed),
    /// The folders of `parent` are not known: ask the runtime for them.
    WantFolders(String),
    /// The paths whose branch no look has told yet.
    Unknown(Vec<PathBuf>),
    /// The read of the other version of the open document has this ticket.
    Peek(super::Ticket),
    /// Put the reader at this place of the open document.
    Place(super::Place),
    /// Ask the runtime for the documents of load `ticket`: the notes of `dir` and the files
    /// `extra` (TICKET-1). The docs group passes it on as a command.
    /// The load that it replaces, `replaces`, is cancelled (TICKET-6).
    Load {
        ticket: super::Ticket,
        replaces: Option<super::Ticket>,
        dir: PathBuf,
        extra: Vec<PathBuf>,
    },
    /// The request `ticket` of the field `task` is old: its task is cancelled (TICKET-6,
    /// TICKET-7). The docs group passes it on as a command.
    Cancel(super::Task, super::Ticket),
    /// Ask the runtime which files of `known` changed, for the marks of the tree (TICKET-4).
    Hash {
        ticket: super::Ticket,
        root: PathBuf,
        known: Vec<(String, String)>,
    },
    /// Ask the runtime for the hashes of these texts of the library (BUDGET-1). The docs group
    /// passes it on as a command.
    HashNotes(Vec<crate::text::shared::Shared>),
}

impl Effect {
    pub(crate) fn flash(text: impl Into<String>) -> Option<Effect> {
        Some(Effect::Flash(text.into()))
    }
}
