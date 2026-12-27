//! What the screen draws of the file tree, as plain data (VIEW-1): the views of the strip, the
//! rows with the selected one, the filter, the changes of the worktree changed view and what
//! `project-structure.toml` says of the selected row. The file tree of the docs group builds it and
//! decides; the screen and the root read it (COMP-2). No model lives here.
use crate::core::shared::tree;
use crate::core::shared::tree::Row;
use crate::core::shared::tree_io::Change;
use crate::text::field::Field;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

/// The file tree as the screen draws it.
pub struct TreeView<'a> {
    /// The view that shows, and each view of the strip with whether the session can show it
    /// (FILES-4, FILES-70, FILES-82).
    pub view: tree::View,
    pub views: Vec<(tree::View, bool)>,
    /// A worktree view shows: the foot shows the recap of the worktree (FILES-28).
    pub worktree_view: bool,
    /// The names show their extension: the text view and the worktree views, where files of every
    /// kind are.
    pub extensions: bool,
    /// Until when the hint of the strip shows (FILES-74).
    pub hint_until: Option<Instant>,
    /// The rows, the selected one and the first one on the screen.
    pub rows: Rc<[Row]>,
    pub sel: usize,
    pub scroll: usize,
    /// The file of the selected row, and the folder of the selection with a `/` at its end, empty
    /// at the root: a new file or folder starts there.
    pub file: Option<PathBuf>,
    pub folder: String,
    /// The change of each file of the worktree changed view, while it shows (FILES-83).
    pub changes: BTreeMap<PathBuf, Change>,
    /// The deleted files of the worktree changed view (FILES-35).
    pub deleted: &'a BTreeSet<PathBuf>,
    /// The name filter while it is on, and `[.*]` (FILES-11, FILES-67).
    pub filter: Option<&'a Field>,
    pub regex: bool,
    /// The row of the open document (FILES-58).
    pub current: Option<PathBuf>,
    /// The name of the project and the number of its main materials, while the structure view
    /// shows them; the files of the last scan.
    pub project: Option<(&'a str, usize)>,
    pub files: &'a [PathBuf],
    /// What `project-structure.toml` says of the selected row: its `about`, and the rules for the
    /// agent of each entry that covers it, the closest one last.
    pub about: Option<&'a str>,
    pub rules: Vec<&'a str>,
    /// The name of the view in the head, and the base of the worktree changed view (FILES-96).
    pub label: &'static str,
    pub base: Option<&'a str>,
    /// The worktree of the active agent session, the folder whose changes the changed view lists,
    /// and that folder while the changed view shows: its name is a button (FILES-32, FILES-81,
    /// FILES-91).
    pub worktree: Option<PathBuf>,
    pub changes_dir: Option<PathBuf>,
    pub changes_shown: Option<PathBuf>,
    /// Agent session 0 works in the main checkout (SESSIONS-23).
    pub main_checkout: bool,
    /// The walk of the text files runs; git reads the changes; the error of git (FILES-79,
    /// ADR 0009).
    pub walking: bool,
    pub scanning: bool,
    pub error: Option<&'a str>,
    /// The scan that the source of the tree does again (SUB-3); the tree was never filled, or has to
    /// fill again; the number of the answers of the walks (TABS-22).
    pub watched: Option<&'a tree::Scan>,
    pub stale: bool,
    pub walks: u64,
}
