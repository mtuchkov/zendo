//! The root side of the file tree, a component of the docs group (`core::docs::tree`): its keys,
//! the files that it opens, the view that the state keeps, and the questions of the other modules
//! of the root, which name no message of the tree.
use super::{App, Commands, Focus, Instant, KeyEvent, Path, PathBuf};
use crate::core::app::{
    base_pick, chat, cmd, count, field_keys, files, files_apply, float, info, jumps, library,
    modes, work, worktree,
};
use crate::core::docs::FieldAt;
use crate::core::docs::tree::{Msg as TreeMsg, Out as TreeOut};
use crate::core::shared::tree as docs_tree;
use crate::core::{app, docs};
use crate::keys::{ListAct, Pane, TreeAct as TreeKey};

/// What the sender of a message of the tree gives the router: the key that the tree did not take,
/// and whether the file that opens takes the focus of the note pane.
#[derive(Clone, Copy, Default)]
struct Sent {
    key: Option<TreeKey>,
    focus_note: bool,
}

/// While the tree shows, it shows the open document now, also when it did not change: the
/// pane opens, the session changes, a file opens (FILES-58). Each draw follows other changes.
pub fn follow_open_file(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, docs::Msg::tree_follow_again());
    if app.state.tree {
        tree(app, cmds, docs::Msg::tree_follow_current());
    }
}

/// The saved tree view, else the structure when the repo has one, else docs.
pub fn apply_tree_view(app: &mut App, cmds: &mut Commands) {
    let (saved, all) = (app.state.tree_view.clone(), app.state.tree_all);
    tree(app, cmds, docs::Msg::tree_apply_view(saved, all));
}

/// The subscription of the open tree: the scan that its source does again (SUB-3).
pub(in crate::core) fn tree_sub(app: &App) -> Option<app::Sub> {
    app.docs
        .tree_view()
        .watched
        .filter(|_| app.state.tree)
        .cloned()
        .map(app::Sub::Tree)
}

/// The folder whose changes the worktree changed view lists, while it shows: its name is a button
/// (FILES-91).
pub(in crate::core) fn changes_shown(app: &App) -> Option<PathBuf> {
    app.docs.tree_view().changes_shown
}

/// `N`: the Notes view (FILES-69).
pub(in crate::core) fn show_notes(app: &mut App, cmds: &mut Commands) {
    show_tree_view(app, cmds, docs_tree::View::Notes);
}

/// The time of the next scan of the open tree.
pub(in crate::core) fn tree_stale_at(app: &App) -> Option<Instant> {
    app.docs
        .tree_view()
        .stale
        .then_some(app.now.instant)
        .filter(|_| app.state.tree)
}

/// The base that the user chose for the checkout `dir` (FILES-93, FILES-100).
pub(in crate::core) fn base_of(app: &mut App, cmds: &mut Commands, dir: PathBuf) -> Option<String> {
    let Some(TreeOut::BaseOf(base)) = answer(app, cmds, docs::Msg::tree_base_of(dir)) else {
        return None;
    };
    base
}

/// The open tree was never filled, or has to fill again.
pub(in crate::core) fn tree_stale(app: &mut App, cmds: &mut Commands) -> bool {
    app.state.tree
        && matches!(
            answer(app, cmds, docs::Msg::tree_stale()),
            Some(TreeOut::Stale)
        )
}

/// The moves that zendo made, for the state (FILES-87).
pub(in crate::core) fn moves(app: &mut App, cmds: &mut Commands) -> Vec<(PathBuf, PathBuf)> {
    let Some(TreeOut::Moves(moves)) = answer(app, cmds, docs::Msg::tree_moves()) else {
        return Vec::new();
    };
    moves
}

