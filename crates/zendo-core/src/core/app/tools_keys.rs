//! The chat tools under the chat input at the root (docs/zendo/chat-tools.md): the tool `open
//! document`, the cursor on the tools, and their keys (TOOLS-1 to TOOLS-16). The model is the
//! composer of the session; the parent tells it which document is open and how many tools show.
//! The document of the tool is the one of the note pane, as the screen shows it when a question
//! goes: a float over it does not change it, and the draw, the keys and the send take the same one
//! (TOOLS-16). Its id is its path in the repository without the worktree, so a checkout of its own
//! for the session does not change it (TOOLS-5).
use super::{ALL_KEY, App, Commands, NEW_KEY, Pass, Path, PathBuf, SESSIONS};
use crate::core::agent;
use crate::core::app::{events, info, side_info, version};
use crate::keys;
use std::iter;

/// The number of the chat tools that show: the tool `open document`, or none (TOOLS-1).
pub fn count(app: &App) -> usize {
    usize::from(doc_id(app).is_some())
}

/// The tool with the cursor, while the tools show (TOOLS-7, TOOLS-11).
pub fn cursor(app: &App) -> Option<usize> {
    app.agent
        .tools_cursor(side_info::input_slot(app))
        .filter(|_| count(app) > 0)
}

/// The tool `open document`: Some(true) for `[x]`, Some(false) for `[ ]`, None while it does not
/// show (TOOLS-1, TOOLS-3).
pub fn doc_line(app: &App) -> Option<bool> {
    let id = doc_id(app)?;
    Some(app.agent.doc_selected(side_info::input_slot(app), &id))
}

/// The tool `open document` after a click on it (`toggle`), or after each message: the tools get
/// the open document and the count of the tools that show, and decide (TOOLS-2, TOOLS-4,
/// TOOLS-11).
pub(in crate::core) fn doc_msg(app: &mut App, cmds: &mut Commands, toggle: bool) {
    let slot = side_info::input_slot(app);
    if toggle {
        return doc_id(app)
            .into_iter()
            .for_each(|id| events::agent_msg(app, cmds, agent::Msg::tools_toggle(slot, id)));
    }
    let msg = agent::Msg::tools_sync(slot, opened(app), count(app));
    events::agent_msg(app, cmds, msg);
}

/// The user selected the open document in the input that shows: the question goes with it, also
/// a `/side`, `/btw` or `/fork` question, where the tool does not show (TOOLS-3).
pub(in crate::core) fn chosen(app: &App) -> bool {
    open_doc(app).is_some_and(|id| app.agent.doc_selected(side_info::input_slot(app), &id))
}

/// A click, on the tool or elsewhere: the tools decide where the cursor goes (TOOLS-4, PANES-46).
pub(in crate::core) fn click(app: &mut App, cmds: &mut Commands, on_tool: bool) {
    let msg = agent::Msg::tools_click(side_info::input_slot(app), on_tool);
    events::agent_msg(app, cmds, msg);
}

/// `down` on the last row of the chat input: the tools get the count of the tools that show
/// (TOOLS-6).
pub(in crate::core) fn enter(app: &mut App, cmds: &mut Commands) {
    let msg = agent::Msg::tools_enter(side_info::input_slot(app), count(app));
    events::agent_msg(app, cmds, msg);
}

/// A key while the cursor is on the tools: the tools decide it with the count of the tools and the
/// open document of the tool (TOOLS-4, TOOLS-7 to TOOLS-9).
pub(in crate::core) fn key_tools(app: &mut App, cmds: &mut Commands, act: Option<keys::ToolsAct>) {
    let slot = side_info::input_slot(app);
    let msg = agent::Msg::tools_key(slot, act, count(app), doc_id(app));
    events::agent_msg(app, cmds, msg);
}

/// The file or folder `old` has the name `new` now: the choice of the inputs of each session whose
/// checkout holds it follows it, and of the tabs of that session; a note that shows as it is
/// (SPEC-11) has its full path as its id (TOOLS-5, TOOLS-15).
pub(in crate::core) fn moved(app: &mut App, cmds: &mut Commands, old: &Path, new: &Path) {
    let (at, to) = (app.cfg.root.join(old), app.cfg.root.join(new));
    let keys = (version::doc_key(app, old), version::doc_key(app, new));
    for (slot, (old, new)) in holding(app, &at)
        .into_iter()
        .map(|s| (s, keys.clone()))
        .chain([(
            side_info::input_slot(app),
            (at.display().to_string(), to.display().to_string()),
        )])
    {
        events::agent_msg(app, cmds, agent::Msg::tools_moved(slot, old, new));
    }
}

/// The first save of a new note of the note pane: its choice goes with it to its file, in each
/// input that holds it (TOOLS-5).
pub(in crate::core) fn first_save(app: &mut App, cmds: &mut Commands, new: bool, path: &Path) {
    let key = version::doc_key(app, path);
    for slot in holding(app, &app.cfg.root.join(path))
        .into_iter()
        .filter(|_| new)
    {
        let msg = agent::Msg::tools_moved(slot, NEW_KEY.to_string(), key.clone());
        events::agent_msg(app, cmds, msg);
    }
}

/// The inputs of the sessions whose checkout holds the path `at`, and of their tabs.
fn holding(app: &App, at: &Path) -> Vec<usize> {
    let tabs = |s: usize| {
        app.agent
            .sides()
            .of(s)
            .iter()
            .map(|side| side.input())
            .collect::<Vec<_>>()
    };
    let sessions = (0..SESSIONS).filter(|s| version::holds(app, *s, at));
    sessions
        .flat_map(|s| iter::once(s).chain(tabs(s)))
        .collect()
}

/// The open document of the question; None while the tool does not show: all notes, a slash
/// command, no document (TOOLS-1).
fn doc_id(app: &App) -> Option<String> {
    let scope = info::scope(app, Pass::Screen);
    let slash = app
        .agent
        .input_text(side_info::input_slot(app))
        .starts_with('/');
    open_doc(app).filter(|_| scope != ALL_KEY && !slash)
}

/// The open document while its text is there, in the checkout of the session; a new note of the
/// note pane that is not saved yet is one document.
fn open_doc(app: &App) -> Option<String> {
    let id = opened(app)?;
    let text = |p: &PathBuf| app.docs.body_of(&version::session_path(app, p)).is_some();
    (id == NEW_KEY || app.docs.library_view().current.is_some_and(text)).then_some(id)
}

/// The document of the note pane, also while its text is on its way: a reload of its text keeps
/// the choice (TOOLS-5, TOOLS-16).
fn opened(app: &App) -> Option<String> {
    if info::scope(app, Pass::Screen) == NEW_KEY {
        return Some(NEW_KEY.to_string());
    }
    let p = app.docs.library_view().current?;
    Some(if app.docs.as_is(p) {
        p.display().to_string()
    } else {
        version::doc_key(app, p)
    })
}
