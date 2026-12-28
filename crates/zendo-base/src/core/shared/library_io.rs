//! The plain data of the commands of the library of documents, of the news that the runtime
//! answers (ADR 0008, COMP-6): a load of the documents, an open, the folders of a question, a look
//! at the disk, the hashes of files and of a note, the changes of a worktree; and of what the
//! library tells, which the docs group gives on to the root (COMP-3). The runtime does the work;
//! the library decides. No model lives here.
use crate::core::shared::disk::{Look, Seen, Source, Stamp};
use crate::core::shared::note::Note;
use crate::core::shared::{
    Changed, FileId, FileOp, FileRequest, FolderCount, Keep, Other, Place, Refusal, Ticket,
    TreeChange, TreeEntry, Undo, UndoFact, Visible, Wrap,
};
use crate::text::field::Typed;
use crate::text::markdown;
use crate::text::shared::Shared;
use chrono::NaiveDate;
use std::collections::BTreeMap;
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
    /// Count what the folder `path` of the repository `root` holds, for the question of its delete
    /// (FILES-127); the answer names `ticket` (TICKET-1). `text`: the view of the tree shows the
    /// text files of every kind, else only markdown files; the others count as not shown.
    CountFolder {
        ticket: u64,
        root: PathBuf,
        path: PathBuf,
        text: bool,
    },
    /// Whether the trash of the repository `root` can keep the file or the folder `path`, for the
    /// question of its delete (FILES-139).
    CheckKeep { root: PathBuf, path: PathBuf },
    /// Remove the oldest items of the trash `trash` until it holds at most `trash::TOTAL`
    /// (FILES-144).
    CleanTrash { trash: PathBuf },
    /// Look in the folders `roots` for the folders of deletes that did not finish (FILES-151).
    FindLeft { roots: Vec<PathBuf> },
    /// Move the folder `aside` of a delete that did not finish back to `path`, while no file or
    /// folder has that name (FILES-151).
    PutBackLeft { aside: PathBuf, path: PathBuf },
    /// The identity of the item of the action `undo` after it, for the undo list of the workspace
    /// `ws`, where the user asked for the action (FILES-136, FILES-138).
    Identify { undo: Undo, ws: usize },
    /// Whether the disk still fits the action `entry`, before its undo (FILES-138).
    CheckUndo { entry: TreeEntry },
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
    /// The ticket of a request that a cancel names: of a load of the documents, and of an ask of
    /// the marks of the tree (TICKET-6).
    pub fn ticket(&self) -> Option<(Asked, Ticket)> {
        match self {
            Cmd::LoadNotes { ticket, .. } => Some((Asked::Notes, *ticket)),
            Cmd::HashFiles { ticket, .. } => Some((Asked::Marks, *ticket)),
            Cmd::OpenDocument { .. }
            | Cmd::ListFolders { .. }
            | Cmd::CountFolder { .. }
            | Cmd::CheckKeep { .. }
            | Cmd::CleanTrash { .. }
            | Cmd::FindLeft { .. }
            | Cmd::PutBackLeft { .. }
            | Cmd::Identify { .. }
            | Cmd::CheckUndo { .. }
            | Cmd::LookAtDisk(_)
            | Cmd::HashNote { .. }
            | Cmd::WorktreeDiff { .. } => None,
        }
    }
}

/// A folder of a delete that did not finish, as the runtime found it (FILES-151): `aside`, its
/// hidden name `.<name>.zendo-delete-<pid>-<n>` beside `path`, its own name; `running`: a zendo
/// of the number `<pid>` runs, or a process of another user, so that the delete may still run;
/// `free`: no file or folder has the name `path`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftDelete {
    pub aside: PathBuf,
    pub path: PathBuf,
    pub running: bool,
    pub free: bool,
}

/// What the runtime tells of the folders of deletes that did not finish (FILES-151): the ones
/// that it found, and the move of one back to its name, or why it did not go back. `Ok(false)`:
/// the folder was gone, as another zendo moved it back or someone removed it, and nothing moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Left {
    Found(Vec<LeftDelete>),
    Back {
        aside: PathBuf,
        path: PathBuf,
        result: Result<bool, String>,
    },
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
    /// What the folder `path` holds, or why it could not be read (FILES-127), for the count
    /// `ticket`.
    FolderCounted {
        ticket: u64,
        path: PathBuf,
        count: Result<FolderCount, String>,
        keep: Keep,
    },
    /// Whether the trash can keep `path` (FILES-139).
    KeepChecked { path: PathBuf, keep: Keep },
    /// The trash was cleaned, with the folders that it dropped; or why not (FILES-144).
    TrashCleaned(Result<Vec<PathBuf>, String>),
    /// The folders of deletes that did not finish (FILES-151).
    Left(Left),
    /// The identity of the item of the action `undo` of the workspace `ws`; none when it cannot be
    /// read.
    Identified {
        undo: Undo,
        id: Option<FileId>,
        ws: usize,
    },
    /// What the disk holds for the undo of the action `entry` (FILES-138).
    UndoChecked { entry: TreeEntry, fact: UndoFact },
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
    /// An undo put `path` back from the trash: the tree and the lists show it again (FILES-135).
    Restored(PathBuf),
    /// A change of the undo list of the file tree, which the history of the documents keeps
    /// (FILES-136).
    Tree(TreeChange),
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
    Backups(BTreeMap<PathBuf, Stamp>),
    /// What a look changed.
    Seen(Changed),
    /// The paths whose branch the library neither knows nor waits for: no look told it, and no
    /// earlier `Msg::Branches` asked about it.
    Unknown(Vec<PathBuf>),
    /// Read the other version `other` of the open document from `source`, under `ticket`: the
    /// root asks the runtime (FILES-45, FILES-48).
    Peek {
        other: Other,
        ticket: Ticket,
        source: Source,
    },
    /// The hold of the key of another version ended: the version of the session shows again
    /// (FILES-45, FILES-46).
    PeekEnded,
    /// Put the reader at this place of the open document.
    Place(Place),
    /// Ask the runtime for the documents of load `ticket`: the notes of `dir` and the files
    /// `extra` (TICKET-1), with the open note when the notes have it (A6W-91). The docs group
    /// gives it on as a command, with the files of the writes that failed. The load that it
    /// replaces, `replaces`, is cancelled (TICKET-6).
    Load {
        ticket: Ticket,
        replaces: Option<Ticket>,
        dir: PathBuf,
        extra: Vec<PathBuf>,
        open: Option<PathBuf>,
    },
    /// The newest load read or found busy the files `there`, and names the files `gone` as gone:
    /// the storage group marks the files of its failed writes (S76-17, S76-22, S76-28).
    Saw {
        there: Vec<PathBuf>,
        gone: Vec<PathBuf>,
    },
    /// The load of the documents that waits for its answer changed: a new load, or none after the
    /// answer or the failure of the newest one. The library tells each change first of the outs
    /// of the message that made it; the navigation group gives it first of its own outs, and the
    /// storage group keeps it (WRITE-31, S75-4).
    LoadWaits(Option<Ticket>),
    /// The notes of the notes folder, the newest first, for the Notes view of the tree: the path
    /// of each from the root of the repository, its title and the day of its last change, with
    /// the day of today (FILES-69).
    Notes {
        notes: Vec<(PathBuf, String, NaiveDate)>,
        today: NaiveDate,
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