/// The user chose the base `name` of the checkout `dir`: whether it changed, and then whether it is
/// the base of the worktree that the worktree views list (FILES-93).
pub(in crate::core) fn set_base(
    app: &mut App,
    cmds: &mut Commands,
    dir: PathBuf,
    name: String,
) -> Option<bool> {
    let Some(TreeOut::BaseSet { worktree }) =
        answer(app, cmds, docs::Msg::tree_set_base(dir, name))
    else {
        return None;
    };
    Some(worktree)
}

/// The read of the changes of the worktree that a worktree view lists, against its base, for its
/// recap (FILES-29, FILES-100).
pub(in crate::core) fn recap_ask(
    app: &mut App,
    cmds: &mut Commands,
) -> Option<(PathBuf, Option<String>, String)> {
    let Some(TreeOut::Recap { wt, base, name }) = answer(app, cmds, docs::Msg::tree_recap()) else {
        return None;
    };
    Some((wt, base, name))
}

/// Ask for `project-structure.toml` again.
pub fn load_structure(app: &mut App, cmds: &mut Commands) {
    let root = app.cfg.root.clone();
    tree(app, cmds, docs::Msg::tree_load_structure(root));
}

/// Scan the repository `root`, with the notes outside it and the worktree of the session; `main`:
/// the session works in the main checkout (FILES-25, FILES-32, SESSIONS-23). The rows of the Notes
/// view group the notes by their age today (FILES-69).
pub(in crate::core) fn scan(
    app: &mut App,
    cmds: &mut Commands,
    root: PathBuf,
    notes: Option<PathBuf>,
    worktree: Option<PathBuf>,
    main: bool,
) {
    let scan = docs::Msg::tree_scan(root, notes, worktree, main);
    tree(app, cmds, scan);
    library::notes_view(app, cmds);
}

/// Outside a repository: scan the notes folder `under` of `root` alone.
pub(in crate::core) fn scan_in(app: &mut App, cmds: &mut Commands, root: PathBuf, under: PathBuf) {
    tree(app, cmds, docs::Msg::tree_scan_in(root, under));
}

/// The messages of the other modules of the root: the end of a message, after which the tree makes
/// its rows once for each change (BUDGET-1); the open document shows when it changed (FILES-58);
/// the row of a file shows; the name filter closes, its text changed, `[.*]`; a click on a row and
/// a turn of the wheel (FILES-88); the moves that zendo made before this run (FILES-87).
pub(in crate::core) fn settle(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, docs::Msg::tree_settle());
}

pub(in crate::core) fn follow_current(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, docs::Msg::tree_follow_current());
}

pub(in crate::core) fn reveal(app: &mut App, cmds: &mut Commands, rel: PathBuf) {
    tree(app, cmds, docs::Msg::tree_reveal(rel));
}

pub(in crate::core) fn close_filter(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, docs::Msg::tree_close_filter());
}

pub(in crate::core) fn filter_changed(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, docs::Msg::tree_filter_changed());
}

pub(in crate::core) fn filter_regex(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, docs::Msg::tree_filter_regex());
}

pub(in crate::core) fn select_row(app: &mut App, cmds: &mut Commands, i: usize) {
    tree(app, cmds, docs::Msg::tree_select_row(i));
}

pub(in crate::core) fn scroll(app: &mut App, cmds: &mut Commands, up: bool, n: usize) {
    tree(app, cmds, docs::Msg::tree_scroll(up, n));
}

pub(in crate::core) fn own_moves(
    app: &mut App,
    cmds: &mut Commands,
    moves: Vec<(PathBuf, PathBuf)>,
) {
    tree(app, cmds, docs::Msg::tree_own_moves(moves));
}

/// What the library did goes to the tree: a move that the runtime did pairs its two places in the
/// worktree changed view (FILES-87), and a new folder shows in the text view (FILES-17).
pub(in crate::core) fn moved_here(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    if let (Some(old), Some(new)) = (app.docs.in_root(old), app.docs.in_root(target)) {
        tree(app, cmds, docs::Msg::tree_moved_here(old, new));
    }
}

pub(in crate::core) fn folder_made(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, docs::Msg::tree_folder_made());
}

