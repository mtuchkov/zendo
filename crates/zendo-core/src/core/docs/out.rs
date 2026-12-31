//! What the docs group tells the root, and the outs of its children that become its own.
use super::Cmd;
use crate::core::shared as core_shared;
use crate::core::shared::editor_io::Out as EditorOut;
use crate::core::shared::file_op::FileOp;
use crate::core::shared::find_io::Out as FindOut;
use crate::core::shared::library_io::Out as LibraryOut;
use crate::core::shared::link_ask::NoLink;
use crate::core::shared::lsp::client::Symbol;
use crate::core::shared::own_text::OwnText;
use crate::core::shared::saved_tabs::Visit;
use crate::core::shared::shown::DocsShown;
use crate::core::shared::state::LastDoc;
use crate::core::shared::tree_io::Out as TreeOut;
use crate::core::shared::work_io::{Cmd as WorkCmd, Out as WorkOut};
use crate::core::shared::{AfterWrite, Task};
use crate::text::field::Typed;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// What the docs group tells the root.
#[derive(Debug)]
pub enum Out {
    /// What the library tells: a flash, a file op, a file that went or moved, the open that
    /// shows (COMP-3).
    Library(LibraryOut),
    /// What the editor and its read view tell (COMP-3).
    Editor(EditorOut),
    /// Make the list of the mode of the find panel again.
    FindList,
    /// The screen under the find panel comes back (FIND-12).
    FindBack,
    /// The read of the preview of find with this ticket is old: a newer one replaced it, or the
    /// panel closed (TICKET-6, TICKET-7).
    FindCancel(core_shared::Ticket),
    /// `path` is the most recent file (FIND-4).
    Recent(PathBuf),
    /// Ask the server of `from` for the symbols of the project for `query`, with the dependencies
    /// where `deps`; an empty query asks nothing (NAV-29, NAV-37).
    Symbols {
        query: String,
        deps: bool,
        from: PathBuf,
    },
    /// Ask the agent the question `0` about all notes (FIND-41).
    AskAll(String),
    /// Open the file `path` that find found in the note pane, at the line of its match (FIND-11).
    OpenFound { path: PathBuf, line: Option<usize> },
    /// Open the place of the symbol (NAV-29, NAV-36).
    OpenSymbol(Symbol),
    /// The query line of find took the key: it names what code found and takes no text (NAV-29).
    FindTook,
    /// Code opened the find panel in another agent session than the active one (NAV-7).
    FindLeft,
    /// Open the find panel, as `alt-/` opens it (FIND-1).
    FindShow,
    /// What the file tree tells (COMP-3).
    Tree(TreeOut),
    /// The delta pane is open, or closed.
    DeltaOpen(bool),
    /// A command of the delta: it goes with the commands of the root, in the order of the step.
    DeltaDo(WorkCmd),
    /// The read of the text at the base with this ticket is old: a new one replaced it, or the
    /// pane closed (TICKET-6, TICKET-7).
    DeltaCancel(core_shared::Ticket),
    /// The float took its rect over the note pane: the root fits the pass in front, the float
    /// (FLOAT-8); the sender of `Wish::FloatRect` reads it.
    FloatFits,
    /// The float that opened at `opened` closed, with the file of its note, none before its first
    /// save, and its text (FLOAT-3, FLOAT-19): the sender of `Wish::CloseFloat` reads it.
    FloatClosed {
        opened: chrono::DateTime<chrono::Local>,
        path: Option<PathBuf>,
        text: String,
    },
    /// A visit of `path` that counted as work ended, with its scrolls and clicks and whether it
    /// edited the document (WORK-1, WORK-4).
    VisitEnded {
        path: PathBuf,
        interactions: u32,
        edited: bool,
        /// The text of the document as the group has it now: the file has it, or gets it with a
        /// write that waits; none for a document that is gone, as after a delete.
        text: Option<String>,
    },
    /// The changes of the note against `label` came: the chat asks about them (WORK-8).
    DeltaChanges { label: String, diff: String },
    /// The note has no changes to ask about.
    NoDeltaChanges,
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
    /// The runtime wrote a file: the steps that waited for its writes go on (WRITE-3, UNDO-12).
    WritesGo(Vec<AfterWrite>),
    /// The write of `path` failed with `error`: its text waits for one more try (WRITE-3).
    /// `stopped`: an exit stopped once for this text already, so another one does not (S76-3).
    WriteFailed {
        path: PathBuf,
        error: String,
        stopped: bool,
    },
    /// The runtime gave a new note the file `at` in place of `asked`: the document follows the
    /// file (NOTE-35).
    NotePlaced { asked: PathBuf, at: PathBuf },
    /// The step waits for the writes of its document (UNDO-12).
    WritesWait,
    /// A tab of a session opened, closed or became active (TABS-1, TABS-8, TABS-9).
    TabsChanged,
    /// Back or forward of the history of a session goes to the place `to`, if any, past the
    /// documents of `gone` (HIST-3, HIST-7).
    Went {
        to: Option<Visit>,
        gone: Vec<String>,
    },
    /// The tab that holds the document that opens became active: the note pane goes to its place
    /// (TABS-2, TABS-25).
    TabAt(LastDoc),
    /// The tabs followed a rename, in zendo or of the open document from outside: the saved state
    /// takes their paths (TABS-13, TABS-14, TABS-24).
    TabsRenamed,
    /// The undo history changed: the history file is written again, with this text.
    Logs(OwnText),
    /// What a key did in a field.
    Typed(Typed),
    /// A write of a document that the writes ask for: the root sends it with its own commands, in
    /// their order (WRITE-2, WRITE-13).
    Write(Cmd),
    /// A held write that goes now, after the moves of the same step (B4B-82, B4B-93): the root
    /// sends it to the runtime after its own commands, in the part of the library.
    HeldWrite(Cmd),
    /// A move that waited for the move before it goes (S76-35): the root sends it to the runtime
    /// after its own commands, in the part of the library.
    Move(FileOp),
    /// A move that the core asked for goes to the runtime now, in the order of the commands of the
    /// root, which sends it after the keys of the moved file follow (S76-35).
    MoveNow(FileOp),
    /// Words of the large documents for the status line (COMP-3).
    Flash(String),
    /// The view of a large document went to the line `0` of a place of an open that a later scan
    /// counted: the words that the file has no such line go (A6W-120).
    Reached(usize),
    /// Edits of a large document are in no file, or its save did not write, so zendo may not leave
    /// with them: a quit that waits stays open once (WRITE-7, WRITE-34).
    Stays,
    /// A command of a child, which goes to the runtime after the commands of the root; the root
    /// may send one with its own commands, as `colors::whose_said` sends the question of the tabs
    /// right after the cancel of the old one.
    Do(Cmd),
    /// Cancel the question `task` of the tabs with the ticket `ticket`, which a newer one makes old
    /// (TICKET-6).
    TabsCancel {
        task: Task,
        ticket: core_shared::Ticket,
    },
    /// Cancel the request `ticket` of the library, the task `task`, which a newer one makes old or
    /// the library ended (TICKET-6, TICKET-7): the root wraps it in its own safe command, after its
    /// own commands (COMP-5, ADR 0042).
    Cancel {
        task: Task,
        ticket: core_shared::Ticket,
    },
    /// A command of the backup of `path` failed, and its text in no file kept a quit once: the
    /// words of the quit stay (WRITE-7, S74-26).
    BackupFailed(PathBuf),
    /// "Say it here" starts: the mark, the chip and its question; the root opens the chat, sets
    /// the mark with the key of the thread and gives the chip to the agent (NOTE-25, seam 1).
    Say(Box<super::SayStart>),
    /// The review of the document `rel` starts with its text `text` as the model has it: the
    /// root passes it to the jobs of the agent (WORK-13, seam 3).
    Review { rel: String, text: String },
    /// The field of the base window copies its text (TEXT-4).
    BaseCopy(String),
    /// The field of the base window takes the text of the clipboard, which the runtime reads.
    BasePaste,
    /// A new search of a link replaces the search with this ticket, whose task is cancelled
    /// (TICKET-6).
    LinkCancel(core_shared::Ticket),
    /// A search of a link goes: the link is the latest wish of the user (A5R-11).
    LinkAsked,
    /// The file of a link opens at its line (LINK-2).
    LinkFile(PathBuf, Option<u32>),
    /// No target of the link is there: the key does what it did before (LINK-8).
    NoLink(NoLink),
    /// Write mode has changes and no edit for the pause of the autosave: the root saves the
    /// document of the editor in front, whose last edit was at this time (NOTE-3).
    Autosave(Option<Instant>),
    /// Write mode started on the large document that the note pane shows, or starts once a scan
    /// counted its lines, as for a tab that comes back (DOC-32, TABS-25).
    LargeWrites,
    /// A backup of the file `0` waits for the choice of the version that stays: the delete or the
    /// move of the file waits, and the root says so (WRITE-23, S73-1).
    HeldBack(PathBuf),
    /// Write mode or the float changed: the facts that choose the receiver of a key, a click or a
    /// paste, which the root keeps (D-R1-2).
    Shown(DocsShown),
}

