//! The root side of the file tree, a component of the docs group (`core::tree`): its keys, the
//! files that it opens, the view that the state keeps, and the questions of the other modules of
//! the root, which name no message of the tree.
use super::*;
use crate::core::tree::{Msg as TreeMsg, Out as TreeOut};
use crate::keys::TreeAct as TreeKey;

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
    tree(app, cmds, TreeMsg::FollowAgain);
    if app.state.tree {
        tree(app, cmds, TreeMsg::FollowCurrent);
    }
}

/// The saved tree view, else the structure when the repo has one, else docs.
pub fn apply_tree_view(app: &mut App, cmds: &mut Commands) {
    let (saved, all) = (app.state.tree_view.clone(), app.state.tree_all);
    tree(app, cmds, TreeMsg::ApplyView { saved, all });
}

/// The subscription of the open tree: the scan that its source does again (SUB-3).
pub(crate) fn tree_sub(app: &App) -> Option<crate::core::app::Sub> {
    app.docs
        .tree_view()
        .watched
        .filter(|_| app.state.tree)
        .cloned()
        .map(crate::core::app::Sub::Tree)
}

/// The folder whose changes the worktree changed view lists, while it shows: its name is a button
/// (FILES-91).
pub(crate) fn changes_shown(app: &App) -> Option<PathBuf> {
    app.docs.tree_view().changes_shown
}

/// `N`: the Notes view (FILES-69).
pub(crate) fn show_notes(app: &mut App, cmds: &mut Commands) {
    show_tree_view(app, cmds, crate::docs::tree::View::Notes);
}

/// The time of the next scan of the open tree.
pub(crate) fn tree_stale_at(app: &App) -> Option<Instant> {
    app.docs
        .tree_view()
        .stale
        .then_some(app.now.instant)
        .filter(|_| app.state.tree)
}

/// The base that the user chose for the checkout `dir` (FILES-93, FILES-100).
pub(crate) fn base_of(app: &mut App, cmds: &mut Commands, dir: PathBuf) -> Option<String> {
    let Some(TreeOut::BaseOf(base)) = answer(app, cmds, TreeMsg::BaseOf(dir)) else {
        return None;
    };
    base
}

/// The open tree was never filled, or has to fill again.
pub(crate) fn tree_stale(app: &mut App, cmds: &mut Commands) -> bool {
    app.state.tree && matches!(answer(app, cmds, TreeMsg::Stale), Some(TreeOut::Stale))
}

/// The moves that zendo made, for the state (FILES-87).
pub(crate) fn moves(app: &mut App, cmds: &mut Commands) -> Vec<(PathBuf, PathBuf)> {
    let Some(TreeOut::Moves(moves)) = answer(app, cmds, TreeMsg::Moves) else {
        return Vec::new();
    };
    moves
}

/// The user chose the base `name` of the checkout `dir`: whether it changed, and then whether it is
/// the base of the worktree that the worktree views list (FILES-93).
pub(crate) fn set_base(
    app: &mut App,
    cmds: &mut Commands,
    dir: PathBuf,
    name: String,
) -> Option<bool> {
    let Some(TreeOut::BaseSet { worktree }) = answer(app, cmds, TreeMsg::SetBase { dir, name })
    else {
        return None;
    };
    Some(worktree)
}

/// The read of the changes of the worktree that a worktree view lists, against its base, for its
/// recap (FILES-29, FILES-100).
pub(crate) fn recap_ask(app: &mut App, cmds: &mut Commands) -> Option<Cmd> {
    let Some(TreeOut::Recap { wt, base, name }) = answer(app, cmds, TreeMsg::Recap) else {
        return None;
    };
    Some(Cmd::WorktreeDiff {
        root: app.cfg.root.clone(),
        wt,
        base,
        name,
    })
}

/// Ask for `project-structure.toml` again.
pub fn load_structure(app: &mut App, cmds: &mut Commands) {
    let root = app.cfg.root.clone();
    tree(app, cmds, TreeMsg::LoadStructure(root));
}

/// Scan the repository `root`, with the notes outside it and the worktree of the session; `main`:
/// the session works in the main checkout (FILES-25, FILES-32, SESSIONS-23). The rows of the Notes
/// view group the notes by their age today (FILES-69).
pub(crate) fn scan(
    app: &mut App,
    cmds: &mut Commands,
    root: PathBuf,
    notes: Option<PathBuf>,
    worktree: Option<PathBuf>,
    main: bool,
) {
    let scan = TreeMsg::Scan {
        root,
        notes,
        worktree,
        main,
    };
    tree(app, cmds, scan);
    let notes = crate::core::docs::Msg::Files(FilesMsg::NotesView);
    crate::core::app::files_apply::docs_msg(app, cmds, notes);
}

