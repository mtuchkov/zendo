//! Find (find.md, find-modes.md, find-background.md, find-regex.md): the panel, its modes and keys;
//! the worker searches off the UI thread (ADR 0017), and `find_list.rs` makes the lists.
use super::*;
use crate::docs::grep::{self, Out};
pub use find_list::FindMode;

#[path = "find_list.rs"]
pub(crate) mod find_list;

#[path = "find_model.rs"]
mod model;
pub(crate) use model::{RECENT, find_msg};
pub use model::{Find, FindItem};
pub use find_msg::{Msg as FindMsg, Out as FindOut};

/// `alt-/`, `/`: open the find panel in Docs mode, with the selected text as the query
/// (FIND-1, FIND-15, FIND-19, FIND-22, FIND-27).
pub fn open_find(app: &mut App, cmds: &mut Commands) {
    if app.overlays.has(Overlay::Find) {
        return;
    }
    track_recent(app, cmds);
    // The recent files can be gone: the look tells, and the list follows its answer.
    crate::core::app::files::look_now(app, cmds);
    let seed = crate::core::app::selection::find_seed(app);
    if app.docs.writer().mode() == Mode::Write {
        crate::core::app::files::save(app, cmds);
    }
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Hold(crate::core::hold::Msg::Leave));
    let view = app.agent.cli().view();
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(None)));
    let roots: Vec<PathBuf> = std::iter::once(app.cfg.root.clone()).chain(crate::core::app::info::repo_notes_outside(app)).collect();
    let patterns = id_patterns(app);
    // The syntax plugins are the folder `syntaxes` beside the config (FIND-50).
    let plugins = app.cfg.user_config.parent().filter(|d| !d.as_os_str().is_empty()).map_or_else(crate::text::highlight::plugin_dir, |d| d.join("syntaxes"));
    app.overlays.update(overlays::Msg::Open(Overlay::Find));
    app.find_back = Some((app.focus, view));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Open { seed, patterns, roots: (roots, find_list::notes_dirs(app)), plugins, settings: (app.cfg.user_config.clone(), app.cfg.agent_env.profile.clone()) }));
}

/// The first open of the find panel has the rules of `[find]` of the start; each walk reads them
/// again (FIND-52, FIND-57).
pub(crate) fn start_rules(app: &mut App, cmds: &mut Commands, user: &crate::setup::config::UserConfig) {
    let rules = crate::docs::find_rules::FindRules::of(&user.find.clone().unwrap_or_default());
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Rules(Box::new(rules))));
}

/// `esc`: the screen as it was under the panel (FIND-12).
pub(crate) fn close_find(app: &mut App, cmds: &mut Commands) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Close));
}

/// A key in the find panel: the keys of `[list]`, then the field; `esc` is fixed (PANES-48).
pub(crate) fn key_find(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    let msg = match (k.code, app.keys.get::<crate::keys::ListAct>(&k)) {
        (KeyCode::Esc, _) => FindMsg::Close,
        (_, Some(crate::keys::ListAct::Open)) => return find_enter(app, cmds),
        (_, Some(crate::keys::ListAct::Down)) => FindMsg::Move { down: true },
        (_, Some(crate::keys::ListAct::Up)) => FindMsg::Move { down: false },
        (_, Some(crate::keys::ListAct::NextMode)) => FindMsg::Mode { back: false },
        (_, Some(crate::keys::ListAct::PrevMode)) => FindMsg::Mode { back: true },
        (_, Some(crate::keys::ListAct::Regex)) => FindMsg::Regex,
        (_, Some(crate::keys::ListAct::Sort)) => FindMsg::Sort,
        _ if crate::core::app::field_keys::field_key(app, cmds, &k, crate::core::docs::FieldAt::Find) == Some(true) => FindMsg::Run,
        _ => return,
    };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(msg));
}

/// `[.*]` or `alt-r`: the regular expression on or off (FIND-44).
pub fn toggle_find_regex(app: &mut App, cmds: &mut Commands) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Regex));
}

/// A click on the order button of the find panel, or on `[.*]` of the panel or of the filter of
/// the tree (FIND-44, FIND-59, FILES-67).
pub(crate) fn click_find_button(app: &mut App, cmds: &mut Commands, order: bool) {
    if order {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Sort));
    } else if app.overlays.has(Overlay::Find) {
        toggle_find_regex(app, cmds);
    } else {
        drop(super::tree::tree(app, cmds, crate::core::app::TreeMsg::FilterRegex));
    }
}

