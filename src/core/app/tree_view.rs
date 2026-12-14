//! What the screen draws of the file tree, as data (VIEW-1): the root and the screen read the tree
//! only through this view and through its messages (COMP-2, COMP-3; docs/zendo/files/files.md).
use super::Files;
use crate::docs::tree::{ChangeKind, Kind, Row, View};
use crate::text::field::Field;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

/// The file tree as the screen draws it.
pub struct TreeView<'a> {
    /// The view that shows, and each view of the strip with whether the session can show it
    /// (FILES-4, FILES-70, FILES-82).
    pub view: View,
    pub views: Vec<(View, bool)>,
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
    /// The file of the selected row.
    pub file: Option<PathBuf>,
    /// The change of each file of the worktree changed view, while it shows (FILES-83).
    pub changes: BTreeMap<PathBuf, TreeChange>,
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
    /// The name of the base of each checkout that has one: the chosen one, else the one that git
    /// counted from last (FILES-96, FILES-97).
    pub base_names: BTreeMap<PathBuf, String>,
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
    /// The tree was never filled, or has to fill again; the number of the answers of the walks
    /// (TABS-22).
    pub stale: bool,
    pub walks: u64,
}

/// The change of a file of the worktree changed view as its row shows it: the letter of
/// `git status`, and the other place of a move: the new place of the old one, or the old place of
/// the new one (FILES-83 to FILES-85).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeChange {
    pub letter: char,
    pub to: Option<PathBuf>,
    pub from: Option<PathBuf>,
}

impl Files {
    /// What the screen draws of the file tree (VIEW-1).
    pub fn tree_view(&self) -> TreeView<'_> {
        let t = &self.tree;
        let rows = t.rows();
        let picked = rows
            .get(t.sel.min(rows.len().saturating_sub(1)))
            .map(|r| r.rel.clone());
        let structure = t.structure.as_ref().zip(picked);
        TreeView {
            view: t.view,
            views: t.views().into_iter().map(|v| (v, t.can_show(v))).collect(),
            worktree_view: t.view.is_worktree(),
            extensions: t.view == View::Text || t.view.is_worktree(),
            hint_until: t.hint_until,
            sel: t.sel,
            scroll: t.scroll,
            file: rows
                .get(t.sel)
                .filter(|r| r.kind == Kind::File)
                .map(|r| r.rel.clone()),
            changes: t
                .changes()
                .iter()
                .filter(|_| t.view == View::WorktreeChanged)
                .map(|(rel, kind)| (rel.clone(), Self::change_of(kind)))
                .collect(),
            rows,
            deleted: &t.deleted,
            filter: t.find.as_ref(),
            regex: t.find_regex,
            current: self.current_in_tree(),
            project: t.structured().map(|st| {
                (
                    st.project.name.as_deref().unwrap_or("PROJECT"),
                    st.main().count(),
                )
            }),
            files: t.files(),
            about: structure.as_ref().and_then(|(st, rel)| st.about(rel)),
            rules: structure
                .as_ref()
                .map(|(st, rel)| {
                    st.covering(rel)
                        .into_iter()
                        .filter_map(|e| e.claude.as_deref())
                        .collect()
                })
                .unwrap_or_default(),
            label: t.filter_label(),
            base: t.shown_base(),
            base_names: t.base_names(),
            worktree: t.worktree.clone(),
            changes_dir: t.changes_dir(),
            changes_shown: t.changes_dir().filter(|_| t.view == View::WorktreeChanged),
            main_checkout: t.main_checkout,
            walking: t.walking(),
            scanning: t.scanning(),
            error: t.error(),
            stale: t.stale(),
            walks: self.tree_walks,
        }
    }

    /// A change of the worktree changed view as its row shows it.
    fn change_of(kind: &ChangeKind) -> TreeChange {
        let (to, from) = match kind {
            ChangeKind::MovedTo(to) => (Some(to.clone()), None),
            ChangeKind::MovedFrom(from) => (None, Some(from.clone())),
            ChangeKind::Added | ChangeKind::Modified | ChangeKind::Deleted => (None, None),
        };
        TreeChange {
            letter: kind.letter(),
            to,
            from,
        }
    }
}