/// Outside a repository: scan the notes folder `under` of `root` alone.
pub(crate) fn scan_in(app: &mut App, cmds: &mut Commands, root: PathBuf, under: PathBuf) {
    tree(app, cmds, TreeMsg::ScanIn { root, under });
}

/// The messages of the other modules of the root: the end of a message, after which the tree makes
/// its rows once for each change (BUDGET-1); the open document shows when it changed (FILES-58);
/// the row of a file shows; the name filter closes, its text changed, `[.*]`; a click on a row and
/// a turn of the wheel (FILES-88); the moves that zendo made before this run (FILES-87).
pub(crate) fn settle(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, TreeMsg::Settle);
}

pub(crate) fn follow_current(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, TreeMsg::FollowCurrent);
}

pub(crate) fn reveal(app: &mut App, cmds: &mut Commands, rel: PathBuf) {
    tree(app, cmds, TreeMsg::Reveal(rel));
}

pub(crate) fn close_filter(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, TreeMsg::CloseFilter);
}

pub(crate) fn filter_changed(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, TreeMsg::FilterChanged);
}

pub(crate) fn filter_regex(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, TreeMsg::FilterRegex);
}

pub(crate) fn select_row(app: &mut App, cmds: &mut Commands, i: usize) {
    tree(app, cmds, TreeMsg::SelectRow(i));
}

pub(crate) fn scroll(app: &mut App, cmds: &mut Commands, up: bool, n: usize) {
    tree(app, cmds, TreeMsg::Scroll { up, n });
}

pub(crate) fn own_moves(app: &mut App, cmds: &mut Commands, moves: Vec<(PathBuf, PathBuf)>) {
    tree(app, cmds, TreeMsg::OwnMoves(moves));
}

/// What the library did goes to the tree: a move that the runtime did pairs its two places in the
/// worktree changed view (FILES-87), and a new folder shows in the text view (FILES-17).
pub(crate) fn moved_here(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    let files = app.docs.files();
    if let (Some(old), Some(new)) = (files.in_root(old), files.in_root(target)) {
        tree(app, cmds, TreeMsg::MovedHere { old, new });
    }
}

pub(crate) fn folder_made(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, TreeMsg::FolderMade);
}

/// The screen shows `rows` rows of the tree in a view of `height` rows: the selection stays in
/// them (FILES-90). A fit tells nothing.
pub(crate) fn fit(app: &mut App, rows: usize, height: usize) {
    let fit = crate::core::docs::Msg::Tree(TreeMsg::Fit { rows, height }, app.now.instant);
    let said = app.docs.update(fit);
    debug_assert!(said.is_empty(), "a fit tells nothing: {said:?}");
}

fn toggle_tree_filter(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, TreeMsg::NextView);
    crate::core::app::info::scan_tree(app, cmds);
    tree(app, cmds, TreeMsg::RevealCurrent);
}

/// A click on a letter of the view strip or a name of its hint; `o` (FILES-73, FILES-76).
pub fn show_tree_view(app: &mut App, cmds: &mut Commands, view: crate::docs::tree::View) {
    tree(app, cmds, TreeMsg::PickView(view));
    crate::core::app::info::scan_tree(app, cmds);
    tree(app, cmds, TreeMsg::RevealCurrent);
    tree(app, cmds, TreeMsg::FirstViewRow);
}

/// Enter on a tree row: open the file, or open / close the folder.
pub fn tree_activate(app: &mut App, cmds: &mut Commands, focus_note: bool) {
    let sent = Sent {
        key: None,
        focus_note,
    };
    send(app, cmds, TreeMsg::Activate, sent);
}

/// `[→]` or `[←]` of a move: the tree selects the place that it leads to, and opens its file unless
/// it is deleted (FILES-86).
pub(crate) fn go_to(app: &mut App, cmds: &mut Commands, to: PathBuf) {
    tree(app, cmds, TreeMsg::GoTo(to));
}

pub(crate) fn key_tree(app: &mut App, cmds: &mut Commands, act: Option<TreeKey>) {
    let Some(act) = act else { return };
    let sent = Sent {
        key: Some(act),
        focus_note: false,
    };
    send(app, cmds, TreeMsg::Key(act), sent);
}

/// A key of `[tree]` that the tree does not take: an action of the root.
fn unused_key(app: &mut App, cmds: &mut Commands, act: TreeKey) {
    match act {
        TreeKey::Close => crate::core::app::modes::toggle_tree(app, cmds),
        TreeKey::Open => tree_activate(app, cmds, true),
        TreeKey::Preview => tree_activate(app, cmds, false),
        TreeKey::View => toggle_tree_filter(app, cmds),
        TreeKey::Notes => crate::core::app::modes::open_notes(app, cmds),
        TreeKey::NewFile => {
            crate::core::app::worktree::tree_act(app, cmds, TreeAct::New { folder: false })
        }
        TreeKey::NewFolder => {
            crate::core::app::worktree::tree_act(app, cmds, TreeAct::New { folder: true })
        }
        TreeKey::Delta => crate::core::app::work::toggle_delta(app, cmds),
        TreeKey::Chat => crate::core::app::chat::toggle_chat(app, cmds),
        _ => {}
    }
}

