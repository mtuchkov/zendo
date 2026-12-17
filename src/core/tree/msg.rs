//! The messages of the file tree (COMP-1, COMP-5; docs/zendo/files/files.md): its scan, its
//! views, its keys, the name filter, and the row of the open document; what it tells its parent,
//! which saves the view, opens the files and does the file actions (COMP-3, COMP-7).
use super::{Cmd, News, Note, Open};
use crate::core::shared::disk::StructureNow;
use crate::core::shared::tree::View;
use crate::keys::{ListAct, TreeAct};
use crate::text::field::Typed;
use ratatui::crossterm::event::KeyEvent;
use std::path::PathBuf;

/// A message of the file tree.
#[derive(Debug)]
pub enum Msg {
    /// Scan the repository `root`, with the notes outside it and the worktree of the session;
    /// `main`: the session works in the main checkout (FILES-25, FILES-32, SESSIONS-23).
    Scan {
        root: PathBuf,
        notes: Option<PathBuf>,
        worktree: Option<PathBuf>,
        main: bool,
    },
    /// Scan the notes folder `under` of `root` alone.
    ScanIn {
        root: PathBuf,
        under: PathBuf,
    },
    /// Scan the open tree again at the next tick.
    ScanAgain,
    /// What the runtime told: the answer of a scan, or `project-structure.toml`.
    News(News),
    /// The open document, which the library gives when it changes (FILES-58).
    Open(Option<Open>),
    /// Ask for `project-structure.toml` of the repository `root` again.
    LoadStructure(PathBuf),
    /// The end of a message: the tree makes what its view needs of the files and its rows, once
    /// for each change and not each frame (BUDGET-1).
    Settle,
    /// The notes of the notes folder, the newest first, and the date of today: the Notes view
    /// lists them by age (FILES-69).
    Notes {
        notes: Vec<Note>,
        today: chrono::NaiveDate,
    },
    /// zendo moved `old` to `new`, both from the root of the repository: the worktree changed view
    /// pairs them (FILES-87).
    MovedHere {
        old: PathBuf,
        new: PathBuf,
    },
    /// The runtime made a folder: the text view shows it (FILES-17).
    FolderMade,
    /// A key or a paste in the name filter, with its action of `[textbox]` (TEXT-1, TEXT-3).
    FilterKey {
        act: Option<&'static str>,
        key: KeyEvent,
    },
    FilterPaste(String),
    /// The saved view, else the structure when the repository has one, else docs.
    ApplyView {
        saved: String,
        all: bool,
    },
    /// The next view (`v`), with the hint of the strip from the time of the message (FILES-74,
    /// FILES-76).
    NextView,
    /// The first row of the view.
    FirstViewRow,
    /// The tree shows the open document again, now and at each draw.
    FollowAgain,
    FollowCurrent,
    /// The screen shows `rows` rows of the tree in a view of `height` rows: the selection stays in
    /// them (FILES-90).
    Fit {
        rows: usize,
        height: usize,
    },
    /// The row of the open document, or of `rel`, shows.
    RevealCurrent,
    Reveal(PathBuf),
    /// Enter on a row.
    Activate,
    /// A key of `[tree]`.
    Key(TreeAct),
    /// The name filter changed; it closes; a key in it.
    FilterChanged,
    CloseFilter,
    Filter {
        key: KeyEvent,
        act: Option<ListAct>,
    },
    /// The regular expression of the name filter on or off.
    FilterRegex,
    /// Every folder opens or closes (FILES-57).
    ExpandAll,
    CollapseAll,
    /// A click on row `i`; a turn of the wheel.
    SelectRow(usize),
    Scroll {
        up: bool,
        n: usize,
    },
    /// The moves that zendo made before this run come from the state (FILES-87).
    OwnMoves(Vec<(PathBuf, PathBuf)>),
    /// The user chose the base `name` of the worktree changed view of the checkout `dir` (FILES-93).
    SetBase {
        dir: PathBuf,
        name: String,
    },
    /// A click on the button of a move: the row of the place that it leads to is selected, and its
    /// file opens unless it is deleted (FILES-86).
    GoTo(PathBuf),
    /// The worktree that a worktree view lists, for its recap (FILES-29).
    Recap,
    /// The base that the user chose for the checkout `dir` (FILES-93, FILES-100).
    BaseOf(PathBuf),
    /// The moves that zendo made, for the state (FILES-87).
    Moves,
    /// Whether the tree was never filled, or has to fill again.
    Stale,
    /// The user fills the tree, as its open fills it: the repository, or outside a repository only
    /// the notes (FILES-25); the tree pane opens or closes (FILES-4). The parent does each: a step
    /// of a test with no key (decision D3 of #188).
    Fill,
    Toggle,
    /// The tree shows the view `view`, as a click on its letter or `o` shows it (FILES-73,
    /// FILES-76): the tree picks it, and the parent fills the tree and shows the row of the open
    /// document. A test sends it with no click (decision D3 of #188).
    ShowView(View),
}

/// What the file tree tells its parent.
#[derive(Debug)]
pub enum Out {
    /// The scan changed the tree: it is drawn again.
    Changed,
    /// A base of the worktree changed view changed (FILES-93); `worktree`: of the worktree that the
    /// worktree views list.
    BaseSet {
        worktree: bool,
    },
    /// The view is `name` now: the state keeps it.
    View(&'static str),
    /// Enter on the row of a file, or on the old place of a move, or a click on the button of a
    /// move: open this file, from the root of the repository (FILES-86).
    Open(PathBuf),
    /// Enter on a file that the worktree deleted: it does not open (FILES-35).
    Deleted,
    /// The key is no key of the tree: the parent may use it.
    Unused,
    /// `enter` in the name filter: open this file, from the root of the repository.
    FilterOpen(PathBuf),
    /// A key of a file action on the selected file: `d` delete, `r` rename, `m` move (FILES-37).
    File {
        rel: Option<PathBuf>,
        what: char,
    },
    /// `a`: the selected file goes to the chat; none when no file is selected (FILES-15).
    Attach(Option<PathBuf>),
    /// `n` in the Notes view: a new note (FILES-69).
    NewNote,
    /// The worktree that a worktree view lists, with its chosen base and the name of its base
    /// (FILES-29, FILES-100).
    Recap {
        wt: PathBuf,
        base: Option<String>,
        name: String,
    },
    /// The base that the user chose for a checkout, if any (FILES-93, FILES-100).
    BaseOf(Option<String>),
    /// The moves that zendo made (FILES-87).
    Moves(Vec<(PathBuf, PathBuf)>),
    /// The tree was never filled, or has to fill again.
    Stale,
    /// Fill the tree (FILES-25); open or close the tree pane (FILES-4).
    Fill,
    Toggle,
    /// The view that `ShowView` picked shows: the parent fills the tree, and shows the row of the
    /// open document and the first row of the view (FILES-73).
    Shown,
    /// A command for the runtime: a scan, which goes after the commands of the root, or the read
    /// of `project-structure.toml`.
    Do(Cmd),
    /// `project-structure.toml` as the runtime read it: the library keeps it too.
    Structure(Box<StructureNow>),
    /// The tree has the structure that the runtime read: the parent gives it the view that the
    /// state keeps, and the tree scans again.
    Structured,
    /// What a key or a paste did in the name filter.
    Typed(Typed),
}
