//! The messages of the tree that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! graph of the app sees a function as an item, not one that a macro writes.
use crate::core::docs::Msg;
use crate::core::docs::tree;
use crate::core::docs::{FieldAt, FieldMsg};
use crate::core::shared::tree::View;
use crate::keys::ListAct;
use crate::keys::TreeAct;
use std::path::PathBuf;

impl Msg {
    /// Scan the repository `root`, with the notes outside it and the worktree of the session;
    /// `main`: the session works in the main checkout (FILES-25, FILES-32, SESSIONS-23).
    pub fn tree_scan(
        root: PathBuf,
        notes: Option<PathBuf>,
        worktree: Option<PathBuf>,
        main: bool,
    ) -> Msg {
        Msg::Tree(tree::Msg::Scan {
            root,
            notes,
            worktree,
            main,
        })
    }

    /// Scan the notes folder `under` of `root` alone.
    pub fn tree_scan_in(root: PathBuf, under: PathBuf) -> Msg {
        Msg::Tree(tree::Msg::ScanIn { root, under })
    }

    /// Scan the open tree again at the next tick.
    pub fn tree_scan_again() -> Msg {
        Msg::Tree(tree::Msg::ScanAgain)
    }

    /// Ask for `project-structure.toml` of the repository `root` again.
    pub fn tree_load_structure(path: PathBuf) -> Msg {
        Msg::Tree(tree::Msg::LoadStructure(path))
    }

    /// The end of a message: the tree makes what its view needs of the files and its rows, once
    /// for each change and not each frame (BUDGET-1).
    pub fn tree_settle() -> Msg {
        Msg::Tree(tree::Msg::Settle)
    }

    /// zendo moved `old` to `new`, both from the root of the repository: the worktree changed view
    /// pairs them (FILES-87).
    pub fn tree_moved_here(old: PathBuf, new: PathBuf) -> Msg {
        Msg::Tree(tree::Msg::MovedHere { old, new })
    }

    /// The runtime made a folder: the text view shows it (FILES-17).
    pub fn tree_folder_made() -> Msg {
        Msg::Tree(tree::Msg::FolderMade)
    }

    /// The saved view, else the structure when the repository has one, else docs.
    pub fn tree_apply_view(saved: String, all: bool) -> Msg {
        Msg::Tree(tree::Msg::ApplyView { saved, all })
    }

    /// The next view (`v`), with the hint of the strip from the time of the message (FILES-74,
    /// FILES-76).
    pub fn tree_next_view() -> Msg {
        Msg::Tree(tree::Msg::NextView)
    }

    /// The first row of the view.
    pub fn tree_first_view_row() -> Msg {
        Msg::Tree(tree::Msg::FirstViewRow)
    }

    /// The tree shows the open document again, now and at each draw.
    pub fn tree_follow_again() -> Msg {
        Msg::Tree(tree::Msg::FollowAgain)
    }

    /// The message `FollowCurrent` of the tree.
    pub fn tree_follow_current() -> Msg {
        Msg::Tree(tree::Msg::FollowCurrent)
    }

    /// The screen shows `rows` rows of the tree in a view of `height` rows: the selection stays in
    /// them (FILES-90).
    pub fn tree_fit(rows: usize, height: usize) -> Msg {
        Msg::Tree(tree::Msg::Fit { rows, height })
    }

    /// The row of the open document, or of `rel`, shows.
    pub fn tree_reveal_current() -> Msg {
        Msg::Tree(tree::Msg::RevealCurrent)
    }

    /// The message `Reveal` of the tree.
    pub fn tree_reveal(path: PathBuf) -> Msg {
        Msg::Tree(tree::Msg::Reveal(path))
    }

    /// Enter on a row.
    pub fn tree_activate() -> Msg {
        Msg::Tree(tree::Msg::Activate)
    }

    /// A key of `[tree]`.
    pub fn tree_key(tree_act: TreeAct) -> Msg {
        Msg::Tree(tree::Msg::Key(tree_act))
    }

