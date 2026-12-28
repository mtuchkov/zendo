//! The keys of the file tree that change only the tree: the moves in the tree and its name filter.
use super::{FileTree, FilterKey, Picked};
use crate::core::shared::tree;
use crate::core::shared::tree::{ChangeKind, Kind};
use crate::keys::{KeyCode, KeyEvent};
use crate::keys::{ListAct, TreeAct as TreeKey};
use crate::text::field::{Field, Typed};
use std::path::PathBuf;

impl FileTree {
    /// Enter on a tree row: the file to open, or open / close the folder.
    pub(super) fn activate(&mut self) -> Picked {
        let rows = self.tree.rows();
        let Some(row) = rows.get(self.tree.sel).cloned() else {
            return Picked::Nothing;
        };
        match row.kind {
            Kind::Dir { .. } => {
                self.tree.toggle(&row.rel);
                Picked::Nothing
            }
            // FILES-86: enter on the old place of a move opens the file at its new place.
            Kind::File
                if let Some(ChangeKind::MovedTo(to)) = self.tree.change(&row.rel).cloned() =>
            {
                self.tree.reveal(&to);
                Picked::File(to)
            }
            Kind::File if self.tree.deleted.contains(&row.rel) => Picked::Deleted,
            Kind::File => Picked::File(row.rel),
            Kind::Head => Picked::Nothing,
        }
    }

    /// A key of the tree that only moves in it. False: the action is not one of them.
    pub(super) fn key_tree(&mut self, act: TreeKey) -> bool {
        // A key of the tree shows the selection again after a scroll by the wheel; a key that acts
        // on the selected row only shows it then (FILES-90).
        let hidden = self.selection_hidden();
        self.wheeled = None;
        if hidden && matches!(act, TreeKey::Open | TreeKey::Preview | TreeKey::AddToChat) {
            return true;
        }
        let rows = self.tree.rows();
        let sel = self.tree.sel;
        let row = rows.get(sel);
        let notes = self.tree.view == tree::View::Notes;
        match act {
            TreeKey::Down | TreeKey::Up | TreeKey::Top | TreeKey::Bottom => {
                self.move_in_tree(act, &rows)
            }
            // FILES-77: the Notes view has no folders.
            TreeKey::Unfold | TreeKey::Fold | TreeKey::ExpandAll | TreeKey::CollapseAll
                if notes => {}
            // Unfold or fold the folder: [+] / [-].
            TreeKey::Unfold | TreeKey::Fold => {
                let want_open = act == TreeKey::Unfold;
                if let Some(r) =
                    row.filter(|r| matches!(r.kind, Kind::Dir { open } if open != want_open))
                {
                    self.tree.toggle(&r.rel);
                }
            }
            TreeKey::ExpandAll => self.tree.expand_all(),
            TreeKey::CollapseAll => self.tree.collapse_all(),
            // Close the folder, or jump to the parent folder.
            TreeKey::CloseFolder => match row {
                Some(r) if matches!(r.kind, Kind::Dir { open: true }) => self.tree.toggle(&r.rel),
                Some(r) => {
                    self.tree.sel = rows[..sel]
                        .iter()
                        .rposition(|p| p.depth + 1 == r.depth)
                        .unwrap_or(sel)
                }
                None => {}
            },
            TreeKey::Search => {
                self.tree.find = Some(Field::default());
                self.tree.sel = 0;
            }
            _ => return false,
        }
        true
    }

    /// `j`, `k`, `g`, `G`: the selection moves, over the heads of the Notes view.
    fn move_in_tree(&mut self, act: TreeKey, rows: &[tree::Row]) {
        let n = rows.len();
        if n == 0 {
            return;
        }
        let ok = |i: &usize| rows[*i].kind != Kind::Head;
        let sel = self.tree.sel;
        let to = match act {
            TreeKey::Down => (sel + 1..n).find(ok),
            TreeKey::Up => (0..sel).rev().find(ok),
            TreeKey::Top => (0..n).find(ok),
            _ => (0..n).rev().find(ok),
        };
        self.tree.sel = to.unwrap_or(sel.min(n - 1));
    }

