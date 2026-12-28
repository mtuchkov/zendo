//! The tabs of the note pane (docs/zendo/panes/tabs.md, ADR 0031, ADR 0054): each open of a
//! document opens it in its tab or in a new tab, the actions and a click change the active tab. The
//! tabs are in the state of the repo, by agent session; a tab keeps its path, and each step gives
//! the active tab the place of its document (TABS-1, TABS-3, TABS-13, TABS-24).
use super::{App, Cmd, Commands, Focus, Pass, Path, PathBuf, Place, Pointed, Target, Why};
use crate::core::app::shown;
use crate::core::app::{cmd, docs_calls, files, files_apply, find, info, jumps, library, version};
use crate::core::docs;
use crate::core::shared::disk::Source;
use crate::core::shared::state;
use crate::core::shared::state::LastDoc;
use crate::core::shared::tab_row::TabsView;
use crate::keys;
use std::mem;

/// A change of the tabs of the note pane (docs/zendo/panes/tabs.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabChange {
    /// The next tab for 1, the previous for -1, around the ends (TABS-8).
    Step(isize),
    /// The active tab closes (TABS-9).
    Close,
    /// The tab of this index is active (TABS-8, TABS-18).
    Show(usize),
    /// A link opens the file in its tab, or in a new one, at its line from 1 (TABS-1, TABS-2).
    Open { path: PathBuf, line: Option<u32> },
    /// A link to the line, from 1, of the open document: a jump inside it (JUMP-1).
    Jump(u32),
}

/// The active tab of the active agent session.
pub fn active_tab(app: &App) -> Option<&LastDoc> {
    app.docs.active_tab(app.state.session)
}

/// What the tab row draws of the tabs of the active agent session, when it has tabs (TABS-5).
pub fn tabs_view(app: &App) -> Option<TabsView> {
    app.docs.tabs_view(app.state.session)
}

/// A message of the tabs (`docs::Msg::tab_*`): the state has the tabs as they are after it, for
/// the next save (TABS-13). What the tabs tell: a tab changed (`Out::TabsChanged`), or where back
/// or forward went (`Out::Went`); none when no tab changed.
pub(super) fn tabs_msg(app: &mut App, cmds: &mut Commands, msg: docs::Msg) -> Option<docs::Out> {
    let mut said = None;
    for out in docs_calls::docs_update(app, cmds, msg) {
        match out {
            out @ (docs::Out::TabsChanged | docs::Out::Went { .. }) => said = Some(out),
            out => files_apply::docs_said(app, cmds, out),
        }
    }
    keep_tabs(app);
    said
}

/// The tabs of the saved state replace the tabs of each session, and their questions that wait end
/// (TABS-13, TICKET-7). The last document of a session that a state file of an older zendo keeps
/// apart is the first tab of a session with no tab: the tabs are the one record (FILES-50,
/// ADR 0054).
pub(super) fn load_tabs(app: &mut App, cmds: &mut Commands) {
    let last = mem::take(&mut app.state.session_docs);
    for (session, doc) in last {
        let tabs = app.state.session_tabs.entry(session).or_default();
        if tabs.docs.is_empty() {
            tabs.docs.push(doc);
        }
    }
    let msg = docs::Msg::tabs_loaded(app.state.session_tabs.clone());
    files_apply::docs_msg(app, cmds, msg);
    // The files of the tabs of the state, so that an open of another path of one finds its tab
    // (TABS-29).
    let tabs = app.state.session_tabs.iter();
    let keys = tabs.flat_map(|(n, t)| t.docs.iter().map(|d| (*n, d.path.clone())));
    keys.collect::<Vec<_>>()
        .into_iter()
        .for_each(|(n, key)| ask_file_of(app, cmds, n, key));
}

/// A rename or a move in zendo: the tabs of the sessions `sessions`, whose checkout holds the
/// file, follow it, and the state keeps them (TABS-14).
pub(super) fn rename_tabs(app: &mut App, old: String, new: String, sessions: Vec<usize>) {
    shown::docs(app, docs::Msg::tabs_renamed(old, new, sessions));
    keep_tabs(app);
}