/// The screen shows `rows` rows of the tree in a view of `height` rows: the selection stays in
/// them (FILES-90). A fit tells nothing.
pub(in crate::core) fn fit(app: &mut App, rows: usize, height: usize) {
    let fit = docs::Msg::tree_fit(rows, height);
    let said = app.docs.update(fit, app.now);
    debug_assert!(said.is_empty(), "a fit tells nothing: {said:?}");
}

fn toggle_tree_filter(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, docs::Msg::tree_next_view());
    info::scan_tree(app, cmds);
    tree(app, cmds, docs::Msg::tree_reveal_current());
}

/// A click on a letter of the view strip or a name of its hint; `o` (FILES-73, FILES-76).
pub fn show_tree_view(app: &mut App, cmds: &mut Commands, view: docs_tree::View) {
    tree(app, cmds, docs::Msg::tree_show_view(view));
}

/// Enter on a tree row: open the file, or open / close the folder.
pub fn tree_activate(app: &mut App, cmds: &mut Commands, focus_note: bool) {
    let sent = Sent {
        key: None,
        focus_note,
    };
    send(app, cmds, docs::Msg::tree_activate(), sent);
}

/// `[→]` or `[←]` of a move: the tree selects the place that it leads to, and opens its file unless
/// it is deleted (FILES-86).
pub(in crate::core) fn go_to(app: &mut App, cmds: &mut Commands, to: PathBuf) {
    tree(app, cmds, docs::Msg::tree_go_to(to));
}

pub(in crate::core) fn key_tree(app: &mut App, cmds: &mut Commands, act: Option<TreeKey>) {
    let Some(act) = act else { return };
    let sent = Sent {
        key: Some(act),
        focus_note: false,
    };
    send(app, cmds, docs::Msg::tree_key(act), sent);
}

/// A key of `[tree]` that the tree does not take: an action of the root.
fn unused_key(app: &mut App, cmds: &mut Commands, act: TreeKey) {
    match act {
        TreeKey::Close => modes::toggle_tree(app, cmds),
        TreeKey::Open => tree_activate(app, cmds, true),
        TreeKey::Preview => tree_activate(app, cmds, false),
        TreeKey::View => toggle_tree_filter(app, cmds),
        TreeKey::Notes => modes::open_notes(app, cmds),
        TreeKey::NewFile => worktree::new_file(app, cmds, false),
        TreeKey::NewFolder => worktree::new_file(app, cmds, true),
        TreeKey::Delta => work::toggle_delta(app, cmds),
        TreeKey::Chat => chat::toggle_chat(app, cmds),
        _ => {}
    }
}

/// Typing in the file name filter of the tree.
pub(in crate::core) fn key_tree_find(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    // The filter takes the keys of `[textbox]`; the tree does the typing (TEXT-1).
    let filter = FieldAt::Filter;
    if let Some(changed) = field_keys::field_action(app, cmds, &k, filter) {
        if changed {
            tree(app, cmds, docs::Msg::tree_filter_changed());
        }
        return;
    }
    let act = app.keys.get::<ListAct>(&k);
    tree(app, cmds, docs::Msg::Tree(TreeMsg::Filter { key: k, act }));
}

/// `[+]` or `[-]` in the head of the tree: open or close every folder (FILES-57).
pub fn fold_all(app: &mut App, cmds: &mut Commands, open: bool) {
    app.focus = Focus::Tree;
    let (what, fold) = match open {
        true => ("expand_all", docs::Msg::tree_expand_all()),
        false => ("collapse_all", docs::Msg::tree_collapse_all()),
    };
    count::did_by_mouse(app, cmds, Pane::Tree, what);
    tree(app, cmds, fold);
}

/// A message of the file tree, at the time of the step: the root does what the tree tells, and the
/// answers to a question come back.
pub(in crate::core) fn tree(app: &mut App, cmds: &mut Commands, msg: docs::Msg) -> Vec<TreeOut> {
    send(app, cmds, msg, Sent::default())
}