/// Typing in the file name filter of the tree.
pub(crate) fn key_tree_find(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    // The filter takes the keys of `[textbox]`; the tree does the typing (TEXT-1).
    let filter = crate::core::docs::FieldAt::Filter;
    if let Some(changed) = crate::core::app::field_keys::field_action(app, cmds, &k, filter) {
        if changed {
            tree(app, cmds, TreeMsg::FilterChanged);
        }
        return;
    }
    let act = app.keys.get::<crate::keys::ListAct>(&k);
    tree(app, cmds, TreeMsg::Filter { key: k, act });
}

/// `[+]` or `[-]` in the head of the tree: open or close every folder (FILES-57).
pub fn fold_all(app: &mut App, cmds: &mut Commands, open: bool) {
    app.focus = Focus::Tree;
    let (what, fold) = match open {
        true => ("expand_all", TreeMsg::ExpandAll),
        false => ("collapse_all", TreeMsg::CollapseAll),
    };
    crate::core::app::count::did_by_mouse(app, cmds, crate::keys::Pane::Tree, what);
    tree(app, cmds, fold);
}

/// A message of the file tree, at the time of the step: the root does what the tree tells, and the
/// answers to a question come back.
pub(crate) fn tree(app: &mut App, cmds: &mut Commands, msg: TreeMsg) -> Vec<TreeOut> {
    send(app, cmds, msg, Sent::default())
}

/// The answer of the tree to the question `msg`.
fn answer(app: &mut App, cmds: &mut Commands, msg: TreeMsg) -> Option<TreeOut> {
    tree(app, cmds, msg).into_iter().next()
}

fn send(app: &mut App, cmds: &mut Commands, msg: TreeMsg, sent: Sent) -> Vec<TreeOut> {
    let mut answers = Vec::new();
    for out in app
        .docs
        .update(crate::core::docs::Msg::Tree(msg, app.now.instant))
    {
        match out {
            crate::core::docs::Out::Tree(out) => answers.extend(said(app, cmds, out, sent)),
            // A scan or the read of the structure, and what the library says of the structure.
            out => crate::core::app::files_apply::docs_said(app, cmds, out),
        }
    }
    answers
}

/// What the tree tells with a message that the docs group gave it, as the news of the runtime.
pub(crate) fn told(app: &mut App, cmds: &mut Commands, out: TreeOut) {
    let answer = said(app, cmds, out, Sent::default());
    debug_assert!(answer.is_none(), "an answer goes to its sender: {answer:?}");
}

/// What the tree tells the root, each once (COMP-3): the state keeps its view, a changed tree is
/// drawn again, a file opens, a key that the tree did not take does what the root does with it;
/// the answer to a question goes back to its sender.
fn said(app: &mut App, cmds: &mut Commands, out: TreeOut, sent: Sent) -> Option<TreeOut> {
    match out {
        TreeOut::View(name) => {
            crate::core::app::base_pick::disarm(app);
            app.state.tree_view = name.to_string();
            crate::core::app::cmd::save_state(app, cmds);
        }
        TreeOut::Changed => crate::core::app::work::mark_tree(app, cmds),
        // The tree has the structure that the runtime read: the view of the state, and a new scan.
        TreeOut::Structured => {
            apply_tree_view(app, cmds);
            tree(app, cmds, TreeMsg::ScanAgain);
        }
        TreeOut::Unused => sent
            .key
            .into_iter()
            .for_each(|key| unused_key(app, cmds, key)),
        TreeOut::File { rel, what } => {
            crate::core::app::worktree::tree_act(app, cmds, TreeAct::File(rel, what))
        }
        TreeOut::Attach(rel) => crate::core::app::chat::attach_tree_file(app, cmds, rel),
        // FILES-69: `n` writes a new note in the Notes view.
        TreeOut::NewNote => crate::core::app::float::open_float(app, cmds),
        TreeOut::Open(rel) => open_file(app, cmds, rel, sent.focus_note),
        TreeOut::Deleted => {
            crate::core::app::info::flash(app, "deleted in the worktree: it does not open")
        }
        TreeOut::FilterOpen(rel) => {
            open_file(app, cmds, rel.clone(), true);
            tree(app, cmds, TreeMsg::Reveal(rel));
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
    let (from, path) = (crate::core::app::jumps::here(app), app.cfg.root.join(rel));
    crate::core::app::files::open_file(app, cmds, path.clone());
    crate::core::app::jumps::opened(app, cmds, from, &path, None);
    if focus_note {
        app.focus = Focus::Note;
    }
}