/// The state has the tabs of each session as the model has them.
pub(super) fn keep_tabs(app: &mut App) {
    app.state.session_tabs = app.docs.tabs_saved();
}

/// The active tab takes the place of the document that the note pane shows, in read mode, when it
/// holds that document; not the float, a session on the full screen or another version. No path
/// of a tab changes (TABS-24, TABS-25).
pub(in crate::core) fn sync_active_tab(app: &mut App, cmds: &mut Commands) {
    // After the key of a session the screen follows at the answer of a look: until then it shows
    // the document of the session that the user left, which is no tab of this one; the docs group
    // decides it (TABS-3).
    let Some(path) = shown_tab(app, Pass::Front) else {
        return;
    };
    let session = app.state.session;
    let shown = docs::Wish::TabShown { session, path };
    // A first tab goes into the state file at once (TABS-13).
    if tabs_msg(app, cmds, docs::Msg::Wish(shown)).is_some() {
        cmd::save_state(app, cmds);
    }
}

/// The user opens a document: the tab that holds it becomes active, at its place, else a new tab
/// right of the active one holds it. The opener moves the cursor to its line after this, as find
/// and the file of a step do (TABS-1, TABS-2).
pub(in crate::core) fn show_tab_of_open(app: &mut App, cmds: &mut Commands) {
    let files = app.docs.library_view();
    let Some(path) = files
        .opening
        .or(files.current)
        .map(|p| version::doc_key(app, p))
    else {
        return;
    };
    tell_unsaved(app, cmds);
    let msg = docs::Msg::tab_of_open(app.state.session, path);
    let outs = docs_calls::docs_update(app, cmds, msg);
    keep_tabs(app);
    if outs.iter().any(|out| matches!(out, docs::Out::TabsChanged)) {
        cmd::save_state(app, cmds);
        ask_file(app, cmds, app.state.session);
    }
    for out in outs {
        match out {
            docs::Out::TabAt(d) => show_state(app, cmds, &d),
            out => files_apply::docs_said(app, cmds, out),
        }
    }
}

/// The key of the document that the note pane shows for the active tab (TABS-4, TABS-5). A
/// document that opens is not on the screen yet: the tab takes it when it shows (DOC-12). The
/// document is the one that the model holds as open, with its text, or a large file or one that
/// cannot be read, whose reason shows (S71-21); a document with no file holds no tab. No fact of a
/// look decides (TABS-4).
pub fn shown_tab(app: &App, pass: Pass) -> Option<String> {
    let files = app.docs.library_view();
    let shows = !app.look.open()
        && !app.docs.float_in(pass)
        && app.agent.full_screen().is_none()
        && files.peek.is_none()
        && files.opening.is_none();
    let held = |p: &&PathBuf| app.docs.body_of(p).is_some() || files.refused.is_some();
    let p = files.current.filter(|p| shows && held(p))?;
    Some(version::doc_key(app, p))
}

/// A link opens a file: in its tab, or in a new tab right of the active one, then at the line
/// of the link, from 1 (TABS-1, TABS-2, LINK-2).
pub(in crate::core) fn open_in_tab(
    app: &mut App,
    cmds: &mut Commands,
    path: PathBuf,
    line: Option<u32>,
) {
    leave_and_change(app, cmds, TabChange::Open { path, line });
}

/// `global.next_tab`, `global.prev_tab` and `global.close_tab` (TABS-8, TABS-9).
pub(in crate::core) fn tab_action(app: &mut App, cmds: &mut Commands, act: keys::GlobalAct) {
    use crate::keys::GlobalAct;
    match act {
        GlobalAct::NextTab => change_tab(app, cmds, TabChange::Step(1)),
        GlobalAct::PrevTab => change_tab(app, cmds, TabChange::Step(-1)),
        _ => change_tab(app, cmds, TabChange::Close),
    }
}

