//! What the library tells its parent (COMP-3, ADR 0008): the library changes its own fields; an
//! out-message is for what it cannot reach, and its commands go up as `Out::Do`.
use super::msg::{Asked, Cmd};
use crate::core::shared;
use crate::core::shared::{FileOp, FileRequest, Place, Refusal, Ticket};
use crate::text::field::Typed;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// An out-message of the library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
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
    /// Do the request of the runtime for a file.
    Request(FileRequest),
    /// The open `ticket` of `path` starts, with the text that the library has (DOC-9): the parent
    /// gives it the wrap and the part of the screen of the read view (`Msg::Ask`).
    Open {
        ticket: u64,
        path: PathBuf,
        text: Option<String>,
    },
    /// The answer of the open of now came: its document shows; `write`: write mode starts on it
    /// (DOC-9, FILES-19).
    Shown { write: bool },
    /// The document `path` that shows is there and could not be read, for the reason `why`,
    /// without its name: it is no new note (FAIL-6, S71-21).
    Unreadable { path: PathBuf, why: String },
    /// The document `path` that shows is longer than `budget`: it shows from the windows of a
    /// large document, on a screen of `height` lines (DOC-27).
    Large {
        path: PathBuf,
        budget: u64,
        height: usize,
    },
    /// Another note shows: a step through the notes moved.
    Stepped,
    /// The open document shows again at its top: its open asked for nothing (DOC-9).
    Again,
    /// Write mode starts now on the document that shows: no document opens (FILES-19).
    WriteNow,
    /// The document that shows could not be read, for the reason `0`: write mode does not start
    /// on it (S71-21, FAIL-5).
    Unwritable(String),
    /// A new folder: the tree shows it.
    MadeFolder(PathBuf),
    /// Ask the runtime for an operation on a file; its answer comes as a message.
    File(FileOp),
    /// The file `old` of the document that write mode holds is `target` now, by a rename from
    /// outside zendo: the open document followed it, and the editors and the writes follow it
    /// too. It is no move of zendo: the tree, the threads and the histories keep it as a delete
    /// and a new file (TOOLS-16, FILES-87).
    MovedOutside { old: PathBuf, target: PathBuf },
    /// The move of `old` to `target` that the model asked for is done: the editors and the writes
    /// that wait follow the file now, and the runtime can forget the old name (S76-26).
    Followed { old: PathBuf, target: PathBuf },
    /// The runtime did not do the operation.
    Refused { op: FileOp, refusal: Refusal },
    /// The documents of the newest load came: the editors and the place of the open document
    /// follow them.
    Loaded,
    /// The look watches paths that it did not know.
    Watched,
    /// The backups of a look that the library took: the parent gives them to the question of the
    /// backups (WRITE-23, TICKET-1). An older look gives none.
    Backups(BTreeMap<PathBuf, shared::disk::Stamp>),
    /// What a look changed.
    Seen(shared::Changed),
    /// The paths whose branch the library neither knows nor waits for: no look told it, and no
    /// earlier `Msg::Branches` asked about it.
    Unknown(Vec<PathBuf>),
    /// Read the other version `other` of the open document from `source`, under `ticket`: the
    /// root asks the runtime (FILES-45, FILES-48).
    Peek {
        other: shared::Other,
        ticket: Ticket,
        source: shared::disk::Source,
    },
    /// The hold of the key of another version ended: the version of the session shows again
    /// (FILES-45, FILES-46).
    PeekEnded,
    /// Put the reader at this place of the open document.
    Place(Place),
    /// Ask the runtime for the documents of load `ticket`: the notes of `dir` and the files
    /// `extra` (TICKET-1). The docs group gives it on as a command, with the files of the writes
    /// that failed. The load that it replaces, `replaces`, is cancelled (TICKET-6).
    Load {
        ticket: Ticket,
        replaces: Option<Ticket>,
        dir: PathBuf,
        extra: Vec<PathBuf>,
    },
    /// The request `ticket` of `asked` is old: its task is cancelled (TICKET-6, TICKET-7).
    Cancel(Asked, Ticket),
    /// A command of the library, which the runtime does (COMP-6).
    Do(Cmd),
    /// The changes of the worktree `wt` against the merge base with `base` came, for its recap
    /// (FILES-29, FILES-93).
    WorktreeDiff {
        wt: PathBuf,
        diff: String,
        name: String,
        base: Option<String>,
    },
    /// What a key or a paste did in the field of the question about a file (TEXT-1).
    Typed(Typed),
}

impl Out {
    pub(in crate::core) fn flash(text: impl Into<String>) -> Option<Out> {
        Some(Out::Flash(text.into()))
    }
}
