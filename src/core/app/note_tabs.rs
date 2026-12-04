//! The tabs of the note pane (docs/zendo/panes/tabs.md, ADR 0031): a link opens its document in a
//! tab, the actions and a click change the active tab. The tabs are in the state of the repo, by
//! agent session; each step writes the open document into the active tab (TABS-3, TABS-4, TABS-13).
use super::writes::{AfterWrite, TabChange};
use super::*;
use crate::core::tabs::{Msg as TabsMsg, Out as TabsOut, Tabs};
use crate::setup::state::LastDoc;

/// The tabs of the active agent session.
pub fn tabs(app: &App) -> Option<&Tabs> {
    app.docs.tabs(app.state.session)
}

/// A message of the tabs of the active agent session: the state has the tabs as they are after
/// it, for the next save (TABS-13).
pub(super) fn tabs_msg(app: &mut App, cmds: &mut Commands, msg: TabsMsg) -> TabsOut {
    let session = app.state.session;
    let outs = crate::core::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Tabs { session, msg });
    keep_tabs(app);
    outs.into_iter().find_map(|out| if let crate::core::docs::Out::Tabs(out) = out { Some(out) } else { None }).unwrap_or(TabsOut::Same)
}

/// The state has the tabs of each session as the model has them.
pub(super) fn keep_tabs(app: &mut App) {
    app.state.session_tabs = app.docs.all_tabs().map(|(session, tabs)| (session, tabs.saved())).collect();
}

/// The active tab holds the document that the note pane shows, also a preview of the tree, with
/// its place in read mode; not the float, a session on the full screen or another version
/// (TABS-4).
pub(crate) fn sync_active_tab(app: &mut App, cmds: &mut Commands) {
    // After the key of a session the screen follows at the answer of a look: until then it shows
    // the document of the session that the user left, which is no tab of this one (TABS-3).
    let Some(path) = shown_tab(app).filter(|_| !app.docs.files().follows()) else { return };
    // A tab whose document is missing only in the checkout of this session stays: the document
    // goes into a tab of its own (FILES-51, TABS-19). A deleted document leaves its tab.
    if tabs(app).and_then(Tabs::active).is_some_and(|d| d.path != path && missing_here(app, &d.path)) {
        tabs_msg(app, cmds, TabsMsg::Open(path.clone()));
    }
    let kept = tabs(app).and_then(Tabs::active).filter(|d| d.path == path).cloned();
    let mut doc = kept.unwrap_or(LastDoc { path, ..LastDoc::default() });
    if app.docs.writer().mode() == Mode::Read {
        let (view, open) = (app.docs.writer().view(), app.docs.files().current());
        (doc.scroll, doc.row, doc.col) = (view.scroll(), view.row(), view.col());
        // The place in the text, as the last document of a session has it (DOC-4).
        doc.text = view.at().filter(|at| Some(&at.doc) == open && !at.in_head.0).map(|at| at.cursor);
    }
    tabs_msg(app, cmds, TabsMsg::Sync(doc));
}

/// A document opens: where another tab holds it, that tab becomes active, at its place. The
/// opener moves the cursor to its line after this, as find and the file of a step do (TABS-4,
/// TABS-16).
pub(crate) fn show_tab_of_open(app: &mut App, cmds: &mut Commands) {
    let files = app.docs.files();
    let Some(path) = files.opening().or(files.current()).map(|p| crate::core::app::version::doc_key(app, p)) else { return };
    let other = |t: &&Tabs| t.active().is_none_or(|d| d.path != path);
    let Some((i, d)) = tabs(app).filter(other).and_then(|t| t.docs().iter().enumerate().find(|(_, d)| d.path == path)).map(|(i, d)| (i, d.clone())) else { return };
    tabs_msg(app, cmds, TabsMsg::Show(i));
    crate::core::app::files::when_open(app, cmds, Place::At { scroll: d.scroll, row: d.row, col: d.col, text: d.text });
}

/// The document `path` is missing in the checkout of the session, as the last look found it, but
/// the main checkout has it.
fn missing_here(app: &App, path: &str) -> bool {
    let main = app.cfg.root.join(path);
    let here = crate::core::app::version::session_path(app, &main);
    here != main && !app.docs.files().is_there(&here) && app.docs.files().is_there(&main)
}

/// The key of the document that the note pane shows for the active tab (TABS-4). A document that
/// opens is not on the screen yet: the tab takes it when it shows (DOC-12). The document is the
/// one that the model holds as open, with its text: no fact of a look decides (TABS-4).
pub fn shown_tab(app: &App) -> Option<String> {
    let files = app.docs.files();
    let shows = !app.picker.open() && app.docs.writer().float().is_none() && app.agent.cli().view().is_none() && files.peek().on().is_none() && files.opening().is_none();
    let p = files.current().filter(|p| shows && files.body_of(p).is_some())?;
    Some(crate::core::app::version::doc_key(app, p))
}

