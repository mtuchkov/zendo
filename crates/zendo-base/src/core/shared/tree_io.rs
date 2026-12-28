//! The plain data of the commands of the file tree, of the news that the runtime answers (ADR 0009,
//! COMP-6): a scan of the repository and the read of `project-structure.toml`; and of what the tree
//! tells, which the docs group gives on to the root (COMP-3). The runtime does the work; the tree
//! decides. No model lives here.
use crate::core::shared::disk::StructureNow;
use crate::core::shared::tree;
use crate::text::field::Typed;
use std::path::PathBuf;

/// A command of the file tree, which the runtime does (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Walk the repository, or ask git for the changes of a worktree (ADR 0009).
    ScanTree(tree::Scan),
    /// Read `project-structure.toml` of the repository `root`.
    LoadStructure { root: PathBuf },
    /// Make the local branch `main` at `origin/main`, with `origin/main` as its upstream, in the
    /// repository of the checkout `dir` (FILES-147).
    MakeMain { dir: PathBuf },
}

/// What the runtime tells the file tree: the answer of a scan, or `project-structure.toml` as it
/// read it.
#[derive(Debug)]
pub enum News {
    Scanned(Box<tree::Scanned>),
    Structure(Box<StructureNow>),
    /// What came of `Cmd::MakeMain`: true when it made `main`, false when `main` was there
    /// already, as another run made it meanwhile; the error of git (FILES-147, FILES-148).
    MadeMain(Result<bool, String>),
}

/// The change of a file of the worktree changed view as its row shows it: the letter of
/// `git status`, and the other place of a move: the new place of the old one, or the old place of
/// the new one (FILES-83 to FILES-85).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub letter: char,
    pub to: Option<PathBuf>,
    pub from: Option<PathBuf>,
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
    /// A line for the status bar (FILES-147, FILES-148).
    Flash(String),
    /// The local branch `main` is there now: the bases that count from it are read again
    /// (FILES-147).
    MainMade,
}