/// The answer of the tree to the question `msg`.
fn answer(app: &mut App, cmds: &mut Commands, msg: docs::Msg) -> Option<TreeOut> {
    tree(app, cmds, msg).into_iter().next()
}

fn send(app: &mut App, cmds: &mut Commands, msg: docs::Msg, sent: Sent) -> Vec<TreeOut> {
    let mut answers = Vec::new();
    for out in app.docs.update(msg, app.now) {
        match out {
            docs::Out::Tree(out) => answers.extend(said(app, cmds, out, sent)),
            // A scan or the read of the structure, and what the library says of the structure.
            out => files_apply::docs_said(app, cmds, out),
        }
    }
    answers
}

/// What the tree tells with a message that the docs group gave it, as the news of the runtime.
pub(in crate::core) fn told(app: &mut App, cmds: &mut Commands, out: TreeOut) {
    let answer = said(app, cmds, out, Sent::default());
    debug_assert!(answer.is_none(), "an answer goes to its sender: {answer:?}");
}

/// What the tree tells the root, each once (COMP-3): the state keeps its view, a changed tree is
/// drawn again, a file opens, a key that the tree did not take does what the root does with it;
/// the answer to a question goes back to its sender.
fn said(app: &mut App, cmds: &mut Commands, out: TreeOut, sent: Sent) -> Option<TreeOut> {
    match out {
        TreeOut::View(name) => {
            base_pick::disarm(app);
            app.state.tree_view = name.to_string();
            cmd::save_state(app, cmds);
        }
        TreeOut::Changed => work::mark_tree(app, cmds),
        // The tree has the structure that the runtime read: the view of the state, and a new scan.
        TreeOut::Structured => {
            apply_tree_view(app, cmds);
            tree(app, cmds, docs::Msg::tree_scan_again());
        }
        TreeOut::Unused => sent
            .key
            .into_iter()
            .for_each(|key| unused_key(app, cmds, key)),
        TreeOut::File { rel, what } => worktree::file_act(app, cmds, rel, what),
        TreeOut::Attach(rel) => chat::attach_tree_file(app, cmds, rel),
        // FILES-69: `n` writes a new note in the Notes view.
        TreeOut::NewNote => float::open_float(app, cmds),
        TreeOut::Open(rel) => open_file(app, cmds, rel, sent.focus_note),
        TreeOut::Deleted => info::flash(app, "deleted in the worktree: it does not open"),
        TreeOut::Fill => info::scan_tree(app, cmds),
        TreeOut::Toggle => modes::toggle_tree(app, cmds),
        TreeOut::Shown => {
            info::scan_tree(app, cmds);
            tree(app, cmds, docs::Msg::tree_reveal_current());
            tree(app, cmds, docs::Msg::tree_first_view_row());
        }
        TreeOut::FilterOpen(rel) => {
            open_file(app, cmds, rel.clone(), true);
            tree(app, cmds, docs::Msg::tree_reveal(rel));
        }
        answer @ (TreeOut::BaseSet { .. }
        | TreeOut::Recap { .. }
        | TreeOut::BaseOf(_)
        | TreeOut::Moves(_)
        | TreeOut::Stale) => return Some(answer),
        // The docs group gives a command as its own (`Out::Do`), what a key did in the filter as
        // the words of a field, and the structure to the library.
        TreeOut::Do(_) | TreeOut::Typed(_) | TreeOut::Structure(_) => {}
    }
    None
}

/// The file `rel` of the tree opens; with `focus_note`, the note pane takes the focus. An open
/// from the tree is a move of the history (HIST-2).
fn open_file(app: &mut App, cmds: &mut Commands, rel: PathBuf, focus_note: bool) {
    let (from, path) = (jumps::here(app), app.cfg.root.join(rel));
    files::open_file(app, cmds, path.clone());
    jumps::opened(app, cmds, from, &path, None);
    if focus_note {
        app.focus = Focus::Note;
    }
}