/// After a key or a tick: the file in the note pane is the most recent file, unless the float,
/// the preview of the tree or a session on the full screen shows (FIND-6).
pub(crate) fn track_recent(app: &mut App, cmds: &mut Commands) {
    crate::core::app::note_tabs::sync_active_tab(app, cmds);
    let shows = !app.picker.open() && app.docs.writer().float().is_none() && app.focus != Focus::Tree && app.agent.cli().view().is_none();
    let Some(path) = app.docs.files().current().cloned().filter(|_| shows) else { return };
    crate::core::app::version::track_session_doc(app, cmds, &path);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Seen(path)));
}

/// The file is the most recent one, and the state keeps it (FIND-4).
pub(crate) fn add_recent(app: &mut App, cmds: &mut Commands, path: &Path) {
    let rel = crate::core::app::info::rel(app, path);
    app.state.recent.retain(|o| o.path != rel);
    app.state.recent.insert(0, crate::setup::state::Opened { path: rel, at: app.now.local });
    app.state.recent.truncate(RECENT);
    crate::core::app::cmd::save_state(app, cmds);
}

/// A rename or a move in zendo keeps the place of the file in the recent files (FIND-8).
pub(crate) fn rename_recent(app: &mut App, cmds: &mut Commands, old: &str, new: &str) {
    // A file of a renamed folder follows it too (B4B-223).
    for o in app.state.recent.iter_mut() {
        o.path = crate::core::tabs::renamed(&o.path, old, new);
    }
    crate::core::app::cmd::save_state(app, cmds);
}

/// The open panel knows the size of its preview on the screen, and asks for the preview again
/// when the size is another one (LAYOUT-3).
pub(crate) fn fit_preview(app: &mut App, cmds: &mut Commands) {
    if !app.overlays.has(Overlay::Find) {
        return;
    }
    let (width, height) = crate::core::ui::find_preview_size(app, Pass::Front);
    if app.docs.files().find().preview_size() != Some((width, height)) {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::Fit { width, height }));
    }
}

/// What the find panel tells the root: commands for the worker, the list and the preview, the
/// screen under it, the most recent file.
pub(crate) fn find_said(app: &mut App, cmds: &mut Commands, out: FindOut) {
    match out {
        FindOut::Cmd(cmd) => cmds.push(Cmd::Find(cmd)),
        FindOut::List => crate::core::app::find::find_list::make_find_list(app, cmds),
        FindOut::Preview { ticket, path, line, size: (width, height) } => cmds.push(Cmd::FindPreview { ticket, path, line, width, height }),
        FindOut::Titles(paths) => cmds.push(Cmd::FindMeta { paths }),
        FindOut::Cancel(ticket) => cmds.push(Cmd::Cancel(crate::core::app::Task::Preview, ticket)),
        FindOut::Back => {
            let (focus, view) = app.find_back.take().unwrap_or((app.focus, None));
            app.focus = focus;
            crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(view)));
            app.overlays.update(overlays::Msg::Close(Overlay::Find));
        }
        FindOut::Recent(path) => add_recent(app, cmds, &path),
        // The caller of the field reads it (`field_key`).
        FindOut::Typed(_) => {}
    }
}

/// The forms of a requirement ID: the `tag_patterns` of `project-structure.toml` that compile,
/// or the default when none is left (FIND-34, FIND-35).
fn id_patterns(app: &App) -> Vec<regex::Regex> {
    let set = app.docs.files().structure().and_then(|s| s.project.tag_patterns.clone());
    let ok: Vec<regex::Regex> = set.into_iter().flatten().filter_map(|p| regex::Regex::new(&p).ok()).collect();
    if ok.is_empty() { find_msg::default_ids() } else { ok }
}

/// `enter`: open the selected file in the note pane at the line of the match (FIND-11); after
/// `?` in Notes mode, ask the agent about all notes (FIND-41); on the last row that searches more,
/// search in the order of the paths and open no file (FIND-64, FIND-70).
fn find_enter(app: &mut App, cmds: &mut Commands) {
    if app.docs.files().find().on_more() {
        return crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(FindMsg::More));
    }
    if let Some(q) = app.docs.files().find().query().strip_prefix('?').map(|q| q.trim().to_string()) {
        if app.docs.files().find().mode() != FindMode::Notes {
            return;
        }
        close_find(app, cmds);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
        crate::core::app::modes::picker_msg(app, cmds, crate::core::picker::Msg::Close);
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Pin(ALL_KEY.to_string())));
        crate::core::app::chat::open_panel(app, cmds);
        return crate::core::app::chat::ask(app, cmds, q, ALL_KEY.into());
    }
    let Some(item) = app.docs.files().find().items().get(app.docs.files().find().sel()).cloned() else { return };
    close_find(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(None)));
    crate::core::app::files::open_file(app, cmds, item.path);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
    app.focus = Focus::Note;
    if let Some(line) = item.snippets.first().map(|s| s.line) {
        crate::core::app::files::when_open(app, cmds, Place::Line(line));
    }
    track_recent(app, cmds);
}
