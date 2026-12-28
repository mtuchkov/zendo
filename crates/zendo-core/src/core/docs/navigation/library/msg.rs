//! The messages of the library of documents (ADR 0008): the actions on files that the tree and the
//! questions about a file ask for, the open of a document, the looks at the disk; the commands that
//! the runtime does for it, and its news, the answers of the runtime (COMP-6).
use crate::core::shared::disk::{Look, Seen, StructureNow};
use crate::core::shared::note::Note;
use crate::core::shared::{
    FileId, FileOp, FileRequest, FolderCount, Keep, Other, Place, Refusal, Ticket, TreeEntry, Undo,
    UndoFact, Visible, Wrap,
};
use crate::keys::KeyEvent;
use crate::keys::QuestionAct;
use crate::text::shared::Shared;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub use crate::core::shared::library_io::{Asked, Cmd, Left, News};

/// A message of the library.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A news of the runtime (COMP-6); `held`: the document of the note pane that write mode
    /// holds (TOOLS-16).
    News {
        news: News,
        held: Option<PathBuf>,
    },
    /// The paths whose write waits changed to these, as the storage group tells them: a load
    /// leaves them out of its documents with the reads that a second zendo held (WRITE-13).
    WritesWait(Vec<PathBuf>),
    /// A new file or folder from the tree (FILES-17); `works`: a worktree view shows, and the agent
    /// of its worktree answers now, so a popup asks first (FILES-37); `at`: the folder of the
    /// selection of the tree, where a new file or folder starts.
    NewFile {
        folder: bool,
        works: bool,
        at: String,
    },
    /// `d`, `r` or `m` (`what`) on the file `rel` of the tree, or `D` on its folder `rel`
    /// (FILES-126), from its root (FILES-37); `works` and `at` as in `NewFile`.
    FileAct {
        rel: Option<PathBuf>,
        what: char,
        works: bool,
        at: String,
    },
    /// The answer of the popup: `y` goes on, any other key drops the action; `at` as in `Tree`.
    Confirm {
        yes: bool,
        at: String,
    },
    /// A key while a question about a file is open, with its action of `[question]`, in the
    /// repository `root`.
    Prompt {
        key: KeyEvent,
        act: Option<QuestionAct>,
        root: PathBuf,
    },
    /// A key, with its action of `[textbox]` or none for typing, or a paste, in the name or the
    /// folder of the question about a file (TEXT-1, TEXT-3).
    FieldKey {
        act: Option<&'static str>,
        key: KeyEvent,
    },
    FieldPaste(String),
    /// The operation of the last question waits for the move of this path: the question opens
    /// again with its text, and its line says why (B4B-245, B4B-261).
    AskAgain(PathBuf),
    /// The delete of this folder went to the runtime: until its answer, write mode does not start
    /// on a file in it (FILES-129).
    Deleting(PathBuf),
    /// The tree moved `old` to `new`, both from the root of the repository: the paths of the open
    /// question follow (B4B-281), and a question of the delete of a moved folder counts it again.
    PromptMoved {
        old: PathBuf,
        new: PathBuf,
    },
    /// Another overlay took a key while the question was open: the second question of the delete
    /// of a folder waits again (FILES-133).
    Covered,
    /// The folder of the typed path of the open question, when its folders are not known and not
    /// asked for: it counts as asked, and the runtime lists it.
    WantFolders,
    /// `project-structure.toml` as the runtime read it.
    Structure(Box<StructureNow>),
    /// The answer of the look with the number of the next look makes the screen follow the active
    /// agent session.
    FollowAtLook,
    /// The tree takes the notes of the notes folder: the library tells them when they or the day
    /// changed since it told them last (FILES-58, FILES-69).
    GiveNotes,
    /// The rows of the Notes view are made again, with the date of today (FILES-69).
    NotesView,
    /// The runtime did the file operation `op`, or refused it.
    Done {
        op: FileOp,
        result: Result<Option<String>, Refusal>,
    },
    /// Read the documents again.
    Reload,
    /// Read the documents again after the load that waits, or now when none waits: a look that
    /// saw a change asks no second load in the ordered lane (S75-1).
    ReloadSoon,
    /// The look at the disk `look`, which goes with the notes folder, the open document and the
    /// number of the next look; the paths that the screen names, to watch.
    Look(Box<Look>),
    Watch(Vec<PathBuf>),
    /// What a look found, for the active agent session that the root told last (`Session`).
    Seen(Box<Seen>),
    /// The active agent session is `n` now: a look follows its checkout (FILES-38, FILES-42).
    Session(usize),
    /// The paths whose branch the screen names: those whose branch the library neither knows nor
    /// waits for count as asked.
    Branches(Vec<PathBuf>),
    /// The model has the text `body` of `path` since the time of the update, before the disk has
    /// it.
    HasText {
        path: PathBuf,
        body: Shared,
    },
    /// Ask the runtime for the hashes of the texts that wait for one (BUDGET-1); the runtime made
    /// the hash `hash` of the text `body`.
    AskHashes,
    Hashed {
        body: Shared,
        hash: String,
    },
    /// The documents of load `ticket` came, and the paths that are gone; `waiting`: the documents
    /// that keep the text of the model, whose writes wait (the docs group gives them) or whose
    /// read was busy; `busy`: the reads that a second zendo held, which a look reads again when
    /// its write ends (S71-27, S73-6); `held`: the document of the note pane that write mode
    /// holds, which stays open while its file is gone and follows a rename (TOOLS-16).
    Loaded {
        ticket: Ticket,
        notes: Vec<Note>,
        gone: Vec<PathBuf>,
        waiting: Vec<PathBuf>,
        busy: Vec<PathBuf>,
        held: Option<PathBuf>,
    },
    /// The load of the documents failed, with the reason.
    LoadFailed {
        ticket: Ticket,
        error: String,
    },
    /// The day of the update is today (FILES-69).
    Today,
    /// The document `path` is on disk with `body` since the time of the update.
    Saved {
        path: PathBuf,
        body: Shared,
    },
    /// The file `old` is `new` now.
    Moved {
        old: PathBuf,
        new: PathBuf,
    },
    /// The note `d` places after the open one shows, within the notes.
    StepNote(isize),
    /// The file `path` opens, from the time of the update (DOC-13).
    Open {
        path: PathBuf,
    },
    /// A request of the runtime for a file: the parent does it. A step of a test with no key
    /// (decision D3 of #188).
    Request(FileRequest),
    /// Write mode starts on the document that opens, when it shows, or now when none opens
    /// (FILES-19); the user chose the document that shows: the open that waits is dropped (DOC-12).
    WriteWhenOpen,
    DropOpen,
    /// Write mode starts on the document that shows: the library tells when its file could not be
    /// read, so that it is no new note (S71-21, FAIL-5).
    MayWrite,
    /// The open `ticket` of `path` with the text that the library has asks for `wrap`, with the
    /// part of the screen `visible` (DOC-9); the read view has the wrap `wrap` at the time of the
    /// update (DOC-14).
    Ask {
        ticket: u64,
        path: PathBuf,
        text: Option<String>,
        wrap: Wrap,
        visible: Visible,
    },
    WrapOpen {
        wrap: Wrap,
    },
    /// The answer of the open `ticket` of `path`, with the note of its file when the open read it,
    /// and how the runtime read it (DOC-9).
    Opened {
        ticket: u64,
        path: PathBuf,
        read: Option<Box<Note>>,
        answer: Answer,
    },
    /// The document `path` that opened could not be read, for the reason `why` (S71-21).
    Refused {
        path: PathBuf,
        why: String,
    },
    /// The reader goes to `place` when the text of the open document comes; take the place, which
    /// waits while a document opens (DOC-12).
    WhenOpen(Place),
    TakePlace,
    /// The user moves the view of the document that shows, or edits it: the place of an open of
    /// that document goes, and the place of an open of another document stays (A6W-140).
    ByHand,
    /// The document `path` stays as it is: it went to spec (SPEC-7).
    KeepAsIs(PathBuf),
    /// The label of the sync of the notes repository.
    Sync(Option<String>),
    /// Ask for the files of `known` (path from `root`, hash of the text) that changed, for the
    /// marks of the tree.
    Mark {
        root: PathBuf,
        known: Vec<(String, String)>,
    },
    /// The files that changed, for the marks of the tree: the answer of the ask `ticket`.
    Marked {
        ticket: Ticket,
        marks: BTreeSet<PathBuf>,
    },
    /// The folders under `parent`, for a question about a file.
    Folders {
        parent: String,
        names: Vec<PathBuf>,
    },
    /// What the folder `path` holds, for the question of its delete (FILES-127), and whether the
    /// trash keeps it (FILES-139), as the count `ticket` found it (TICKET-1).
    FolderCounted {
        ticket: u64,
        path: PathBuf,
        count: Result<FolderCount, String>,
        keep: Keep,
    },
    /// Whether the trash keeps `path`, for the question of its delete (FILES-139).
    KeepChecked {
        path: PathBuf,
        keep: Keep,
    },
    /// `tree.undo`, with the newest action of the undo list of the active workspace, which the
    /// docs group reads from the history of the documents (FILES-135, FILES-136).
    Undo {
        newest: Option<TreeEntry>,
    },
    /// What the runtime found on the disk for the undo of the action `entry` (FILES-138).
    UndoChecked {
        entry: TreeEntry,
        fact: UndoFact,
    },
    /// The identity of the item of the action `undo` of the workspace `ws` came (FILES-138).
    Identified {
        undo: Undo,
        id: Option<FileId>,
        ws: usize,
    },
    /// zendo starts: the runtime cleans the trash (FILES-144).
    CleanTrash,
    /// zendo starts: the runtime looks for the folders of deletes that did not finish (FILES-151).
    FindLeft,
    /// What the runtime found of them, or did with one (FILES-151).
    Left(Left),
    /// The trash was cleaned, or why not (FILES-144).
    TrashCleaned(Result<Vec<PathBuf>, String>),
    /// The worktree `wt` of the worktree view, with its base and the name of the base: the runtime
    /// reads its changes for the recap at most every `RECAP_EVERY` (FILES-29).
    Recap {
        wt: PathBuf,
        base: Option<String>,
        name: String,
    },
    /// The recap of the worktree is made again at the next check: its base changed (FILES-100).
    RecapAgain,
    /// The changes of the worktree `wt` against the merge base with `base` came (FILES-93).
    WorktreeDiff {
        wt: PathBuf,
        diff: String,
        name: String,
        base: Option<String>,
    },
    /// The key of the other version `other` of the open document came, held in read mode: while a
    /// document of the repository is open, the library asks the runtime for that version
    /// (FILES-45, FILES-48).
    PeekHold {
        other: Other,
    },
    /// The text of the other version `other` of the open document came for `ticket`; none: there
    /// is none. It counts while the key of `other` is held (FILES-45, FILES-48).
    PeekRead {
        ticket: Ticket,
        other: Other,
        text: Option<String>,
    },
    /// A key event while a key may be held: its release (`up`), or a key that is no key of another
    /// version (`held` false), ends the hold (FILES-45).
    PeekKey {
        up: bool,
        held: bool,
    },
    /// The time goes on: the held key is up when no auto-repeat of it came for a while (FILES-46).
    PeekTick,
}

/// How the runtime read a document that opened (DOC-9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It read the file, or the text of the library, or there is no file.
    Read,
    /// The file is there and could not be read, for this reason, without its name (S71-21).
    Refused(String),
    /// The file is longer than `budget`: it opens from the windows of a large document, on a
    /// screen of `height` lines (DOC-27).
    Large { budget: u64, height: usize },
}
