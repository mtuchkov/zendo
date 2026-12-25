//! What the screen draws of the file tree, as data (VIEW-1): the root and the screen read the tree
//! only through this view and through its messages (COMP-2, COMP-3; docs/zendo/files/files.md).
use super::FileTree;
use crate::core::shared::tree;
use crate::core::shared::tree::{ChangeKind, Kind, Row};
pub use crate::core::shared::tree_io::Change;
use crate::text::field::Field;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

/// The file tree as the screen draws it.
pub struct View<'a> {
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

impl FileTree {
    /// The base that the user chose for the checkout `dir` (FILES-93, FILES-100).
    pub fn base_of(&self, dir: &Path) -> Option<String> {
        self.tree.base_of(dir).map(str::to_string)
    }

    /// The moves that zendo made, for the state (FILES-87).
    pub fn own_moves(&self) -> Vec<(PathBuf, PathBuf)> {
        self.tree.own_moves().to_vec()
    }

    /// The open tree was never filled, or has to fill again.
    pub fn stale(&self) -> bool {
        self.tree.stale()
    }

    /// The worktree that a worktree view lists, with its base and the name of its base, for its
    /// recap (FILES-29, FILES-100).
    pub fn recap(&self) -> Option<(PathBuf, Option<String>, String)> {
        let wt = self
            .tree
            .worktree
            .clone()
            .filter(|_| self.tree.view.is_worktree())?;
        let base = self.tree.base_of(&wt).map(str::to_string);
        let name = self.tree.base_name(&wt).unwrap_or("main").to_string();
        Some((wt, base, name))
    }

    /// The name of the base of the checkout `dir`: the chosen one, else the one that git counted
    /// from last for it (FILES-96, FILES-97).
    pub fn base_name(&self, dir: &Path) -> Option<String> {
        self.tree.base_name(dir).map(str::to_string)
    }

    /// What the screen draws of the file tree (VIEW-1).
    pub fn view(&self) -> View<'_> {
        let rows = self.tree.rows();
        let (about, rules) = self.tree.said_of_selected();
        let changed = self.tree.view == tree::View::WorktreeChanged;
        View {
            view: self.tree.view,
            views: self
                .tree
                .views()
                .into_iter()
                .map(|v| (v, self.tree.can_show(v)))
                .collect(),
            worktree_view: self.tree.view.is_worktree(),
            extensions: self.tree.view == tree::View::Text || self.tree.view.is_worktree(),
            hint_until: self.tree.hint_until,
            sel: self.tree.sel,
            scroll: self.tree.scroll,
            file: rows
                .get(self.tree.sel)
                .filter(|r| r.kind == Kind::File)
                .map(|r| r.rel.clone()),
            folder: Self::folder_of(rows.get(self.tree.sel)),
            changes: self
                .tree
                .changes()
                .iter()
                .filter(|_| changed)
                .map(|(rel, kind)| (rel.clone(), Self::change_of(kind)))
                .collect(),
            rows,
            deleted: &self.tree.deleted,
            filter: self.tree.find.as_ref(),
            regex: self.tree.find_regex,
            current: self.current_in_tree(self.open.as_ref()),
            project: self.tree.project_head(),
            files: self.tree.files(),
            about,
            rules,
            label: self.tree.filter_label(),
            base: self.tree.shown_base(),
            worktree: self.tree.worktree.clone(),
            changes_dir: self.tree.changes_dir(),
            changes_shown: self.tree.changes_dir().filter(|_| changed),
            main_checkout: self.tree.main_checkout,
            walking: self.tree.walking(),
            scanning: self.tree.scanning(),
            error: self.tree.error(),
            watched: self.tree.watched(),
            stale: self.tree.stale(),
            walks: self.tree_walks,
        }
    }

    /// The folder of the row `row`, with a `/` at the end; empty at the root.
    fn folder_of(row: Option<&Row>) -> String {
        let Some(r) = row else { return String::new() };
        let dir = match r.kind {
            Kind::Dir { .. } => r.rel.clone(),
            Kind::File | Kind::Head => r.rel.parent().map(Path::to_path_buf).unwrap_or_default(),
        };
        let s = dir.display().to_string();
        if s.is_empty() { s } else { format!("{s}/") }
    }

    /// A change of the worktree changed view as its row shows it.
    fn change_of(kind: &ChangeKind) -> Change {
        let (to, from) = match kind {
            ChangeKind::MovedTo(to) => (Some(to.clone()), None),
            ChangeKind::MovedFrom(from) => (None, Some(from.clone())),
            ChangeKind::Added | ChangeKind::Modified | ChangeKind::Deleted => (None, None),
        };
        Change {
            letter: kind.letter(),
            to,
            from,
        }
    }
}
