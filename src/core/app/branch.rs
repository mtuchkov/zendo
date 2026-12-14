//! The branch of the context (docs/zendo/files/files-branch.md): the top line names the branch of
//! the checkout of the active agent session, of the open document while the note pane has the focus,
//! and of the view while the file tree has the focus; the float names the branch of its note.
use super::version::Other;
use super::{App, Focus, Mode, Pass, Path, PathBuf, SESSIONS};
use crate::docs::tree::worktree;

/// The branch in the top line (FILES-59, FILES-60, FILES-61).
pub fn top_branch(app: &App, pass: Pass) -> Option<String> {
    match app.focus {
        Focus::Tree if app.state.tree => view_branch(app),
        Focus::Note if !app.picker.open() => doc_branch(app, pass),
        _ => session_branch(app),
    }
}

/// The branch of the checkout of the active agent session: its worktree, or the main checkout
/// while it has none (FILES-59).
fn session_branch(app: &App) -> Option<String> {
    match app.docs.worktree_of(app.state.session) {
        Some(wt) => app.docs.branch_at(&app.cfg.root.join(wt)),
        None => main_branch(app),
    }
}

/// The branch of the checkout of the document on the screen: the version that `m` or `u` shows
/// (FILES-63), the note in write mode, else the open document. A new note goes to the checkout of
/// the session (FILES-49, FILES-62).
pub fn doc_branch(app: &App, pass: Pass) -> Option<String> {
    let path = match (
        app.docs.library_view().peek,
        app.docs.writer().seen(pass).mode(),
    ) {
        (Some(Other::Main), _) => return Some("main".into()),
        (Some(Other::Disk), _) => return main_branch(app),
        (None, Mode::Write) => app.docs.writer().seen(pass).path().map(PathBuf::as_path),
        (None, _) => app
            .docs
            .library_view()
            .current
            .map(std::path::PathBuf::as_path),
    };
    path.map_or_else(|| session_branch(app), |p| branch_at(app, p))
}

/// The paths that the screen names and whose file can be gone: the files of the chips in the
/// chat input, the recent files, and the last document of each agent session in its checkout.
pub(crate) fn named_paths(app: &App) -> Vec<PathBuf> {
    let root = &app.cfg.root;
    let chips = crate::core::app::info::composer(app)
        .chips()
        .iter()
        .filter_map(|c| c.attach.as_ref())
        .map(|a| a.path().to_path_buf());
    let recent = app.state.recent.iter().map(|o| root.join(&o.path));
    let docs = app.state.session_docs.iter().map(|(n, last)| {
        root.join(app.docs.worktree_of(*n).unwrap_or_default())
            .join(&last.path)
    });
    // The documents of the tabs, in the checkout of their session (TABS-19).
    let tab = |n: usize, d: &crate::setup::state::LastDoc| {
        root.join(app.docs.worktree_of(n).unwrap_or_default())
            .join(&d.path)
    };
    let tabs = app
        .docs
        .all_tabs()
        .flat_map(|(n, tabs)| tabs.docs().iter().map(move |d| tab(n, d)));
    // The documents of the navigation history: a look tells which are gone (HIST-7).
    let places = app.docs.all_tabs().flat_map(|(n, tabs)| {
        tabs.history()
            .places()
            .0
            .iter()
            .map(move |v| tab(n, &v.place))
    });
    let mut paths: Vec<PathBuf> = chips
        .chain(recent)
        .chain(docs)
        .chain(tabs)
        .chain(places)
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

/// The paths whose branch the screen can show: the main checkout, the worktree of each agent
/// session and of the tree view, and a document in a worktree or outside the repository.
pub(crate) fn branch_paths(app: &App) -> Vec<PathBuf> {
    let root = &app.cfg.root;
    let sessions = (1..SESSIONS).map(|n| root.join(worktree::rel(n)));
    let view = app.docs.tree_view().worktree.map(|wt| root.join(wt));
    let docs = [
        app.docs.writer().path().cloned(),
        app.docs.library_view().current.cloned(),
    ];
    let outside = |p: &PathBuf| {
        p.strip_prefix(root).map_or(true, |rel| {
            worktree::split(&rel.to_string_lossy()).is_some()
        })
    };
    std::iter::once(root.clone())
        .chain(sessions)
        .chain(view)
        .chain(docs.into_iter().flatten().filter(outside))
        .collect()
}

/// The branch of the checkout that the view of the tree lists; none in a worktree view while
/// the session has no worktree (FILES-61, FILES-64).
fn view_branch(app: &App) -> Option<String> {
    let tree = app.docs.tree_view();
    match tree.view.is_worktree() {
        true => tree
            .worktree
            .and_then(|wt| app.docs.branch_at(&app.cfg.root.join(wt))),
        false => main_branch(app),
    }
}

/// The branch of the checkout that holds a file: a worktree, the main checkout, or another repo.
fn branch_at(app: &App, p: &Path) -> Option<String> {
    let rel = p
        .strip_prefix(&app.cfg.root)
        .ok()
        .map(|r| r.to_string_lossy().into_owned());
    match rel {
        Some(r) if worktree::split(&r).is_none() => main_branch(app),
        _ => app.docs.branch_at(p),
    }
}

/// The branch of the main checkout, as the last look at the disk found it (FILES-65).
fn main_branch(app: &App) -> Option<String> {
    app.docs.branch_at(&app.cfg.root)
}
