//! The update of the file tree: each message changes the tree, and tells the parent what occurred
//! (COMP-1, COMP-3).
use super::{Cmd, FileTree, FilterKey, Msg, News, Out, Picked};
use crate::core::shared::tree::View;
use crate::keys::TreeAct;
use std::time::Instant;

impl FileTree {
    /// The message `msg`, at the time `now` that the message of the root brought (MSG-3): the tree
    /// changes, and tells its parent what occurred (COMP-1, COMP-3).
    pub fn update(&mut self, msg: Msg, now: Instant) -> Vec<Out> {
        let open = self.open.clone();
        let open = open.as_ref();
        let out = match msg {
            Msg::Scan {
                root,
                notes,
                worktree,
                main,
            } => {
                self.set_main_checkout(main);
                self.scan(&root, notes, worktree).map(Out::Do)
            }
            Msg::ScanIn { root, under } => self.scan_in(&root, &under).map(Out::Do),
            Msg::News(News::Scanned(answer)) => self
                .tree_scanned(*answer, now, open)
                .then_some(Out::Changed),
            Msg::News(News::Structure(read)) => {
                self.structure_loaded(&read);
                return vec![Out::Structure(read), Out::Structured];
            }
            Msg::NextView => Some(Out::View(self.next_view(now))),
            Msg::Open(open) => {
                self.open = open;
                None
            }
            Msg::LoadStructure(root) => Some(Out::Do(Cmd::LoadStructure { root })),
            Msg::FollowCurrent => {
                self.follow_current(open);
                None
            }
            Msg::RevealCurrent => {
                self.reveal_current(open);
                None
            }
            other => return self.tree_update(other),
        };
        out.into_iter().collect()
    }

