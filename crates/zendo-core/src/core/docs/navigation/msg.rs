//! The messages and the out-messages of the navigation group: what goes to its children with the
//! facts of the other groups, and what it tells its parent, the docs group (COMP-3, COMP-5).
use super::plain::Plain;
use super::{base_pick, find, library, link_open, tree};
use crate::core::shared::Ticket;
use crate::core::shared::disk::Stamp;
use crate::core::shared::field_msg::{FieldAt, FieldMsg};
use crate::core::shared::library_io::Asked;
use crate::text::shared::Shared;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A message of the navigation group: the message of one child, or a step of the group (COMP-5).
#[derive(Debug)]
pub enum Msg {
    /// A message of the library of documents.
    Library(library::Msg),
    /// What the runtime tells the library, with what the editors know: the document of the note
    /// pane that write mode holds, which the library keeps open while its file is gone (TOOLS-16).
    LibraryNews {
        news: library::News,
        held: Option<PathBuf>,
    },
    /// The files whose write waits changed to these, as the storage group tells them: the library
    /// keeps them, and a load leaves them out (WRITE-13).
    WritesWait(Vec<PathBuf>),
    /// The library takes `body` as the text of the document `path`, and tells nothing for it
    /// (WRITE-13, S74-3).
    HasText { path: PathBuf, body: Shared },
    /// The library takes the file `old` as `new` now, and tells nothing for it (FILES-13).
    Moved { old: PathBuf, new: PathBuf },
    /// The save of `body` to `path`, `new` for the first save of a new note, takes its base from
    /// the text that the library has under the first of `names` that it knows (WRITE-13, S76-27).
    SaveBase {
        path: PathBuf,
        body: Shared,
        new: bool,
        names: Vec<PathBuf>,
    },
    /// The documents load again; what the library tells goes up as it is, with no move to follow
    /// (WRITE-23).
    LoadAgain,
    /// A message of the file tree.
    Tree(tree::Msg),
    /// A message of the find panel.
    Find(find::Msg),
    /// A message of the base window of the worktree changed view (FILES-91 to FILES-95).
    BasePick(base_pick::Msg),
    /// A message of the search of a link while the user is `here` (LINK-8).
    LinkOpen {
        msg: link_open::Msg,
        here: link_open::Here,
    },
    /// A key or a paste in the one-line field `at` (TEXT-1, TEXT-3).
    Field { at: FieldAt, msg: FieldMsg },
    /// The step of a test with no key, in plain data (decision D3 of #188).
    Plain(Plain),
}

/// A command of a child of the navigation group, which the docs group gives to the runtime.
#[derive(Debug)]
pub enum Cmd {
    Library(library::Cmd),
    Tree(tree::Cmd),
    Base(base_pick::Cmd),
    Link(link_open::Cmd),
}

/// What the navigation group tells the docs group: what goes on to the root, and what the editing
/// and the storage groups take, which the docs group gives them (COMP-3, COMP-7).
#[derive(Debug)]
pub enum Out {
    /// What the library tells the root.
    Library(library::Out),
    /// What the file tree tells the root.
    Tree(tree::Out),
    /// What the find panel tells the root.
    Find(find::Out),
    /// A command of a child for the runtime.
    Do(Cmd),
    /// Words for the flash line.
    Flash(String),
    /// A load of the documents `ticket`, which replaces the load `replaces`, of the folder `dir`
    /// with the files `extra` and the open note `open`: the docs group adds the files of the
    /// failed writes, so that its answer names the ones that are gone (S76-22, A6W-91).
    Load {
        ticket: Ticket,
        replaces: Option<Ticket>,
        dir: PathBuf,
        extra: Vec<PathBuf>,
        open: Option<PathBuf>,
    },
    /// The newest load saw the files `there` and names `gone` as gone: the storage group marks the
    /// files of its failed writes (S76-17, S76-22).
    Saw {
        there: Vec<PathBuf>,
        gone: Vec<PathBuf>,
    },
    /// The save of `body` to `path` on `known`, the text that the library has of it: the storage
    /// group writes it (WRITE-13).
    SaveOn {
        path: PathBuf,
        body: Shared,
        new: bool,
        known: Option<Shared>,
    },
    /// The load of the library that waits changed. The group gives each such change first of its
    /// outs, in their order, and the docs group routes nothing before it has them, so a change
    /// that the routing starts comes later: the last one that the storage group gets is the load
    /// that waits. The updates of the library whose outs the group drops (a text, a move, the
    /// notes for the tree) change no load (WRITE-31).
    LoadWaits(Option<Ticket>),
    /// The request `ticket` of `asked` is old: its task is cancelled (TICKET-6, TICKET-7).
    Cancel(Asked, Ticket),
    /// The documents of a load, which the library takes as news with the facts of the other
    /// groups: the docs group gives them back in `Msg::LibraryNews` (WRITE-31).
    LoadNews(library::News),
    /// A look that the library took gives the backups (COMP-3, TICKET-1).
    Backups(BTreeMap<PathBuf, Stamp>),
    /// A large document that shows opens in its view, with the height of the screen that the
    /// answer of its open brought (DOC-27, A6W-130).
    Large {
        path: PathBuf,
        budget: u64,
        height: usize,
    },
    /// The notes or the open document changed: the large document that shows scans again
    /// (A6W-31, A6W-51).
    Touched,
    /// The newest load came: the editors take the changes of the documents (WRITE-12).
    Loaded,
    /// The document of an open shows: the editor takes the blocks of its body, which the docs
    /// group took from the answer, before the root takes the open (DOC-9).
    Blocks,
    /// The move of `old` to `target` that the library followed at its ask is done: the editors
    /// and the writes follow now (S76-26, B4B-220).
    Followed { old: PathBuf, target: PathBuf },
    /// A move of `old` that the core asked for is done to `target`: the waiting moves, the editors,
    /// the writes and the visit follow (B4B-190).
    Rebased { old: PathBuf, target: PathBuf },
    /// A change of the undo list of the file tree, for the history of the documents (FILES-136).
    UndoList(crate::core::shared::TreeChange),
    /// A rename from outside: the editors, the writes and the visit follow (TOOLS-16).
    Renamed { old: PathBuf, new: PathBuf },
    /// The user took a base in the base window: the delta reads its base again (WORK-16).
    BaseMoved,
    /// The base window copies this text (FILES-94).
    BaseCopy(String),
    /// The base window asks for a paste (FILES-94).
    BasePaste,
    /// The search of a link `ticket` is old (TICKET-7).
    LinkCancel(Ticket),
    /// A search of a link went to the runtime (LINK-3).
    LinkAsked,
    /// The link opens the file at the line (LINK-3).
    LinkFile(PathBuf, Option<u32>),
    /// No link is at the cursor: the key does this (LINK-5).
    NoLink(link_open::NoLink),
}
