//! The files of the tabs of the note pane: which file a tab holds (TABS-29), which tabs have text
//! that is not saved (TABS-17), and the tabs of a file that a delete in zendo removes (TABS-33).
use super::{active_tab, keep_tabs, show_active_tab, tabs_msg};
use crate::core::app::{App, Cmd, Commands, Path, Why, cmd, files_apply, version};
use crate::core::docs;
use crate::core::shared::disk::Source;

/// A delete in zendo of the file or the folder `path`: each session whose checkout holds it closes
/// its tabs of the deleted files, and the screen shows the active tab that stays (TABS-33).
pub(in crate::core) fn delete_tabs(app: &mut App, cmds: &mut Commands, path: &Path) {
    let sessions: Vec<usize> = app.docs.tab_sessions().collect();
    let sessions = sessions.into_iter();
    let sessions = sessions.filter(|n| version::holds(app, *n, path)).collect();
    let before = active_tab(app).map(|d| d.path.clone());
    let msg = docs::Msg::tabs_deleted(version::doc_key(app, path), sessions);
    files_apply::docs_msg(app, cmds, msg);
    keep_tabs(app);
    if active_tab(app).map(|d| &d.path) != before.as_ref() {
        show_active_tab(app, cmds);
    }
}

/// The runtime tells which file the active tab of agent session `session` holds, in the checkout of
/// the session (TABS-29).
pub(super) fn ask_file(app: &App, cmds: &mut Commands, session: usize) {
    if let Some(key) = app.docs.active_tab(session).map(|d| d.path.clone()) {
        ask_file_of(app, cmds, session, key);
    }
}

/// The runtime tells which file the tab `key` of agent session `session` holds (TABS-29).
pub(super) fn ask_file_of(app: &App, cmds: &mut Commands, session: usize, key: String) {
    let path = version::session_path(app, &app.cfg.root.join(&key));
    let why = Why::TabFile { session, key };
    let source = Source::Identity(path);
    cmds.push(Cmd::Read { why, source });
}

/// The runtime told which file the tab `key` of agent session `session` holds: a tab of another
/// path that holds the same file takes its place, and the screen shows it (TABS-29).
pub(in crate::core) fn tab_file(
    app: &mut App,
    cmds: &mut Commands,
    (session, key): (usize, String),
    file: Option<String>,
) {
    let before = active_tab(app).map(|d| d.path.clone());
    let msg = docs::Msg::tab_file(session, key, file);
    if tabs_msg(app, cmds, msg).is_none() {
        return;
    }
    cmd::save_state(app, cmds);
    if active_tab(app).map(|d| &d.path) != before.as_ref() {
        show_active_tab(app, cmds);
    }
}

/// The tabs of the active session learn which of them have text that is not saved, before an open
/// that can close one: no limit closes them (TABS-17).
pub(super) fn tell_unsaved(app: &mut App, cmds: &mut Commands) {
    let files = app.docs.writes_running().into_iter();
    let files = files.chain(app.docs.writes_failed());
    let keys = files.map(|p| version::doc_key(app, &p)).collect();
    let msg = docs::Msg::tabs_unsaved(app.state.session, keys);
    files_apply::docs_msg(app, cmds, msg);
}

/// A move in zendo onto `target` waits while a tab of `target` has text that is not saved: why, to
/// say; none when the move can go (TABS-32).
pub(in crate::core) fn move_blocked(app: &App, target: &Path) -> Option<String> {
    let key = version::doc_key(app, target);
    let unsaved = app.docs.writes_running().into_iter();
    let mut unsaved = unsaved.chain(app.docs.writes_failed());
    let tab = |n: usize| {
        app.docs
            .tabs_view(n)
            .is_some_and(|t| t.paths.contains(&key))
    };
    let tabbed = app
        .docs
        .tab_sessions()
        .any(|n| tab(n) && version::holds(app, n, target));
    (tabbed && unsaved.any(|p| p == target))
        .then(|| format!("{key} has a tab with text that is not saved: save it or close it first"))
}
