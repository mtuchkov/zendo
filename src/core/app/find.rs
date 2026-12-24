//! Find (find.md, find-modes.md, find-background.md, find-regex.md): the root side of the find
//! panel, a component of the docs group (`core::docs::find`): its keys, its open and close, and
//! what it tells, and the library that its lists are made of; the worker searches off the UI thread
//! (ADR 0017).
use super::{
    ALL_KEY, App, Cmd, Commands, Focus, KeyCode, KeyEvent, Mode, Overlay, Pass, Path, PathBuf,
    Place, SafeCmd, overlays,
};
use crate::core::agent::hold;
use crate::core::agent::terms_io;
use crate::core::app::code_nav::search;
use crate::core::app::{
    Task, ViewMsg, chat, cmd, events, field_keys, files, files_apply, info, jumps, modes,
    note_tabs, pointer, selection, version,
};
use crate::core::docs::FieldAt;
use crate::core::docs::editor;
use crate::core::docs::find::{FromCode, Msg as FindMsg, Out as FindOut};
use crate::core::screen::look;
use crate::core::shared::find_rules::FindRules;
use crate::core::shared::lsp::client::Symbol;
use crate::core::shared::settings::Settings;
use crate::core::shared::state;
use crate::core::{agent, docs, shared, ui};
use crate::keys;
use std::iter;

/// The most recent files that zendo keeps for a repository.
pub(in crate::core) const RECENT: usize = 50;

/// `alt-/`, `/`: open the find panel in Docs mode, with the selected text as the query
/// (FIND-1, FIND-15, FIND-19, FIND-22, FIND-27); it has no Symbols tab (NAV-30).
pub fn open_find(app: &mut App, cmds: &mut Commands) {
    open_find_with(app, cmds, None);
}

/// Open the find panel; from code, in its Symbols tab (NAV-29).
pub(in crate::core) fn open_find_with(app: &mut App, cmds: &mut Commands, code: Option<FromCode>) {
    if app.overlays.has(Overlay::Find) {
        return;
    }
    track_recent(app, cmds);
    // The recent files can be gone: the look tells, and the list follows its answer.
    files::look_now(app, cmds);
    let seed = selection::find_seed(app);
    if app.docs.writing() {
        files::save(app, cmds);
    }
    events::agent_msg(app, cmds, agent::Msg::Hold(hold::Msg::Leave));
    let view = app.agent.full_screen();
    events::agent_msg(app, cmds, agent::Msg::Terms(terms_io::Msg::View(None)));
    let roots: Vec<PathBuf> = iter::once(app.cfg.root.clone())
        .chain(info::repo_notes_outside(app))
        .collect();
    let patterns = id_patterns(app);
    // The syntax plugins are the folder `syntaxes` beside the config (FIND-50).
    let plugins = app.cfg.user_config.with_file_name("syntaxes");
    app.overlays.update(overlays::Msg::Open(Overlay::Find));
    app.find_back = Some((app.focus, view));
    find_msg(
        app,
        cmds,
        FindMsg::Open {
            seed,
            patterns,
            roots: (roots, notes_dirs(app)),
            plugins,
            settings: (app.cfg.user_config.clone(), app.cfg.agent_env.sources()),
            code: code.map(Box::new),
        },
    );
}

/// The first open of the find panel has the rules of `[find]` of the start; each walk reads them
/// again (FIND-52, FIND-57).
pub(in crate::core) fn start_rules(app: &mut App, cmds: &mut Commands, user: &Settings) {
    let rules = FindRules::of(&user.find.clone().unwrap_or_default());
    find_msg(app, cmds, FindMsg::Rules(Box::new(rules)));
}

/// `esc`: the screen as it was under the panel (FIND-12).
pub(in crate::core) fn close_find(app: &mut App, cmds: &mut Commands) {
    find_msg(app, cmds, FindMsg::Close);
}