/// A click on a tab of the tab row makes it active, on its `×` closes it; a mark of an end is
/// the tab of the nearest hidden tab (TABS-8, TABS-18, TABS-20). True when the click hit a tab.
pub(in crate::core) fn click_tab(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    // The float of a new note stands over the tab row and takes the press.
    if app.shown.docs.float_open {
        return false;
    }
    let close = p.find(|t| {
        if let Target::TabClose(i) = t {
            Some(*i)
        } else {
            None
        }
    });
    let show = p.find(|t| {
        if let Target::Tab(i) = t {
            Some(*i)
        } else {
            None
        }
    });
    let active = |i: usize| tabs_view(app).is_some_and(|t| t.active == i);
    match (close, show) {
        // `×` of another tab: the document on the screen stays (TABS-20).
        (Some(i), _) if !active(i) => {
            tabs_msg(app, cmds, docs::Msg::tab_close_at(app.state.session, i));
            cmd::save_state(app, cmds);
        }
        (Some(_), _) => change_tab(app, cmds, TabChange::Close),
        (None, Some(i)) => change_tab(app, cmds, TabChange::Show(i)),
        (None, None) => return false,
    }
    true
}

/// The message of the tabs that a change of the tabs is.
fn msg_of(app: &App, change: &TabChange) -> Option<docs::Msg> {
    let session = app.state.session;
    match change {
        TabChange::Step(by) => Some(docs::Msg::tab_step(session, *by)),
        TabChange::Close => Some(docs::Msg::tab_close(session)),
        TabChange::Show(i) => Some(docs::Msg::tab_show(session, *i)),
        TabChange::Open { path, .. } => {
            Some(docs::Msg::tab_open(session, version::doc_key(app, path)))
        }
        TabChange::Jump(_) => None,
    }
}

fn change_tab(app: &mut App, cmds: &mut Commands, change: TabChange) {
    // Only a change of the tab saves and leaves write mode (TABS-11).
    if msg_of(app, &change).is_some_and(|msg| app.docs.tabs_change(&msg)) {
        leave_and_change(app, cmds, change);
    }
}

/// The tabs change at once. In write mode the document that the user leaves is saved first, in
/// the background as each save, and write mode ends as `done` ends it: the tab keeps the place
/// of the editor cursor, as read mode shows it, and the keys after the change go to the
/// document of the new tab (TABS-11, TABS-16).
pub(super) fn leave_and_change(app: &mut App, cmds: &mut Commands, change: TabChange) {
    let writing = app.docs.writing() && !matches!(change, TabChange::Jump(_));
    files::finish_writing(app, cmds);
    do_change(app, cmds, change, writing);
}

fn do_change(app: &mut App, cmds: &mut Commands, change: TabChange, writing: bool) {
    if let TabChange::Jump(line) = change {
        return jumps::jump_in_doc(app, cmds, line);
    }
    // The place of the open document goes into the active tab before it changes, with write mode
    // when the user leaves it so (TABS-11, TABS-25).
    find::track_recent(app, cmds);
    if writing {
        tabs_msg(app, cmds, docs::Msg::tab_left_writing(app.state.session));
    }
    let Some(msg) = msg_of(app, &change) else {
        return;
    };
    let opens = matches!(change, TabChange::Open { .. });
    if opens {
        tell_unsaved(app, cmds);
    }
    if tabs_msg(app, cmds, msg).is_none() && !opens {
        return;
    }
    if opens {
        ask_file(app, cmds, app.state.session);
    }
    show_active_tab(app, cmds);
    if let TabChange::Open { line, .. } = change {
        if let Some(line) = line {
            files::when_open(app, cmds, Place::LinkLine(line.saturating_sub(1) as usize));
        }
        app.focus = Focus::Note;
    }
    find::track_recent(app, cmds);
}

