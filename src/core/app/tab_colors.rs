//! The colors of the tabs of the note pane (docs/zendo/panes/tab-colors.md): whose file each tab
//! shows. A file outside the repository is decided here, with no look at the disk: outside, or a
//! note of a notes folder outside the repository (TABS-6, FILES-49). For a file of the repository
//! the tabs ask the runtime and keep its answer; the tab row only reads it (TABS-21, TABS-22).
use super::*;
use crate::core::tabs::Out as TabsOut;
use crate::core::tabs::whose::{Files, Msg as WhoseMsg, Whose};

/// Whose file the tab `path` of the active session shows (TABS-6, TABS-21, TABS-22). A tab whose
/// answer has not come has the plain colors.
pub fn whose(app: &App, path: &str) -> Whose {
    if crate::core::app::note_tabs::tab_outside(app, path) {
        return Whose::Outside;
    }
    if !in_repo(app, path) {
        return Whose::Ours;
    }
    let tabs = crate::core::app::note_tabs::tabs(app);
    tabs.and_then(|t| t.whose().of(&checkout(app), path, &tab_file(app, path))).unwrap_or_default()
}

/// The tab `path` names a file of the repository; the others are decided with no look.
fn in_repo(app: &App, path: &str) -> bool {
    crate::core::app::version::doc_rel(app, &app.cfg.root.join(path)).is_some()
}

fn checkout(app: &App) -> PathBuf {
    crate::core::app::lsp::checkout_of(app, app.state.session)
}

/// The file that the tab `path` shows: its version in the checkout of the session, or the open
/// note that shows as it is, also from another checkout (FILES-38, SPEC-11).
fn tab_file(app: &App, path: &str) -> PathBuf {
    let files = app.docs.files();
    let as_is = files.current().filter(|p| files.as_is(p) && crate::core::app::version::doc_key(app, p) == path);
    as_is.cloned().unwrap_or_else(|| crate::core::app::version::session_path(app, &app.cfg.root.join(path)))
}

/// The question of the tabs of the active session: the files of the tabs as the tab row draws
/// them in each pass, the screen behind a float too (TABS-4), with the facts of the disk that the
/// looks found.
fn question(app: &App) -> Files {
    let (mut paths, _) = crate::core::app::note_tabs::tab_paths(app, Pass::Front);
    let (screen, _) = crate::core::app::note_tabs::tab_paths(app, Pass::Screen);
    let behind: Vec<String> = screen.into_iter().filter(|path| !paths.contains(path)).collect();
    paths.extend(behind);
    let tabs: Vec<(String, PathBuf)> = paths.into_iter().filter(|p| in_repo(app, p)).map(|path| {
        let file = tab_file(app, &path);
        (path, file)
    }).collect();
    let missing = tabs.iter().filter(|(_, file)| !app.docs.files().is_there(file)).map(|(path, _)| path.clone()).collect();
    let (head, walks, stamps) = (app.docs.files().head_moved(), app.docs.files().tree_walks(), app.docs.files().rule_stamps().to_vec());
    Files { checkout: checkout(app), tabs, missing, head, walks, stamps }
}

/// The files of the rules of git that the colors of the tabs of the active session depend on, as
/// the last answer listed them: the look stamps them (TABS-22).
pub(crate) fn rule_files(app: &App) -> Vec<PathBuf> {
    crate::core::app::note_tabs::tabs(app).map(|t| t.whose().rules().to_vec()).unwrap_or_default()
}

/// The end of each step: when the tabs of the active session show other files than their latest
/// question named, or the disk changed for them, they ask the runtime whose files they show,
/// after a restart and a rename too; the question cancels the one that it makes old (TABS-21,
/// TABS-22, TICKET-6).
pub(crate) fn follow_whose(app: &mut App, cmds: &mut Commands) {
    // Before the first look the start does not know the worktree of the session.
    if !crate::core::app::new::knows_session(app) || crate::core::app::note_tabs::tabs(app).is_none() {
        return;
    }
    let (session, files) = (app.state.session, question(app));
    for out in whose_msg(app, cmds, session, WhoseMsg::Follow(files)) {
        if let TabsOut::Ask { ticket, replaced, files } = out {
            Cmd::cancel(crate::core::app::Task::TabsWhose(session), replaced).into_iter().for_each(|cancel| cmds.push(cancel));
            cmds.push(Cmd::TabsWhose { session, ticket, files });
        }
    }
}

/// The runtime told whose files a question of the tabs of agent session `session` named.
pub(crate) fn whose_found(app: &mut App, cmds: &mut Commands, session: usize, msg: WhoseMsg) {
    whose_msg(app, cmds, session, msg);
}

/// The tabs of each session go, as the tabs of the saved state replace them: their questions that
/// wait end (TICKET-7).
pub(crate) fn tabs_go(app: &App, cmds: &mut Commands) {
    let waiting = app.docs.all_tabs().filter_map(|(session, tabs)| tabs.whose().waiting().map(|ticket| (session, ticket)));
    waiting.for_each(|(session, ticket)| cmds.push(Cmd::Cancel(crate::core::app::Task::TabsWhose(session), ticket)));
}

/// A message of whose files the tabs of agent session `session` show, while it has tabs; the
/// state keeps nothing of it.
fn whose_msg(app: &mut App, cmds: &mut Commands, session: usize, msg: WhoseMsg) -> Vec<TabsOut> {
    if app.docs.tabs(session).is_none() {
        return Vec::new();
    }
    let outs = crate::core::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Tabs { session, msg: crate::core::tabs::Msg::Whose(msg) });
    outs.into_iter().filter_map(|out| if let crate::core::docs::Out::Tabs(out) = out { Some(out) } else { None }).collect()
}

#[cfg(test)]
#[path = "tab_colors_tests.rs"]
mod tests;