/// A link opens a file: in its tab, or in a new tab right of the active one, then at the line
/// of the link, from 1 (TABS-1, TABS-2, LINK-2).
pub fn open_in_tab(app: &mut App, cmds: &mut Commands, path: PathBuf, line: Option<u32>) {
    when_saved(app, cmds, TabChange::Open { path, line });
}

/// `global.next_tab`, `global.prev_tab` and `global.close_tab` (TABS-8, TABS-9).
pub(crate) fn tab_action(app: &mut App, cmds: &mut Commands, act: crate::keys::GlobalAct) {
    use crate::keys::GlobalAct;
    match act {
        GlobalAct::NextTab => change_tab(app, cmds, TabChange::Step(1)),
        GlobalAct::PrevTab => change_tab(app, cmds, TabChange::Step(-1)),
        _ => change_tab(app, cmds, TabChange::Close),
    }
}

/// A click on a tab of the tab row makes it active, on its `×` closes it; a mark of an end is
/// the tab of the nearest hidden tab (TABS-8, TABS-18, TABS-20). True when the click hit a tab.
pub(crate) fn click_tab(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    // The float of a new note stands over the tab row and takes the press.
    if app.docs.writer().float().is_some() {
        return false;
    }
    let close = p.find(|t| if let Target::TabClose(i) = t { Some(*i) } else { None });
    let show = p.find(|t| if let Target::Tab(i) = t { Some(*i) } else { None });
    let active = |i: usize| tabs(app).is_some_and(|t| t.index() == i);
    match (close, show) {
        // `×` of another tab: the document on the screen stays (TABS-20).
        (Some(i), _) if !active(i) => {
            tabs_msg(app, cmds, TabsMsg::CloseAt(i));
            crate::core::app::cmd::save_state(app, cmds);
        }
        (Some(_), _) => change_tab(app, cmds, TabChange::Close),
        (None, Some(i)) => change_tab(app, cmds, TabChange::Show(i)),
        (None, None) => return false,
    }
    true
}

/// The message of the tabs that a change of the tabs is.
fn msg_of(app: &App, change: &TabChange) -> Option<TabsMsg> {
    match change {
        TabChange::Step(by) => Some(TabsMsg::Step(*by)),
        TabChange::Close => Some(TabsMsg::Close),
        TabChange::Show(i) => Some(TabsMsg::Show(*i)),
        TabChange::Open { path, .. } => Some(TabsMsg::Open(crate::core::app::version::doc_key(app, path))),
        TabChange::Jump(_) => None,
    }
}

fn change_tab(app: &mut App, cmds: &mut Commands, change: TabChange) {
    // Only a change of the tab saves and leaves write mode (TABS-11).
    let mut probe = tabs(app).cloned().unwrap_or_default();
    if msg_of(app, &change).is_some_and(|msg| probe.update(msg) == TabsOut::Changed) {
        when_saved(app, cmds, change);
    }
}

/// In write mode the document saves before the tabs change: the change waits for the answer of
/// the write, and so does the input that comes before it, which plays on the new tab. A write
/// that fails drops the change: the tab and the text stay, and the flash line says that the
/// document is not saved (TABS-11, TABS-15).
pub(super) fn when_saved(app: &mut App, cmds: &mut Commands, change: TabChange) {
    if app.docs.writer().mode() != Mode::Write {
        return do_change(app, cmds, change);
    }
    crate::core::app::files::save(app, cmds);
    let Some(path) = app.docs.writer().path().filter(|path| app.docs.writes().waits(path)).cloned() else { return after_write(app, cmds, change) };
    app.held.update(held::Ask::Hold(app.now.instant));
    crate::core::app::docs_calls::writes(app, cmds, crate::core::app::WritesMsg::Then { path, step: AfterWrite::Tab(change) });
}

/// The write that a change of the tabs waited for ended: the change is done, or with `failed`
/// dropped, and the input that waited plays (TABS-11, TABS-15).
pub(super) fn written(app: &mut App, cmds: &mut Commands, change: Option<TabChange>) {
    if let Some(change) = change {
        after_write(app, cmds, change);
    }
    let told = app.held.update(held::Ask::Answered);
    crate::core::app::held::play_when_open(app, cmds, told);
}