/// The document of the active tab at its place, in the version of the session; the state
/// keeps the new tabs (TABS-8, TABS-13). A file that is not there says so when the runtime
/// answers.
fn show_active_tab(app: &mut App, cmds: &mut Commands) {
    let Some(doc) = active_tab(app).cloned() else {
        return;
    };
    let p = version::session_path(app, &app.cfg.root.join(&doc.path));
    if !app.docs.shows(&p) {
        files::open_file(app, cmds, p.clone());
    }
    // The runtime tells whether the path is a file at this moment, with no read of its content:
    // the facts of the last look can be old (TABS-4).
    cmds.push(Cmd::Read {
        why: Why::Tab(p.clone()),
        source: Source::IsFile(p),
    });
    if !app.docs.writing() {
        show_state(app, cmds, &doc);
    }
    cmd::save_state(app, cmds);
}

/// The document of a tab shows in the state of the tab: at its place, with its selection, and in
/// write mode when the user left it so (TABS-25).
pub(super) fn show_state(app: &mut App, cmds: &mut Commands, doc: &LastDoc) {
    files::when_open(app, cmds, doc.place());
    if doc.write {
        library::write_when_open(app, cmds);
    }
}

/// The runtime looked for the file of the tab that the user chose. A file that is not there
/// says so, while its tab is still the active one. A file that is there, and that the last
/// look found missing, is read again: the tab shows it as it is now (TABS-4).
pub(super) fn tab_read(app: &mut App, cmds: &mut Commands, path: &Path, there: bool) {
    let key = version::doc_key(app, path);
    if active_tab(app).is_none_or(|doc| doc.path != key) {
        return;
    }
    if !there {
        info::flash(app, format!("{key} is not here"));
    } else {
        let there = docs::Wish::TabThere(path.to_path_buf());
        files_apply::docs_msg(app, cmds, docs::Msg::Wish(there));
    }
}

/// A tab of a file outside the checkout of the session and outside the notes folder (TABS-6).
pub fn tab_outside(app: &App, path: &str) -> bool {
    let p = version::in_repo(app, Path::new(path));
    version::doc_rel(app, &p).is_none() && !p.starts_with(app.docs.library_view().notes_dir)
}

/// The paths of the tabs of the active session and the active index: each tab names its own path
/// (TABS-24). With no tab yet, the document on the screen is the first tab, as the next step makes
/// it (TABS-1, TABS-5).
pub(in crate::core) fn tab_paths(app: &App, pass: Pass) -> (Vec<String>, usize) {
    let TabsView { mut paths, active } = tabs_view(app).unwrap_or_default();
    if paths.is_empty() {
        paths.extend(shown_tab(app, pass));
    }
    (paths, active)
}

/// The paths of the tabs, of their history and of the last documents that a state file of an
/// older zendo keeps with `.` or `..` in them: the key of their file, as a link gives it now
/// (TABS-1, TABS-13, TABS-14). The tabs merge two tabs that hold one file. The core folds `..` by
/// the letters of the path, with no look at the disk: an old key through a linked folder
/// (`link/..`) names another file then, and its tab says that its file is not here. A link to the
/// file opens it again with the key that the runtime resolved for the link (LINK-2); the old
/// keys are cleaned once, at the start that reads them.
pub(in crate::core) fn clean_keys(app: &App, state: &mut state::State) {
    let key = |path: &mut String| {
        if path.split('/').any(|part| part == "." || part == "..") {
            *path = version::doc_key(app, Path::new(path.as_str()));
        }
    };
    for tabs in state.session_tabs.values_mut() {
        tabs.docs.iter_mut().for_each(|d| key(&mut d.path));
        tabs.history
            .places
            .iter_mut()
            .for_each(|v| key(&mut v.place.path));
    }
    // The last documents of an older zendo, which become first tabs (`load_tabs`).
    let last = state.session_docs.values_mut();
    last.for_each(|d| key(&mut d.path));
}

#[path = "tab_colors.rs"]
pub mod colors;

#[path = "note_tabs_files.rs"]
mod files_of_tabs;
use files_of_tabs::{ask_file, ask_file_of, tell_unsaved};
pub(in crate::core) use files_of_tabs::{delete_tabs, move_blocked, tab_file};

#[cfg(test)]
#[path = "note_tabs_tests.rs"]
mod tests;
