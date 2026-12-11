//! The keys of the file tree that change only the files: the moves in the tree, its name filter,
//! and the popup before a file action in a worktree view (FILES-37).
use super::{Effect, Files};
use crate::keys::TreeAct as TreeKey;
use crate::core::app::TreeAct;
use crate::docs::tree::Kind;
use crate::text::field::{Field, Typed};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::path::PathBuf;

/// What `enter` on a row of the tree gives.
#[derive(Debug, PartialEq, Eq)]
pub enum Picked {
    /// A folder opened or closed, or there is no row.
    Nothing,
    /// A file that the worktree deleted: it does not open (FILES-35).
    Deleted,
    /// A file to open, from the root of the repository.
    File(PathBuf),
}

/// What a key did in the name filter of the tree.
#[derive(Debug)]
pub enum FilterKey {
    Done,
    /// A file action on the selected match.
    Act(TreeAct),
    /// `enter`: open this file, from the root of the repository.
    Open(PathBuf),
}

impl Files {
    /// Enter on a tree row: the file to open, or open / close the folder.
    pub(super) fn activate(&mut self) -> Picked {
        let rows = self.tree.rows();
        let Some(row) = rows.get(self.tree.sel).cloned() else { return Picked::Nothing };
        match row.kind {
            Kind::Dir { .. } => {
                self.tree.toggle(&row.rel);
                Picked::Nothing
            }
            // FILES-86: enter on the old place of a move opens the file at its new place.
            Kind::File if let Some(crate::docs::tree::ChangeKind::MovedTo(to)) = self.tree.change(&row.rel).cloned() => {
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
        let notes = self.tree.view == crate::docs::tree::View::Notes;
        match act {
            TreeKey::Down | TreeKey::Up | TreeKey::Top | TreeKey::Bottom => self.move_in_tree(act, &rows),
            // FILES-77: the Notes view has no folders.
            TreeKey::Unfold | TreeKey::Fold | TreeKey::ExpandAll | TreeKey::CollapseAll if notes => {}
            // Unfold or fold the folder: [+] / [-].
            TreeKey::Unfold | TreeKey::Fold => {
                let want_open = act == TreeKey::Unfold;
                if let Some(r) = row.filter(|r| matches!(r.kind, Kind::Dir { open } if open != want_open)) {
                    self.tree.toggle(&r.rel);
                }
            }
            TreeKey::ExpandAll => self.tree.expand_all(),
            TreeKey::CollapseAll => self.tree.collapse_all(),
            // Close the folder, or jump to the parent folder.
            TreeKey::CloseFolder => match row {
                Some(r) if matches!(r.kind, Kind::Dir { open: true }) => self.tree.toggle(&r.rel),
                Some(r) => self.tree.sel = rows[..sel].iter().rposition(|p| p.depth + 1 == r.depth).unwrap_or(sel),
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
    fn move_in_tree(&mut self, act: TreeKey, rows: &[crate::docs::tree::Row]) {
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
    pub(super) fn key_filter(&mut self, k: KeyEvent, act: Option<crate::keys::ListAct>) -> FilterKey {
        let hidden = self.selection_hidden();
        self.wheeled = None;
        if hidden && matches!(act, Some(crate::keys::ListAct::Open)) {
            return FilterKey::Done;
        }
        let last = self.tree.rows().len().saturating_sub(1);
        let Some(empty) = self.tree.find.as_ref().map(|f| f.is_empty()) else { return FilterKey::Done };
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
            (_, Some(crate::keys::ListAct::Rename)) => return FilterKey::Act(TreeAct::File(self.tree_file(), 'r')),
            (_, Some(crate::keys::ListAct::Delete)) => return FilterKey::Act(TreeAct::File(self.tree_file(), 'd')),
            (_, Some(crate::keys::ListAct::Open)) => {
                let picked = self.tree.rows().get(self.tree.sel).map(|r| r.rel.clone());
                self.tree.find = None;
                if let Some(rel) = picked.filter(|r| !self.tree.deleted.contains(r)) {
                    return FilterKey::Open(rel);
                }
            }
            (_, Some(crate::keys::ListAct::CloseFilter)) if empty => self.tree.find = None,
            (_, Some(crate::keys::ListAct::Down)) => self.tree.sel = (self.tree.sel + 1).min(last),
            (_, Some(crate::keys::ListAct::Up)) => self.tree.sel = self.tree.sel.saturating_sub(1),
            // FILES-67: `[.*]` of the filter.
            (_, Some(crate::keys::ListAct::Regex)) => self.toggle_filter_regex(),
            // FIND-71: the filter has one order.
            (_, Some(crate::keys::ListAct::Sort)) => {}
            _ => {
                if self.tree.find.as_mut().is_some_and(|f| f.key(None, &k) == Typed::Changed) {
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

    /// A file action from the tree. In a worktree view, while its agent answers (`works`), a popup
    /// asks first.
    pub(super) fn tree_act(&mut self, act: TreeAct, works: bool) -> Option<Effect> {
        if self.tree.view.is_worktree() && works {
            self.worktree.confirm = Some(act);
            return None;
        }
        self.run_tree_act(act)
    }

    fn run_tree_act(&mut self, act: TreeAct) -> Option<Effect> {
        match act {
            TreeAct::File(rel, what) => self.ask_file(rel, what),
            TreeAct::New { folder } => {
                self.ask_new(folder);
                None
            }
        }
    }

    /// The popup is open: `y` goes on with the action; any other key drops it.
    pub(super) fn key_confirm(&mut self, yes: bool) -> Option<Effect> {
        let act = self.worktree.confirm.take()?;
        if yes { self.run_tree_act(act) } else { None }
    }

    /// The text of the popup, for agent session `session`, from 0; `yes` is the name of the key
    /// of `yes` in the keymap (KEYMAP-11).
    pub fn confirm_text(&self, session: usize, yes: &str) -> Option<String> {
        let act = self.worktree.confirm.as_ref()?;
        let n = session + 1;
        Some(format!("The agent of session {n} works in this worktree and can change the same files. Go on with the {}? {yes} yes · any other key no", act.name()))
    }
}