    /// Typing in the file name filter of the tree.
    /// `act` is the action of the key in `[list]`; `esc` is fixed (PANES-48).
    pub(super) fn key_filter(&mut self, k: KeyEvent, act: Option<ListAct>) -> FilterKey {
        let hidden = self.selection_hidden();
        self.wheeled = None;
        if hidden && matches!(act, Some(ListAct::Open)) {
            return FilterKey::Done;
        }
        let last = self.tree.rows().len().saturating_sub(1);
        let Some(empty) = self.tree.find.as_ref().map(|f| f.is_empty()) else {
            return FilterKey::Done;
        };
        match (k.code, act) {
            (KeyCode::Esc, _) => {
                // The tree comes back with the match selected.
                let picked = self.tree_file();
                self.tree.find = None;
                if let Some(rel) = picked {
                    self.tree.reveal(&rel);
                }
            }
            // The keys of the files work on the selected match too.
            (_, Some(ListAct::Rename)) => {
                return FilterKey::File {
                    rel: self.tree_file(),
                    what: 'r',
                };
            }
            (_, Some(ListAct::Delete)) => {
                return FilterKey::File {
                    rel: self.tree_file(),
                    what: 'd',
                };
            }
            (_, Some(ListAct::Open)) => {
                let picked = self.tree.rows().get(self.tree.sel).map(|r| r.rel.clone());
                self.tree.find = None;
                if let Some(rel) = picked.filter(|r| !self.tree.deleted.contains(r)) {
                    return FilterKey::Open(rel);
                }
            }
            (_, Some(ListAct::CloseFilter)) if empty => self.tree.find = None,
            (_, Some(ListAct::Down)) => self.tree.sel = (self.tree.sel + 1).min(last),
            (_, Some(ListAct::Up)) => self.tree.sel = self.tree.sel.saturating_sub(1),
            // FILES-67: `[.*]` of the filter.
            (_, Some(ListAct::Regex)) => self.toggle_filter_regex(),
            // FIND-71: the filter has one order.
            (_, Some(ListAct::Sort)) => {}
            _ => {
                if self
                    .tree
                    .find
                    .as_mut()
                    .is_some_and(|f| f.key(None, &k) == Typed::Changed)
                {
                    self.tree.sel = 0;
                }
            }
        }
        FilterKey::Done
    }

    /// `[.*]` or `alt-r` in the filter: the text is a regular expression, or words again (FILES-67).
    pub(super) fn toggle_filter_regex(&mut self) {
        self.wheeled = None;
        self.tree.find_regex = !self.tree.find_regex;
        self.tree.sel = 0;
    }

    /// The field of the filter, for the keys of the field.
    pub(super) fn filter_field(&mut self) -> Option<&mut Field> {
        self.tree.find.as_mut()
    }

    /// The text of the filter changed: the first match is selected.
    pub(super) fn filter_changed(&mut self) {
        self.wheeled = None;
        self.tree.sel = 0;
    }

    /// The selected row of the tree, when it is a file.
    pub(super) fn tree_file(&self) -> Option<PathBuf> {
        self.selected_rel(|row| row.kind == Kind::File)
    }

    /// The selected row of the tree, when it is a folder and not a section of the structure view:
    /// a group of materials or the notes, whose path is not the folder that the row shows
    /// (FILES-126).
    pub(super) fn tree_folder(&self) -> Option<PathBuf> {
        self.selected_rel(|row| matches!(row.kind, Kind::Dir { .. }) && !row.section)
    }

    fn selected_rel(&self, of: impl Fn(&tree::Row) -> bool) -> Option<PathBuf> {
        let rows = self.tree.rows();
        rows.get(self.tree.sel)
            .filter(|row| of(row))
            .map(|row| row.rel.clone())
    }
}