/// A key in the find panel: the keys of `[list]`, the page keys of `[read]` that type nothing,
/// then the field; `esc` is fixed (PANES-48). The query line of the places that code found takes
/// no text (NAV-29).
pub(in crate::core) fn key_find(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::{ListAct, ReadAct};
    let page = app.keys.get::<ReadAct>(&k).filter(|_| pages(app, &k));
    let msg = match (k.code, app.keys.get::<ListAct>(&k), page) {
        (KeyCode::Esc, ..) => FindMsg::Close,
        (_, Some(ListAct::Open), _) => FindMsg::Enter,
        (_, Some(ListAct::Down), _) => FindMsg::Move { down: true },
        (_, Some(ListAct::Up), _) => FindMsg::Move { down: false },
        (_, Some(ListAct::NextMode), _) => FindMsg::Mode { back: false },
        (_, Some(ListAct::PrevMode), _) => FindMsg::Mode { back: true },
        (_, Some(ListAct::Regex), _) => FindMsg::Regex,
        (_, Some(ListAct::Deps), _) => FindMsg::Deps,
        (_, Some(ListAct::Sort), _) => FindMsg::Sort,
        (_, _, Some(ReadAct::PageDown)) => FindMsg::Page {
            down: true,
            rows: page_rows(app),
        },
        (_, _, Some(ReadAct::PageUp)) => FindMsg::Page {
            down: false,
            rows: page_rows(app),
        },
        // The query line of the places that code found takes no text: the panel takes the key.
        _ if line_took(app, cmds, &k) => return,
        _ if field_keys::field_key(app, cmds, &k, FieldAt::Find) == Some(true) => FindMsg::Run,
        _ => return,
    };
    find_msg(app, cmds, msg);
}

/// A key in the query line, with the edge of the line that its action goes to: whether the panel
/// took it, as the line of the places that code found does (NAV-29).
fn line_took(app: &mut App, cmds: &mut Commands, k: &KeyEvent) -> bool {
    use crate::keys::FieldAct;
    let edge = match app.keys.get::<FieldAct>(k) {
        Some(FieldAct::Home) => Some(false),
        Some(FieldAct::End) => Some(true),
        _ => None,
    };
    let outs = app
        .docs
        .update(docs::Msg::Find(FindMsg::LineKey { edge }), app.now);
    let took = outs
        .iter()
        .any(|out| matches!(out, docs::Out::Find(FindOut::Took)));
    outs.into_iter()
        .for_each(|out| files_apply::docs_said(app, cmds, out));
    took
}

/// The key is a page key of `[read]` that types nothing: the panel takes it before a global key.
pub(in crate::core) fn pages(app: &App, k: &KeyEvent) -> bool {
    use crate::keys::ReadAct;
    matches!(
        app.keys.get::<ReadAct>(k),
        Some(ReadAct::PageDown | ReadAct::PageUp)
    ) && !keys::types_text(k)
}

/// The rows of the list of the panel on the screen: a page.
fn page_rows(app: &App) -> usize {
    ui::find_list_rows(app, Pass::Front).max(1)
}

/// The wheel over the list moves the selection by the rows of a turn, as in the other panes.
pub(in crate::core) fn wheel_find(app: &mut App, cmds: &mut Commands, up: bool) {
    let n = pointer::scroll_lines(app, cmds) as isize;
    find_msg(app, cmds, FindMsg::Step(if up { -n } else { n }));
}

/// A click on the row `i` of the list opens it, as `enter` does (FIND-78).
pub(in crate::core) fn click_find_row(app: &mut App, cmds: &mut Commands, i: usize) {
    find_msg(app, cmds, FindMsg::Pick(i));
}

/// `[deps]` or its key: the symbols of the dependencies on or off (NAV-37).
pub fn toggle_find_deps(app: &mut App, cmds: &mut Commands) {
    find_msg(app, cmds, FindMsg::Deps);
}

/// `[.*]` or `alt-r`: the regular expression on or off (FIND-44).
pub fn toggle_find_regex(app: &mut App, cmds: &mut Commands) {
    find_msg(app, cmds, FindMsg::Regex);
}

/// A click on the order button of the find panel, or on `[.*]` of the panel or of the filter of
/// the tree (FIND-44, FIND-59, FILES-67).
pub(in crate::core) fn click_find_button(app: &mut App, cmds: &mut Commands, order: bool) {
    if order {
        find_msg(app, cmds, FindMsg::Sort);
    } else if app.overlays.has(Overlay::Find) {
        toggle_find_regex(app, cmds);
    } else {
        super::tree::filter_regex(app, cmds);
    }
}

