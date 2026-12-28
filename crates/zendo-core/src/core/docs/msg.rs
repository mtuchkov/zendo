//! The messages of the docs group: what goes to its children, and the news of the runtime.
use super::PlainMsg;
use crate::core::docs::storage::{self, logs};
use crate::core::docs::{editing, navigation};
use crate::core::shared::field_msg::{FieldAt, FieldMsg};
use crate::core::shared::file_op::Follow;
use crate::core::shared::{backup_io, base_git, editor_io, find_io, large_read, library_io};
use crate::core::shared::{link_io, tabs_io, tree_io, work_io, writes_io};
use crate::text::shared as text_shared;
use std::path::PathBuf;

/// A message of the docs group: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    /// A message of the navigation group: the library of documents, the file tree, the find
    /// panel, the base window and the search of a link.
    Navigation(navigation::Msg),
    /// A message of the editing group: the editor with its read view, the tabs, the large
    /// documents and the work (ACTIVE-2, TABS-3, A6b draft, WORK-1).
    Editing(editing::Msg),
    /// A message of the storage group: the writes, the undo history, the backups (WRITE-13,
    /// UNDO-4, WRITE-23).
    Storage(storage::Msg),
    Logs(logs::Msg),
    /// The disk refused a move during a quit, with these words: the words after the exit name it
    /// (FAIL-6, B4B-90).
    MoveRefused(String),
    /// The terminal got (`true`) or lost the focus: back in the terminal, write mode looks at its
    /// file at once (UNDO-15).
    Focused(bool),
    /// What the runtime tells the group, which the root gives on (COMP-6).
    News(News),
    /// The tree asked for the move of `old` to `target` with `asked`, else its answer came
    /// (B4B-221, B4B-222).
    TreeMove {
        old: PathBuf,
        target: PathBuf,
        asked: bool,
    },
    /// A key or a paste in the one-line field `at` (TEXT-1, TEXT-3).
    Field {
        at: FieldAt,
        msg: FieldMsg,
    },
    /// Write `body` to the document `path`: the library has the text at once, and the
    /// write holds what the file had before (WRITE-13); `new` for the first save of a new note.
    Write {
        path: PathBuf,
        body: text_shared::Shared,
        new: bool,
    },
    /// `say` (say it here): the group takes the place of the mark from the read cursor or the
    /// editor in front, with `shown` and `lines`, the key of the rows of read mode and the source
    /// lines that the screen shows; it tells what starts (NOTE-25, seam 1).
    Say {
        shown: Option<u64>,
        lines: Vec<String>,
    },
    /// The user quits, after the save of write mode: the texts whose write failed go once more,
    /// and a text of zendo in no file keeps zendo open once (WRITE-7, S76-12, S74-20).
    Quit,
    /// The agent reviews the document `path`, `rel` in the repository: the review starts with the
    /// text of the model; with the text gone, it does not start (WORK-13, seam 3).
    Review {
        path: PathBuf,
        rel: String,
    },
    /// `tree.undo` in the workspace `ws`: the library asks about the newest action of its undo
    /// list, which the history of the documents keeps (FILES-135, FILES-136).
    TreeUndo {
        ws: usize,
    },
    /// The document `rel` is on disk, saved in the workspace `ws`: the history of the editor goes
    /// to the store (UNDO-4).
    KeepLog {
        rel: String,
        ws: usize,
    },
    /// The model takes the file `old` as `new` now: the library and the visit follow it, and the
    /// editors that hold it and its writes that wait as `follow` says (FILES-13, NOTE-35).
    Moved {
        old: PathBuf,
        new: PathBuf,
        follow: Follow,
    },
    /// An act that the root asks, which the group decides with its own facts (ADR 0048, rule 2).
    Wish(super::Wish),
}

/// What the runtime tells the docs group: the root gives it on in `Msg::News` (COMP-6).
#[derive(Debug)]
pub enum News {
    /// What the runtime tells the editor: the room for the text of the next save, the answer of a
    /// source of annotations (BUDGET-1, DOC-24).
    Editor(editor_io::News),
    /// The answer of a scan, a read or a save of a large document (A6b draft).
    Large(large_read::News),
    /// What the runtime tells the backups: what it found at a file and its backup, or did with
    /// them, and the answer of the light model about the lost changes (WRITE-23, WRITE-20).
    Conflicts(backup_io::News),
    /// What the runtime tells the tabs (TABS-21, TABS-22).
    Tabs(tabs_io::News),
    /// What the runtime tells the writes: a write ended or failed, the requests of a path ended,
    /// or the file changed outside, which merges into the text that waits (WRITE-12, S76-21).
    Writes(writes_io::News),
    /// What the runtime tells the work: a diff of the delta pane, the text of its changes, or the
    /// text of its base (WORK-8, WORK-14).
    Work(work_io::News),
    /// What the runtime tells the find panel: the answers of its worker, the titles of files, the
    /// file of its preview (FIND-36).
    Find(find_io::News),
    /// What the runtime tells the file tree: the answer of a scan, `project-structure.toml`
    /// (ADR 0009).
    Tree(tree_io::News),
    /// What the runtime tells the library: the documents of a load, the answer of an open, what a
    /// look found, the hashes and the marks, the folders of a question, the changes of a worktree,
    /// the label of the sync (ADR 0008).
    Library(library_io::News),
    /// The one news that is a request of a test, not a fact of the runtime: a step of a test with
    /// no key, which the test driver sends as a key sends it (decision D3 of #188). It carries the
    /// message of one child, narrowed to the requests that a test sends (`PlainMsg`), in plain
    /// data, as the root `Msg` is `Send`; the group takes it as that message, and the children
    /// pass its requests up.
    Plain(Box<PlainMsg>),
    /// What git told the base window (FILES-91 to FILES-95).
    Base(base_git::Answer),
    /// An answer to the search of a link: what the link at a cursor opens (LINK-3, TICKET-1), and
    /// whether the program of the system took a web address (LINK-4, LINK-12). The root gives it
    /// with the place of the user (`Msg::news_here`).
    Link(link_io::News),
}