impl Out {
    /// The cancel of the request `ticket` of `part` of the large document `doc`: the root wraps it
    /// in its own safe command, as the task of the command names it (`Cmd::task`, TICKET-7).
    pub(super) fn large_cancel(
        doc: u64,
        part: core_shared::large_doc::Part,
        ticket: core_shared::Ticket,
    ) -> Out {
        Out::Cancel {
            task: Task::Large(doc, part),
            ticket,
        }
    }
}

/// What the editor or its read view tells: a command goes on as a command of the group.
pub(super) fn editor_said(out: EditorOut) -> Out {
    match out {
        EditorOut::Do(ask) => Out::Do(Cmd::Editor(ask)),
        out => Out::Editor(out),
    }
}

/// What the delta and the visit tell, as the outs of the group: a command goes on as a command of
/// the group.
pub(super) fn work_said(out: WorkOut, text_of: impl FnOnce(&Path) -> Option<String>) -> Out {
    match out {
        WorkOut::Open(open) => Out::DeltaOpen(open),
        WorkOut::Do(ask) => Out::DeltaDo(ask),
        WorkOut::Cancel(ticket) => Out::DeltaCancel(ticket),
        WorkOut::Ended {
            path,
            interactions,
            edited,
        } => Out::VisitEnded {
            text: text_of(&path),
            path,
            interactions,
            edited,
        },
        WorkOut::Changes { label, diff } => Out::DeltaChanges { label, diff },
        WorkOut::NoChanges => Out::NoDeltaChanges,
        WorkOut::SyncVisit => Out::SyncVisit,
        WorkOut::DiffWanted { path, key, width } => Out::DiffWanted { path, key, width },
        WorkOut::CountedVisit(counted) => Out::CountedVisit(counted),
    }
}

/// What the find panel tells: a command goes on as a command of the group, and what a key did in
/// its query as the words of a field.
pub(super) fn find_said(out: FindOut) -> Out {
    match out {
        FindOut::Do(ask) => Out::Do(Cmd::Find(ask)),
        FindOut::Typed(typed) => Out::Typed(typed),
        FindOut::List => Out::FindList,
        FindOut::Back => Out::FindBack,
        FindOut::Cancel(ticket) => Out::FindCancel(ticket),
        FindOut::Recent(path) => Out::Recent(path),
        FindOut::Symbols { query, deps, from } => Out::Symbols { query, deps, from },
        FindOut::Ask(question) => Out::AskAll(question),
        FindOut::Open { path, line } => Out::OpenFound { path, line },
        FindOut::OpenSymbol(symbol) => Out::OpenSymbol(symbol),
        FindOut::Took => Out::FindTook,
        FindOut::Left => Out::FindLeft,
        FindOut::Show => Out::FindShow,
    }
}
