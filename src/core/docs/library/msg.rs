//! The messages of the library of documents (ADR 0008): the actions on files that the tree and the
//! questions about a file ask for, the open of a document, the looks at the disk; the commands that
//! the runtime does for it, and its news, the answers of the runtime (COMP-6).
use crate::core::shared::disk::{Look, Seen, StructureNow};
use crate::core::shared::note::Note;
use crate::core::shared::{FileOp, FileRequest, Other, Place, Refusal, Ticket, Visible, Wrap};
use crate::keys::QuestionAct;
use crate::text::markdown;
use crate::text::shared::Shared;
use ratatui::crossterm::event::KeyEvent;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// A message of the library.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A news of the runtime (COMP-6); `waiting`: the paths whose write waits, which a load leaves
    /// out of its documents with the reads that a second zendo held; `held`: the document of the
    /// note pane that write mode holds (TOOLS-16).
    News {
        news: News,
        waiting: Vec<PathBuf>,
        held: Option<PathBuf>,
    },
    /// A new file or folder from the tree (FILES-17); `works`: a worktree view shows, and the agent
    /// of its worktree answers now, so a popup asks first (FILES-37); `at`: the folder of the
    /// selection of the tree, where a new file or folder starts.
    NewFile {
        folder: bool,
        works: bool,
        at: String,
    },
    /// `d`, `r` or `m` (`what`) on the file `rel` of the tree, from its root (FILES-37); `works`
    /// and `at` as in `NewFile`.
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
    /// The tree moved `old` to `new`, both from the root of the repository: the paths of the open
    /// question follow (B4B-281).
    PromptMoved {
        old: PathBuf,
        new: PathBuf,
    },
    /// The folder of the typed path of the open question, when its folders are not known and not
    /// asked for: it counts as asked, and the runtime lists it.
    WantFolders,
    /// `project-structure.toml` as the runtime read it.
    Structure(Box<StructureNow>),
    /// The answer of the look with the number of the next look makes the screen follow the active
    /// agent session.
    FollowAtLook,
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
    /// The file operation `op`, as the tree asks for it after its question: a step of a unit test
    /// of the runtime with no question (decision D3 of #188).
    #[cfg(test)]
    File(FileOp),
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
    /// The key of the other version `other` of the open document came, held in read mode; `doc`: a
    /// document of the repository is open, so the runtime can read that version (FILES-45).
    PeekHold {
        other: Other,
        doc: bool,
    },
    /// The text of the other version `other` of the document `doc`, from the root of the repository,
    /// came for `ticket`; none: there is none. It counts while the key of `other` is held
    /// (FILES-45, FILES-48).
    PeekRead {
        ticket: Ticket,
        other: Other,
        doc: Option<String>,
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
    /// The open of `path` shows the part `visible` of the screen: the place of the open came after
    /// its command (DOC-9).
    pub fn see_from(&mut self, opening: &Path, now: Visible) {
        if let Cmd::OpenDocument { path, visible, .. } = self
            && path == opening
        {
            *visible = now;
        }
    }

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