/// The write failed: a change of the tabs that waited for it is dropped, and the input that
/// waited plays (TABS-15).
pub(super) fn write_failed(app: &mut App, cmds: &mut Commands, outs: Vec<crate::core::app::WritesOut>) {
    let steps = outs.into_iter().filter_map(|out| if let crate::core::app::WritesOut::Dropped(steps) = out { Some(steps) } else { None }).flatten();
    for _ in steps.filter(|step| matches!(step, AfterWrite::Tab(_))) {
        written(app, cmds, None);
    }
}

/// The answer of the write did not come in time: the changes of the tabs that wait for it are
/// dropped, the tab and the text stay in write mode, and the flash line says so (TABS-15).
pub(super) fn write_is_late(app: &mut App, cmds: &mut Commands) {
    let dropped = crate::core::app::docs_calls::writes(app, cmds, crate::core::app::WritesMsg::DropTabs);
    if dropped.iter().any(|out| matches!(out, crate::core::app::WritesOut::Dropped(steps) if !steps.is_empty())) {
        crate::core::app::info::flash(app, "the document is not saved yet: the tab stays");
    }
}

/// The document is saved, or a new note with no text had nothing to save: write mode ends as
/// `done` ends it, and the tabs change. The tab keeps the place of the editor cursor, as read
/// mode shows it (TABS-16).
fn after_write(app: &mut App, cmds: &mut Commands, change: TabChange) {
    if app.docs.writer().mode() == Mode::Write {
        crate::core::work::ask_for_meta(app, cmds);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
        crate::core::app::cursor_map::cursor_to_read(app, cmds);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::KeepScreenRow));
    }
    do_change(app, cmds, change);
}

fn do_change(app: &mut App, cmds: &mut Commands, change: TabChange) {
    if let TabChange::Jump(line) = change {
        return crate::core::app::jumps::jump_in_doc(app, cmds, line);
    }
    // The open document and its place go into the active tab before it changes (TABS-4, TABS-16).
    crate::core::app::find::track_recent(app, cmds);
    let Some(msg) = msg_of(app, &change) else { return };
    let opens = matches!(change, TabChange::Open { .. });
    if tabs_msg(app, cmds, msg) == TabsOut::Same && !opens {
        return;
    }
    show_active_tab(app, cmds);
    if let TabChange::Open { line, .. } = change {
        if let Some(line) = line {
            crate::core::app::files::when_open(app, cmds, Place::LinkLine(line.saturating_sub(1) as usize));
        }
        app.focus = Focus::Note;
    }
    crate::core::app::find::track_recent(app, cmds);
}

/// The document of the active tab at its place, in the version of the session; the state
/// keeps the new tabs (TABS-8, TABS-13). A file that is not there says so when the runtime
/// answers.
fn show_active_tab(app: &mut App, cmds: &mut Commands) {
    let Some(doc) = tabs(app).and_then(Tabs::active).cloned() else { return };
    let p = crate::core::app::version::session_path(app, &app.cfg.root.join(&doc.path));
    if app.docs.files().current() != Some(&p) || app.docs.files().opening().is_some() {
        crate::core::app::files::open_file(app, cmds, p.clone());
    }
    // The runtime tells whether the file is there at this moment: the facts of the last look
    // can be old (TABS-4).
    cmds.push(Cmd::Read { why: Why::Tab(p.clone()), source: crate::docs::disk::Source::File(p) });
    if app.docs.writer().mode() == Mode::Read {
        crate::core::app::files::when_open(app, cmds, Place::At { scroll: doc.scroll, row: doc.row, col: doc.col, text: doc.text });
    }
    crate::core::app::cmd::save_state(app, cmds);
}

/// The runtime looked for the file of the tab that the user chose. A file that is not there
/// says so, while its tab is still the active one. A file that is there, and that the last
/// look found missing, is read again: the tab shows it as it is now (TABS-4).
pub(super) fn tab_read(app: &mut App, cmds: &mut Commands, path: &Path, there: bool) {
    let key = crate::core::app::version::doc_key(app, path);
    if tabs(app).and_then(Tabs::active).is_none_or(|doc| doc.path != key) {
        return;
    }
    if !there {
        crate::core::app::info::flash(app, format!("{key} is not here"));
    } else if !app.docs.files().is_there(path) {
        crate::core::app::files::reload(app, cmds);
    }
}

/// A tab of a file outside the checkout of the session and outside the notes folder (TABS-6).
pub fn tab_outside(app: &App, path: &str) -> bool {
    let p = app.cfg.root.join(path);
    crate::core::app::version::doc_rel(app, &p).is_none() && !p.starts_with(&app.docs.files().store().dir)
}
