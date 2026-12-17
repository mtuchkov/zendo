//! The file tree, a component of the docs group (COMP-1, COMP-8; docs/zendo/files/files.md): the
//! files of the repository in views, its scans and the structure that it shows, its keys and its
//! name filter, the row of the open document, and its rows on the screen. The library gives it the
//! open document, the rows of the Notes view and the moves of zendo; it tells its parent what
//! occurred, and asks the runtime with its commands, whose answers come back as its news (COMP-6).
use crate::core::shared::disk::StructureNow;
use crate::core::shared::tree;
use crate::core::shared::tree::Tree;
use std::path::PathBuf;

/// The model of the file tree.
#[derive(Default)]
pub struct FileTree {
    /// The views, the files and the folders of the scans, the open folders, the selection.
    tree: Tree,
    /// The selected row when the wheel scrolled the tree last: the fit leaves the selection off the
    /// screen until the selection changes, or a key or a reveal of the tree comes (FILES-90).
    wheeled: Option<usize>,
    /// The rows of the tree on the screen at the last fit.
    tree_h: usize,
    /// The open document that last showed the selection of the tree again (FILES-90).
    shown_for: Option<PathBuf>,
    /// The open document that the tree showed last (FILES-58); none: the tree shows it again.
    followed: Option<PathBuf>,
    /// The answers of the walks of the tree that came: a walk follows the rules of git too.
    tree_walks: u64,
    /// The open document, as the library gave it last.
    open: Option<Open>,
}

/// A note of the notes folder, as the library gives it for the Notes view: its path from the root
/// of the repository, its title, and the day of its last change (FILES-69).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub rel: PathBuf,
    pub title: String,
    pub day: chrono::NaiveDate,
}

/// The open document, which the library gives when it changes: its path, its path from the root of
/// the repository, and for a file of a worktree its place in the repository, where the views that
/// are no worktree view show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    pub path: PathBuf,
    pub rel: PathBuf,
    pub place: Option<PathBuf>,
}

/// A command of the file tree, which the runtime does (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Walk the repository, or ask git for the changes of a worktree (ADR 0009).
    ScanTree(tree::Scan),
    /// Read `project-structure.toml` of the repository `root`.
    LoadStructure { root: PathBuf },
}

/// What the runtime tells the file tree: the answer of a scan, or `project-structure.toml` as it
/// read it.
#[derive(Debug)]
pub enum News {
    Scanned(Box<tree::Scanned>),
    Structure(Box<StructureNow>),
}

/// What `enter` on a row of the tree gives.
#[derive(Debug, PartialEq, Eq)]
enum Picked {
    /// A folder opened or closed, or there is no row.
    Nothing,
    /// A file that the worktree deleted: it does not open (FILES-35).
    Deleted,
    /// A file to open, from the root of the repository.
    File(PathBuf),
}

/// What a key did in the name filter of the tree.
#[derive(Debug)]
enum FilterKey {
    Done,
    /// A file action on the selected match: `d` delete or `r` rename (FILES-37).
    File {
        rel: Option<PathBuf>,
        what: char,
    },
    /// `enter`: open this file, from the root of the repository.
    Open(PathBuf),
}

mod keys;
mod msg;
mod scan;
mod update;
mod view;
pub use msg::{Msg, Out};
pub use view::{Change, View};

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
