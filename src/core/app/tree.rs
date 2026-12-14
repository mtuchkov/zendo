//! The file tree: views, the structure, opening files, the name filter.
use super::*;
use crate::keys::TreeAct as TreeKey;

pub fn toggle_tree(app: &mut App, cmds: &mut Commands) {
    app.state.tree = !app.state.tree;
    crate::core::app::cmd::save_state(app, cmds);
    if app.state.tree {
        apply_tree_view(app, cmds);
        crate::core::app::info::scan_tree(app, cmds);
        crate::core::app::work::mark_tree(app, cmds);
        follow_open_file(app, cmds);
        app.focus = Focus::Tree;
    } else if app.focus == Focus::Tree {
        app.focus = Focus::Note;
    }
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

/// The time of the next scan of the open tree.
pub(crate) fn tree_stale_at(app: &App) -> Option<Instant> {
    app.docs
        .files()
        .tree_view()
        .stale
        .then_some(app.now.instant)
        .filter(|_| app.state.tree)
}

/// The base that the user chose for the checkout `dir` (FILES-93, FILES-100).
pub(crate) fn base_of(app: &mut App, cmds: &mut Commands, dir: PathBuf) -> Option<String> {
    tree(app, cmds, TreeMsg::BaseOf(dir))
        .into_iter()
        .find_map(|o| {
            if let TreeOut::BaseOf(base) = o {
                Some(base)
            } else {
                None
            }
        })
        .flatten()
}

/// The open tree was never filled, or has to fill again.
pub(crate) fn tree_stale(app: &mut App, cmds: &mut Commands) -> bool {
    app.state.tree
        && tree(app, cmds, TreeMsg::Stale)
            .iter()
            .any(|o| matches!(o, TreeOut::Stale))
}

/// Ask for `project-structure.toml` again.
pub fn load_structure(app: &mut App, cmds: &mut Commands) {
    cmds.push(Cmd::LoadStructure {
        root: app.cfg.root.clone(),
    });
}

fn toggle_tree_filter(app: &mut App, cmds: &mut Commands) {
    tree(app, cmds, TreeMsg::NextView(app.now.instant));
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
    let picked = tree(app, cmds, TreeMsg::Activate)
        .into_iter()
        .find_map(picked_of);
    open_picked(app, cmds, picked.unwrap_or(Picked::Nothing), focus_note);
}

/// `[→]` or `[←]` of a move: the tree selects the place that it leads to, and opens its file unless
/// it is deleted (FILES-86).
pub(crate) fn go_to(app: &mut App, cmds: &mut Commands, to: PathBuf) {
    if let Some(picked) = tree(app, cmds, TreeMsg::GoTo(to))
        .into_iter()
        .find_map(picked_of)
    {
        open_picked(app, cmds, picked, false);
    }
}

fn picked_of(out: TreeOut) -> Option<Picked> {
    if let TreeOut::Picked(p) = out {
        Some(p)
    } else {
        None
    }
}

/// What enter on a row gave: the file opens; the focus goes to the note pane with `focus_note`.
fn open_picked(app: &mut App, cmds: &mut Commands, picked: Picked, focus_note: bool) {
    match picked {
        Picked::Nothing => {}
        Picked::Deleted => {
            crate::core::app::info::flash(app, "deleted in the worktree: it does not open")
        }
        Picked::File(rel) => {
            // An open from the tree is a move of the history (HIST-2).
            let (from, path) = (crate::core::app::jumps::here(app), app.cfg.root.join(rel));
            crate::core::app::files::open_file(app, cmds, path.clone());
            crate::core::app::jumps::opened(app, cmds, from, &path, None);
            if focus_note {
                app.focus = Focus::Note;
            }
        }
    }
}

pub(crate) fn key_tree(app: &mut App, cmds: &mut Commands, act: Option<TreeKey>) {
    let Some(act) = act else { return };
    for out in tree(app, cmds, TreeMsg::Key(act)) {
        match out {
            TreeOut::Unused => unused_key(app, cmds, act),
            TreeOut::Act(file) => crate::core::app::worktree::tree_act(app, cmds, file),
            TreeOut::Attach(rel) => attach_tree_file(app, cmds, rel),
            // FILES-69: `n` writes a new note in the Notes view.
            TreeOut::NewNote => crate::core::app::float::open_float(app, cmds),
            // `tree_said` took the others.
            TreeOut::Changed
            | TreeOut::BaseSet { .. }
            | TreeOut::View(_)
            | TreeOut::Picked(_)
            | TreeOut::Filter(_)
            | TreeOut::Ask(_) => {}
            TreeOut::Recap { .. } | TreeOut::BaseOf(_) | TreeOut::Moves(_) | TreeOut::Stale => {}
        }
    }
}

/// A key of `[tree]` that the tree does not take: an action of the root.
fn unused_key(app: &mut App, cmds: &mut Commands, act: TreeKey) {
    match act {
        TreeKey::Close => toggle_tree(app, cmds),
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
    // The filter takes the keys of `[textbox]`; the files do the typing (TEXT-1).
    if let Some(changed) = crate::core::app::field_keys::field_action(
        app,
        cmds,
        &k,
        crate::core::docs::FieldAt::Filter,
    ) {
        if changed {
            tree(app, cmds, TreeMsg::FilterChanged);
        }
        return;
    }
    let act = app.keys.get::<crate::keys::ListAct>(&k);
    let done = tree(app, cmds, TreeMsg::Filter { key: k, act })
        .into_iter()
        .find_map(|o| {
            if let TreeOut::Filter(f) = o {
                Some(f)
            } else {
                None
            }
        });
    match done.unwrap_or(FilterKey::Done) {
        FilterKey::Done => {}
        FilterKey::Act(act) => crate::core::app::worktree::tree_act(app, cmds, act),
        FilterKey::Open(rel) => {
            let (from, path) = (crate::core::app::jumps::here(app), app.cfg.root.join(&rel));
            crate::core::app::files::open_file(app, cmds, path.clone());
            crate::core::app::jumps::opened(app, cmds, from, &path, None);
            tree(app, cmds, TreeMsg::Reveal(rel));
            app.focus = Focus::Note;
        }
    }
}

/// `[+]` or `[-]` in the head of the tree: open or close every folder (FILES-57).
pub fn fold_all(app: &mut App, cmds: &mut Commands, open: bool) {
    app.focus = Focus::Tree;
    crate::core::app::count::did_by_mouse(
        app,
        cmds,
        crate::keys::Pane::Tree,
        if open { "expand_all" } else { "collapse_all" },
    );
    tree(
        app,
        cmds,
        if open {
            TreeMsg::ExpandAll
        } else {
            TreeMsg::CollapseAll
        },
    );
}

/// A message of the file tree; the outs for the caller come back, and the root keeps the view and
/// draws a changed tree.
pub(crate) fn tree(app: &mut App, cmds: &mut Commands, msg: TreeMsg) -> Vec<TreeOut> {
    let outs =
        crate::core::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Tree(msg));
    let tree: Vec<TreeOut> = outs
        .into_iter()
        .filter_map(|o| {
            if let crate::core::docs::Out::Tree(t) = o {
                Some(t)
            } else {
                None
            }
        })
        .collect();
    tree.iter().for_each(|o| tree_said(app, cmds, o));
    tree
}

/// What the tree tells the root: the state keeps its view; a changed tree is drawn again.
pub(crate) fn tree_said(app: &mut App, cmds: &mut Commands, out: &TreeOut) {
    match out {
        TreeOut::View(name) => {
            crate::core::app::base_pick::disarm(app);
            app.state.tree_view = (*name).to_string();
            crate::core::app::cmd::save_state(app, cmds);
        }
        TreeOut::Changed => crate::core::app::work::mark_tree(app, cmds),
        // The caller reads them (`tree`).
        TreeOut::Picked(_)
        | TreeOut::Unused
        | TreeOut::Filter(_)
        | TreeOut::BaseSet { .. }
        | TreeOut::Act(_)
        | TreeOut::Attach(_)
        | TreeOut::NewNote => {}
        TreeOut::Recap { .. } | TreeOut::BaseOf(_) | TreeOut::Moves(_) | TreeOut::Stale => {}
        // The docs group gives a scan as a command (`Out::Cmd`).
        TreeOut::Ask(_) => {}
    }
}

/// `a` in the tree: the file goes to the chat as an attachment; the focus stays in the tree.
fn attach_tree_file(app: &mut App, cmds: &mut Commands, rel: Option<PathBuf>) {
    let Some(rel) = rel else {
        return crate::core::app::info::flash(app, "select a file first");
    };
    crate::core::app::chat::attach(app, cmds, Attachment::of(app.cfg.root.join(rel)));
    let back = app.focus;
    crate::core::app::chat::open_panel(app, cmds);
    if app.agent.view().shown() {
        app.focus = back;
    }
}