/// After a key or a tick: the file in the note pane is the most recent file, unless the float,
/// the preview of the tree or a session on the full screen shows (FIND-6).
pub(in crate::core) fn track_recent(app: &mut App, cmds: &mut Commands) {
    note_tabs::sync_active_tab(app, cmds);
    let shows = !app.look.open()
        && !app.docs.float_open()
        && app.focus != Focus::Tree
        && app.agent.full_screen().is_none();
    let Some(path) = app.docs.library_view().current.cloned().filter(|_| shows) else {
        return;
    };
    version::track_session_doc(app, cmds, &path);
    find_msg(app, cmds, FindMsg::Seen(path));
}

/// The file is the most recent one, and the state keeps it (FIND-4).
pub(in crate::core) fn add_recent(app: &mut App, cmds: &mut Commands, path: &Path) {
    let rel = info::rel(app, path);
    app.state.recent.retain(|o| o.path != rel);
    app.state.recent.insert(
        0,
        state::Opened {
            path: rel,
            at: app.now.local,
        },
    );
    app.state.recent.truncate(RECENT);
    cmd::save_state(app, cmds);
}

/// A rename or a move in zendo keeps the place of the file in the recent files (FIND-8).
pub(in crate::core) fn rename_recent(app: &mut App, cmds: &mut Commands, old: &str, new: &str) {
    // A file of a renamed folder follows it too (B4B-223).
    for o in app.state.recent.iter_mut() {
        o.path = shared::renamed(&o.path, old, new);
    }
    cmd::save_state(app, cmds);
}

/// The open panel gets the size of its preview on the screen, and asks for the preview again when
/// the size is another one (LAYOUT-3).
pub(in crate::core) fn fit_preview(app: &mut App, cmds: &mut Commands) {
    if !app.overlays.has(Overlay::Find) {
        return;
    }
    let (width, height) = ui::find_preview_size(app, Pass::Front);
    find_msg(app, cmds, FindMsg::Fit { width, height });
}

/// Each step: the find panel that code opened in another agent session leaves (NAV-7).
pub(in crate::core) fn follow_session(app: &mut App, cmds: &mut Commands) {
    if app.overlays.has(Overlay::Find) {
        let session = app.state.session;
        find_msg(app, cmds, FindMsg::Session(session));
    }
}

/// What the find panel tells the root: make its lists, cancel the read of an old preview, the
/// screen under it, the most recent file, a search of the symbols of the project.
pub(in crate::core) fn find_said(app: &mut App, cmds: &mut Commands, out: FindOut) {
    match out {
        // The docs group lifts each command of the panel (`docs::find_said`); one that comes
        // unlifted goes with the commands of the root, in the order of the step, as the group
        // sends it.
        FindOut::Do(cmd) => cmds.push(Cmd::docs(cmd)),
        FindOut::List => make_find_list(app, cmds),
        FindOut::Cancel(ticket) => cmds.push(Cmd::Safe(SafeCmd::Cancel(Task::Preview, ticket))),
        FindOut::Back => {
            // The symbols of the project that the Symbols tab waits for are not wanted any more.
            search::cancel(app, cmds);
            let (focus, view) = app.find_back.take().unwrap_or((app.focus, None));
            app.focus = focus;
            events::agent_msg(app, cmds, agent::Msg::Terms(terms_io::Msg::View(view)));
            app.overlays.update(overlays::Msg::Close(Overlay::Find));
        }
        FindOut::Recent(path) => add_recent(app, cmds, &path),
        // The docs group lifts what a key did in the query (`docs::find_said`), and the caller
        // of the field reads it (`field_key`).
        FindOut::Typed(_) => {}
        FindOut::Symbols { query, deps, from } => search::ask(app, cmds, (query, deps, from)),
        FindOut::Ask(q) => ask_all(app, cmds, q),
        FindOut::Open { path, line } => open_found(app, cmds, path, line),
        FindOut::OpenSymbol(row) => search::open_symbol(app, cmds, row),
        FindOut::Show => open_find(app, cmds),
        // The sender of a key of the query line reads it (`line_took`).
        FindOut::Took => {}
        FindOut::Left => {
            // The focus and the full screen of the session before do not come back in this one.
            app.find_back = Some((app.focus, app.agent.full_screen()));
            close_find(app, cmds);
        }
    }
}