    /// The name filter changed; it closes; a key in it.
    pub fn tree_filter_changed() -> Msg {
        Msg::Tree(tree::Msg::FilterChanged)
    }

    /// The message `CloseFilter` of the tree.
    pub fn tree_close_filter() -> Msg {
        Msg::Tree(tree::Msg::CloseFilter)
    }

    /// The regular expression of the name filter on or off.
    pub fn tree_filter_regex() -> Msg {
        Msg::Tree(tree::Msg::FilterRegex)
    }

    /// Every folder opens or closes (FILES-57).
    pub fn tree_expand_all() -> Msg {
        Msg::Tree(tree::Msg::ExpandAll)
    }

    /// The message `CollapseAll` of the tree.
    pub fn tree_collapse_all() -> Msg {
        Msg::Tree(tree::Msg::CollapseAll)
    }

    /// A click on row `i`; a turn of the wheel.
    pub fn tree_select_row(n: usize) -> Msg {
        Msg::Tree(tree::Msg::SelectRow(n))
    }

    /// The message `Scroll` of the tree.
    pub fn tree_scroll(up: bool, n: usize) -> Msg {
        Msg::Tree(tree::Msg::Scroll { up, n })
    }

    /// The moves that zendo made before this run come from the state (FILES-87).
    pub fn tree_own_moves(path: Vec<(PathBuf, PathBuf)>) -> Msg {
        Msg::Tree(tree::Msg::OwnMoves(path))
    }

    /// The user chose the base `name` of the worktree changed view of the checkout `dir` (FILES-93).
    pub fn tree_set_base(dir: PathBuf, name: String) -> Msg {
        Msg::Tree(tree::Msg::SetBase { dir, name })
    }

    /// A click on the button of a move: the row of the place that it leads to is selected, and its
    /// file opens unless it is deleted (FILES-86).
    pub fn tree_go_to(path: PathBuf) -> Msg {
        Msg::Tree(tree::Msg::GoTo(path))
    }

    /// The worktree that a worktree view lists, for its recap (FILES-29).
    pub fn tree_recap() -> Msg {
        Msg::Tree(tree::Msg::Recap)
    }

    /// The base that the user chose for the checkout `dir` (FILES-93, FILES-100).
    pub fn tree_base_of(path: PathBuf) -> Msg {
        Msg::Tree(tree::Msg::BaseOf(path))
    }

    /// The moves that zendo made, for the state (FILES-87).
    pub fn tree_moves() -> Msg {
        Msg::Tree(tree::Msg::Moves)
    }

    /// Whether the tree was never filled, or has to fill again.
    pub fn tree_stale() -> Msg {
        Msg::Tree(tree::Msg::Stale)
    }

    /// The user fills the tree, as its open fills it: the repository, or outside a repository only
    /// the notes (FILES-25); the tree pane opens or closes (FILES-4). The parent does each: a step
    /// of a test with no key (decision D3 of #188).
    pub fn tree_fill() -> Msg {
        Msg::Tree(tree::Msg::Fill)
    }

    /// The message `Toggle` of the tree.
    pub fn tree_toggle() -> Msg {
        Msg::Tree(tree::Msg::Toggle)
    }

    /// The tree shows the view `view`, as a click on its letter or `o` shows it (FILES-73,
    /// FILES-76): the tree picks it, and the parent fills the tree and shows the row of the open
    /// document. A test sends it with no click (decision D3 of #188).
    pub fn tree_show_view(view: View) -> Msg {
        Msg::Tree(tree::Msg::ShowView(view))
    }

    /// A key in the name filter of the tree that the field did not take, with its action of
    /// `[list]` (FILES-11).
    pub fn tree_filter_key(key: FieldMsg, act: Option<ListAct>) -> Msg {
        match key {
            FieldMsg::Key { key, .. } => Msg::Tree(tree::Msg::Filter { key, act }),
            FieldMsg::Paste(text) => Msg::Field {
                at: FieldAt::Filter,
                msg: FieldMsg::Paste(text),
            },
        }
    }
}