    fn tree_update(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::ScanAgain => {
                self.scan_again();
                None
            }
            Msg::OwnMoves(moves) => {
                self.set_own_moves(moves);
                None
            }
            Msg::SetBase { dir, name } => {
                let worktree = self.tree.worktree.as_ref() == Some(&dir);
                let (changed, scan) = self.set_base(dir, name);
                return changed
                    .then_some(Out::BaseSet { worktree })
                    .into_iter()
                    .chain(scan.map(Out::Do))
                    .collect();
            }
            Msg::ApplyView { saved, all } => {
                self.apply_tree_view(&saved, all);
                None
            }
            Msg::FirstViewRow => {
                self.first_view_row();
                None
            }
            Msg::FollowAgain => {
                self.follow_again();
                None
            }
            Msg::Settle => {
                self.tree.settle();
                None
            }
            Msg::Notes { notes, today } => {
                self.set_notes(&notes, today);
                None
            }
            Msg::MovedHere { old, new } => {
                self.tree.moved_here(old, new);
                None
            }
            Msg::FolderMade => {
                self.folder_made();
                None
            }
            Msg::Fit { rows, height } => {
                self.fit_tree(rows, height);
                None
            }
            Msg::Reveal(rel) => {
                self.reveal(&rel);
                None
            }
            other => return self.tree_keys(other),
        };
        out.into_iter().collect()
    }

    /// The views, the keys, the filter and the rows of the tree.
    fn tree_keys(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::ShowView(view) => return vec![Out::View(self.pick_view(view)), Out::Shown],
            Msg::Activate => Self::picked(self.activate()),
            Msg::Key(act) => self.key_said(act),
            Msg::FilterChanged => {
                self.filter_changed();
                None
            }
            Msg::Filter { key, act } => match self.key_filter(key, act) {
                FilterKey::Done => None,
                FilterKey::File { rel, what } => Some(Out::File { rel, what }),
                FilterKey::Open(rel) => Some(Out::FilterOpen(rel)),
            },
            Msg::FilterKey { act, key } => self
                .filter_field()
                .map(|field| Out::Typed(field.key(act, &key))),
            Msg::FilterPaste(text) => self
                .filter_field()
                .map(|field| Out::Typed(field.paste(&text))),
            Msg::CloseFilter => {
                self.close_filter();
                None
            }
            Msg::FilterRegex => {
                self.toggle_filter_regex();
                None
            }
            Msg::ExpandAll => {
                self.expand_all();
                None
            }
            Msg::CollapseAll => {
                self.collapse_all();
                None
            }
            Msg::SelectRow(i) => {
                self.select_row(i);
                None
            }
            Msg::Scroll { up, n } => {
                self.scroll_tree(up, n);
                None
            }
            other => return self.tree_asks(other),
        };
        out.into_iter().collect()
    }

    /// A key of the tree that the tree does not do itself: what the parent does with the selected
    /// file, else the key is unused.
    fn key_said(&mut self, act: TreeAct) -> Option<Out> {
        use crate::keys::TreeAct as Key;
        if self.key_tree(act) {
            return None;
        }
        let file = |tree: &Self, what| Out::File {
            rel: tree.tree_file(),
            what,
        };
        match act {
            Key::Delete => Some(file(self, 'd')),
            Key::Rename => Some(file(self, 'r')),
            Key::Move => Some(file(self, 'm')),
            Key::AddToChat => Some(Out::Attach(self.tree_file())),
            // FILES-69: `n` writes a new note in the Notes view.
            Key::NewNote => (self.tree.view == View::Notes).then_some(Out::NewNote),
            _ => Some(Out::Unused),
        }
    }

    /// The questions of the parent about the tree, and the button of a move.
    fn tree_asks(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::GoTo(to) => {
                let opens = !self.tree.deleted.contains(&to);
                self.reveal(&to);
                opens.then(|| Self::picked(self.activate())).flatten()
            }
            Msg::Recap => self.recap(),
            Msg::BaseOf(dir) => Some(Out::BaseOf(self.tree.base_of(&dir).map(str::to_string))),
            Msg::Moves => Some(Out::Moves(self.tree.own_moves().to_vec())),
            Msg::Stale => self.tree.stale().then_some(Out::Stale),
            Msg::Fill => Some(Out::Fill),
            Msg::Toggle => Some(Out::Toggle),
            // `update`, `tree_update` and `tree_keys` take these.
            Msg::Scan { .. }
            | Msg::ScanIn { .. }
            | Msg::News(_)
            | Msg::Open(_)
            | Msg::LoadStructure(_)
            | Msg::Settle
            | Msg::Notes { .. }
            | Msg::MovedHere { .. }
            | Msg::FolderMade
            | Msg::FilterKey { .. }
            | Msg::FilterPaste(_)
            | Msg::ScanAgain
            | Msg::OwnMoves(_)
            | Msg::SetBase { .. }
            | Msg::ApplyView { .. }
            | Msg::FirstViewRow => None,
            Msg::FollowAgain
            | Msg::FollowCurrent
            | Msg::RevealCurrent
            | Msg::Reveal(_)
            | Msg::Fit { .. } => None,
            Msg::NextView
            | Msg::ShowView(_)
            | Msg::Activate
            | Msg::Key(_)
            | Msg::FilterChanged
            | Msg::Filter { .. }
            | Msg::CloseFilter
            | Msg::FilterRegex => None,
            Msg::ExpandAll | Msg::CollapseAll | Msg::SelectRow(_) | Msg::Scroll { .. } => None,
        };
        out.into_iter().collect()
    }

    /// What enter on a row gave, as the parent takes it.
    fn picked(picked: Picked) -> Option<Out> {
        match picked {
            Picked::Nothing => None,
            Picked::Deleted => Some(Out::Deleted),
            Picked::File(rel) => Some(Out::Open(rel)),
        }
    }

    /// The worktree that a worktree view lists, with its base (FILES-29, FILES-100).
    fn recap(&self) -> Option<Out> {
        let wt = self
            .tree
            .worktree
            .clone()
            .filter(|_| self.tree.view.is_worktree())?;
        let (base, name) = (
            self.tree.base_of(&wt).map(str::to_string),
            self.tree.base_name(&wt).unwrap_or("main").to_string(),
        );
        Some(Out::Recap { wt, base, name })
    }
}
