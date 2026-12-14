//! The file tree of the library as messages (COMP-1, COMP-4; docs/zendo/files/files.md): its scan,
//! its views, its keys, the name filter, and the row of the open document. The parent saves the
//! view, opens the files and does the file actions (COMP-7).
use super::Files;
use crate::core::app::{FilterKey, Picked};
use crate::docs::tree::View;
use ratatui::crossterm::event::KeyEvent;
use std::path::PathBuf;
use std::time::Instant;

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
    /// The scan came at `now`.
    Scanned {
        answer: Box<crate::docs::tree::Scanned>,
        now: Instant,
    },
    /// The saved view, else the structure when the repository has one, else docs.
    ApplyView {
        saved: String,
        all: bool,
    },
    /// The next view (`v`), or the view `view` (FILES-73, FILES-76).
    NextView(Instant),
    PickView(View),
    /// The first row of the view.
    FirstViewRow,
    /// The tree shows the open document again, now and at each draw; at the next look.
    FollowAgain,
    FollowCurrent,
    FollowAtLook,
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
    Key(crate::keys::TreeAct),
    /// The name filter changed; it closes; a key in it.
    FilterChanged,
    CloseFilter,
    Filter {
        key: KeyEvent,
        act: Option<crate::keys::ListAct>,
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
}

/// What the file tree tells its parent.
#[derive(Debug)]
pub enum Out {
    /// The scan changed the tree: it is drawn again.
    Changed,
    /// A base of the worktree changed view changed (FILES-93); `worktree`: of the worktree that the
    /// worktree views list.
    BaseSet { worktree: bool },
    /// The view is `name` now: the state keeps it.
    View(&'static str),
    /// What enter on a row gives.
    Picked(Picked),
    /// The key is no key of the tree: the parent may use it.
    Unused,
    /// What a key did in the name filter.
    Filter(FilterKey),
    /// A key of a file action on the selected file (FILES-37).
    Act(crate::core::app::TreeAct),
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
    /// Ask the runtime for a scan: the command goes after those of the root.
    Ask(Box<crate::core::app::Cmd>),
}

/// The update of the file tree, a part of the library.
pub fn update(files: &mut Files, msg: Msg) -> Vec<Out> {
    files.tree_update(msg)
}

impl Files {
    fn tree_update(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::Scan {
                root,
                notes,
                worktree,
                main,
            } => {
                self.set_main_checkout(main);
                self.scan(&root, notes, worktree)
                    .map(|cmd| Out::Ask(Box::new(cmd)))
            }
            Msg::ScanIn { root, under } => self
                .scan_in(&root, &under)
                .map(|cmd| Out::Ask(Box::new(cmd))),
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
                    .chain(scan.map(|cmd| Out::Ask(Box::new(cmd))))
                    .collect();
            }
            Msg::Scanned { answer, now } => self.tree_scanned(*answer, now).then_some(Out::Changed),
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
            Msg::FollowCurrent => {
                self.follow_current();
                None
            }
            Msg::FollowAtLook => {
                self.follow_at_look();
                None
            }
            Msg::RevealCurrent => {
                self.reveal_current();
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
            Msg::NextView(now) => Some(Out::View(self.next_view(now))),
            Msg::PickView(view) => Some(Out::View(self.pick_view(view))),
            Msg::Activate => Some(Out::Picked(self.activate())),
            Msg::Key(act) => self.key_said(act),
            Msg::FilterChanged => {
                self.filter_changed();
                None
            }
            Msg::Filter { key, act } => Some(Out::Filter(self.key_filter(key, act))),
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
    fn key_said(&mut self, act: crate::keys::TreeAct) -> Option<Out> {
        use crate::keys::TreeAct as Key;
        if self.key_tree(act) {
            return None;
        }
        let file =
            |files: &Self, what| Out::Act(crate::core::app::TreeAct::File(files.tree_file(), what));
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
                opens.then(|| Out::Picked(self.activate()))
            }
            Msg::Recap => self.recap(),
            Msg::BaseOf(dir) => Some(Out::BaseOf(self.tree.base_of(&dir).map(str::to_string))),
            Msg::Moves => Some(Out::Moves(self.tree.own_moves().to_vec())),
            Msg::Stale => self.tree.stale().then_some(Out::Stale),
            // `tree_update` and `tree_keys` take these.
            Msg::Scan { .. }
            | Msg::ScanIn { .. }
            | Msg::ScanAgain
            | Msg::OwnMoves(_)
            | Msg::SetBase { .. }
            | Msg::Scanned { .. }
            | Msg::ApplyView { .. }
            | Msg::FirstViewRow => None,
            Msg::FollowAgain
            | Msg::FollowCurrent
            | Msg::FollowAtLook
            | Msg::RevealCurrent
            | Msg::Reveal(_)
            | Msg::Fit { .. } => None,
            Msg::NextView(_)
            | Msg::PickView(_)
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

#[cfg(test)]
#[path = "tree_msg_tests.rs"]
mod tests;
