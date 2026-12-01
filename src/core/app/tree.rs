//! The file tree: views, the structure, opening files, the name filter.
use super::*;
use crate::keys::TreeAct as TreeKey;

pub fn toggle_tree(app: &mut App) {
    app.state.tree = !app.state.tree;
    crate::app::cmd::save_state(app);
    if app.state.tree {
        apply_tree_view(app);
        crate::app::info::scan_tree(app);
        crate::agent::work::mark_tree(app);
        follow_open_file(app);
        app.focus = Focus::Tree;
    } else if app.focus == Focus::Tree {
        app.focus = Focus::Note;
    }
}

/// While the tree shows, it shows the open document now, also when it did not change: the
/// pane opens, the session changes, a file opens (FILES-58). Each draw follows other changes.
pub fn follow_open_file(app: &mut App) {
    tree(app, TreeMsg::FollowAgain);
    if app.state.tree {
        tree(app, TreeMsg::FollowCurrent);
    }
}

/// The saved tree view, else the structure when the repo has one, else docs.
pub fn apply_tree_view(app: &mut App) {
    let (saved, all) = (app.state.tree_view.clone(), app.state.tree_all);
    tree(app, TreeMsg::ApplyView { saved, all });
}

/// The time of the next scan of the open tree.
pub(crate) fn tree_stale_at(app: &App) -> Option<Instant> {
    app.docs.files.tree_stale_at(app.now.instant).filter(|_| app.state.tree)
}

/// Ask for `project-structure.toml` again.
pub fn load_structure(app: &mut App) {
    app.out.push(Cmd::LoadStructure { root: app.cfg.root.clone() });
}

pub fn toggle_tree_filter(app: &mut App) {
    tree(app, TreeMsg::NextView(app.now.instant));
    crate::app::info::scan_tree(app);
    tree(app, TreeMsg::RevealCurrent);
}

/// A click on a letter of the view strip or a name of its hint; `o` (FILES-73, FILES-76).
pub fn show_tree_view(app: &mut App, view: crate::docs::tree::View) {
    tree(app, TreeMsg::PickView(view));
    crate::app::info::scan_tree(app);
    tree(app, TreeMsg::RevealCurrent);
    tree(app, TreeMsg::FirstViewRow);
}

/// Enter on a tree row: open the file, or open / close the folder.
pub fn tree_activate(app: &mut App, focus_note: bool) {
    let picked = tree(app, TreeMsg::Activate).into_iter().find_map(|o| if let TreeOut::Picked(p) = o { Some(p) } else { None });
    match picked.unwrap_or(Picked::Nothing) {
        Picked::Nothing => {}
        Picked::Deleted => crate::app::info::flash(app, "deleted in the worktree: it does not open"),
        Picked::File(rel) => {
            crate::app::files::open_file(app, app.cfg.root.join(rel));
            if focus_note {
                app.focus = Focus::Note;
            }
        }
    }
}

pub(crate) fn key_tree(app: &mut App, act: Option<TreeKey>) {
    let Some(act) = act.filter(|a| tree(app, TreeMsg::Key(*a)).iter().any(|o| matches!(o, TreeOut::Unused))) else { return };
    let file = |a: &App, what| TreeAct::File(a.docs.files.tree_file(), what);
    match act {
        TreeKey::Close => toggle_tree(app),
        TreeKey::Open => tree_activate(app, true),
        TreeKey::Preview => tree_activate(app, false),
        TreeKey::View => toggle_tree_filter(app),
        TreeKey::Notes => crate::app::modes::open_notes(app),
        TreeKey::Delete => crate::app::worktree::tree_act(app, file(app, 'd')),
        TreeKey::Rename => crate::app::worktree::tree_act(app, file(app, 'r')),
        TreeKey::Move => crate::app::worktree::tree_act(app, file(app, 'm')),
        TreeKey::NewFile => crate::app::worktree::tree_act(app, TreeAct::New { folder: false }),
        TreeKey::NewFolder => crate::app::worktree::tree_act(app, TreeAct::New { folder: true }),
        TreeKey::AddToChat => attach_tree_file(app),
        // FILES-69: `n` writes a new note in the Notes view.
        TreeKey::NewNote if app.docs.files.tree().view == crate::docs::tree::View::Notes => crate::app::float::open_float(app),
        TreeKey::Delta => crate::agent::work::toggle_delta(app),
        TreeKey::Chat => crate::app::chat::toggle_chat(app),
        _ => {}
    }
}

/// Typing in the file name filter of the tree.
pub(crate) fn key_tree_find(app: &mut App, k: KeyEvent) {
    // The filter takes the keys of `[textbox]`; the files do the typing (TEXT-1).
    if let Some(changed) = crate::app::field_keys::field_action(app, &k, crate::core::docs::FieldAt::Filter) {
        if changed {
            tree(app, TreeMsg::FilterChanged);
        }
        return;
    }
    let act = app.keys.get::<crate::keys::ListAct>(&k);
    let done = tree(app, TreeMsg::Filter { key: k, act }).into_iter().find_map(|o| if let TreeOut::Filter(f) = o { Some(f) } else { None });
    match done.unwrap_or(FilterKey::Done) {
        FilterKey::Done => {}
        FilterKey::Act(act) => crate::app::worktree::tree_act(app, act),
        FilterKey::Open(rel) => {
            crate::app::files::open_file(app, app.cfg.root.join(&rel));
            tree(app, TreeMsg::Reveal(rel));
            app.focus = Focus::Note;
        }
    }
}

/// `[+]` or `[-]` in the head of the tree: open or close every folder (FILES-57).
pub fn fold_all(app: &mut App, open: bool) {
    app.focus = Focus::Tree;
    crate::app::count::did_by_mouse(app, crate::keys::Pane::Tree, if open { "expand_all" } else { "collapse_all" });
    tree(app, if open { TreeMsg::ExpandAll } else { TreeMsg::CollapseAll });
}

/// A message of the file tree; the outs for the caller come back, and the root keeps the view and
/// draws a changed tree.
pub(crate) fn tree(app: &mut App, msg: TreeMsg) -> Vec<TreeOut> {
    let outs = app.docs.update(crate::core::docs::Msg::Tree(msg));
    let tree: Vec<TreeOut> = outs.into_iter().filter_map(|o| if let crate::core::docs::Out::Tree(t) = o { Some(t) } else { None }).collect();
    tree.iter().for_each(|o| tree_said(app, o));
    tree
}

/// What the tree tells the root: the state keeps its view; a changed tree is drawn again.
pub(crate) fn tree_said(app: &mut App, out: &TreeOut) {
    match out {
        TreeOut::View(name) => {
            app.state.tree_view = (*name).to_string();
            crate::app::cmd::save_state(app);
        }
        TreeOut::Changed => crate::agent::work::mark_tree(app),
        // The caller reads them (`tree`).
        TreeOut::Picked(_) | TreeOut::Unused | TreeOut::Filter(_) => {}
    }
}

/// `a` in the tree: the file goes to the chat as an attachment; the focus stays in the tree.
fn attach_tree_file(app: &mut App) {
    let Some(rel) = app.docs.files.tree_file() else { return crate::app::info::flash(app, "select a file first") };
    crate::app::chat::attach(app, Attachment::of(app.cfg.root.join(rel)));
    let back = app.focus;
    crate::app::chat::open_panel(app);
    if app.agent.view.shown() {
        app.focus = back;
    }
}