/// The forms of a requirement ID: the `tag_patterns` of `project-structure.toml` that compile;
/// the panel takes the default when none is left (FIND-34, FIND-35).
fn id_patterns(app: &App) -> Vec<regex::Regex> {
    let set = app.docs.tag_patterns();
    set.into_iter()
        .filter_map(|p| regex::Regex::new(&p).ok())
        .collect()
}

/// A message of the find panel, which the docs group gives to it.
fn find_msg(app: &mut App, cmds: &mut Commands, msg: FindMsg) {
    files_apply::docs_msg(app, cmds, docs::Msg::Find(msg));
}

/// The symbols of the project that the server gave for the latest query, or none (NAV-29).
pub(in crate::core) fn symbols_came(app: &mut App, cmds: &mut Commands, rows: Vec<Symbol>) {
    find_msg(app, cmds, FindMsg::Symbols(rows));
}

/// The query changed outside the field, or the files under it did: the search runs again
/// (FIND-37).
pub(in crate::core) fn run_again(app: &mut App, cmds: &mut Commands) {
    find_msg(app, cmds, FindMsg::Run);
}

/// At the start, the open document counts as seen (FIND-6).
pub(in crate::core) fn started(app: &mut App, cmds: &mut Commands, seen: Option<PathBuf>) {
    find_msg(app, cmds, FindMsg::Started(seen));
}

/// The walk or the search of an open panel has not ended: a test waits for it.
pub fn finding(app: &App) -> bool {
    let view = app.docs.find_view();
    (view.searching.is_some() || view.walking) && app.overlays.has(Overlay::Find)
}

/// The notes folders: of the notes, and of the notes repo outside the repository (FIND-18, FIND-30).
fn notes_dirs(app: &App) -> Vec<PathBuf> {
    iter::once(app.cfg.notes_dir.clone())
        .chain(info::repo_notes_outside(app))
        .collect()
}

/// The lists of every mode for the query, which the panel makes from the library: the recent
/// files of the state with whether each is there, the documents with their titles, and the open
/// document (FIND-2, FIND-4, FIND-7).
fn make_find_list(app: &mut App, cmds: &mut Commands) {
    let recent = app.state.recent.iter().map(|o| {
        let path = app.cfg.root.join(&o.path);
        let there = app.docs.is_there(&path);
        (path, o.at, there)
    });
    let recent = recent.collect();
    let notes = app.docs.titles();
    let open = app.docs.library_view().current.cloned();
    // The recent files past the places that zendo keeps sort after the others, by their place (FIND-61).
    find_msg(
        app,
        cmds,
        FindMsg::List {
            recent,
            notes,
            open,
            places: RECENT,
        },
    );
}

/// After `?` in Notes mode: the panel closes, and the agent is asked about all notes (FIND-41).
fn ask_all(app: &mut App, cmds: &mut Commands, q: String) {
    close_find(app, cmds);
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Mode(Mode::Read)));
    modes::look_msg(app, cmds, look::Msg::close());
    events::agent_msg(
        app,
        cmds,
        agent::Msg::View(ViewMsg::Pin(ALL_KEY.to_string())),
    );
    chat::open_panel(app, cmds);
    chat::ask(app, cmds, q, ALL_KEY.into());
}

/// `enter` on a file: the panel closes, and the file opens in the note pane in read mode at the
/// line of the match, as a move of the history (FIND-11, HIST-2).
fn open_found(app: &mut App, cmds: &mut Commands, path: PathBuf, line: Option<usize>) {
    close_find(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::Terms(terms_io::Msg::View(None)));
    let from = jumps::here(app);
    files::open_file(app, cmds, path.clone());
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Mode(Mode::Read)));
    app.focus = Focus::Note;
    if let Some(line) = line {
        files::when_open(app, cmds, Place::Line(line));
    }
    jumps::opened(app, cmds, from, &path, line);
    track_recent(app, cmds);
}
