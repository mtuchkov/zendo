//! The chat tools under the chat input at the root (docs/zendo/chat-tools.md): the tool `open
//! document`, the cursor on the tools, and their keys (TOOLS-1 to TOOLS-12). The model is the
//! composer of the session; the parent tells it which document is open and how many tools show.
use super::*;
use crate::core::chat_input::tools::Msg;

/// The number of the chat tools that show: the tool `open document`, or none (TOOLS-1).
pub fn count(app: &App, pass: Pass) -> usize {
    usize::from(doc_id(app, pass).is_some())
}

/// The tool with the cursor, while the tools show (TOOLS-7, TOOLS-11).
pub fn cursor(app: &App, pass: Pass) -> Option<usize> {
    crate::core::app::info::composer(app).tools().cursor().filter(|_| count(app, pass) > 0)
}

/// The tool `open document`: Some(true) for `[x]`, Some(false) for `[ ]`, None while it does not
/// show (TOOLS-1, TOOLS-3).
pub fn doc_line(app: &App, pass: Pass) -> Option<bool> {
    let id = doc_id(app, pass)?;
    Some(crate::core::app::info::composer(app).tools().doc_selected(&id))
}

fn tools_msg(app: &mut App, cmds: &mut Commands, msg: Msg) {
    super::chip_msg(app, cmds, crate::core::app::side_info::input_slot(app), crate::core::chat_input::window::Msg::Tools(msg));
}

/// The tool `open document` after a click or a key on it (`toggle`), or after each message: another
/// document, or no document, ends the choice, and the cursor leaves tools that do not show
/// (TOOLS-2, TOOLS-4, TOOLS-11).
pub(crate) fn doc_msg(app: &mut App, cmds: &mut Commands, toggle: bool) {
    if toggle {
        return doc_id(app, Pass::Front).into_iter().for_each(|id| tools_msg(app, cmds, Msg::ToggleDoc { id }));
    }
    tools_msg(app, cmds, Msg::SyncDoc { id: opened(app) });
    if count(app, Pass::Front) == 0 && crate::core::app::info::composer(app).tools().cursor().is_some() {
        tools_msg(app, cmds, Msg::Leave);
    }
}

/// The user selected the open document in the input that shows: the question goes with it, also
/// a `/side`, `/btw` or `/fork` question, where the tool does not show (TOOLS-3).
pub(crate) fn chosen(app: &App) -> bool {
    open_doc(app, Pass::Front).is_some_and(|id| crate::core::app::info::composer(app).tools().doc_selected(&id))
}

/// A click: on the tool, the cursor stays where it is; elsewhere, the cursor leaves the tools, so
/// that the keys go where the click put the focus (TOOLS-4, PANES-46).
pub(crate) fn click(app: &mut App, cmds: &mut Commands, on_tool: bool) {
    if !on_tool && crate::core::app::info::composer(app).tools().cursor().is_some() {
        tools_msg(app, cmds, Msg::Leave);
    }
}

/// `down` on the last row of the chat input: the cursor goes to the first tool, when one shows
/// (TOOLS-6).
pub(crate) fn enter(app: &mut App, cmds: &mut Commands) {
    if count(app, Pass::Front) > 0 {
        tools_msg(app, cmds, Msg::Enter);
    }
}

/// A key while the cursor is on the tools. Each tool is on a line of its own, so `left` and
/// `right` have no tool to go to; the only tool is a checkbox, which needs no confirmation
/// (TOOLS-4, TOOLS-7 to TOOLS-9).
pub(crate) fn key_tools(app: &mut App, cmds: &mut Commands, act: Option<crate::keys::ToolsAct>) {
    use crate::keys::ToolsAct;
    let count = count(app, Pass::Front);
    let msg = match act {
        Some(ToolsAct::Up) => Msg::Step { by: -1, count, out: true },
        Some(ToolsAct::Down) => Msg::Step { by: 1, count, out: false },
        Some(ToolsAct::Back) => Msg::Leave,
        Some(ToolsAct::Toggle | ToolsAct::Confirm) => return doc_msg(app, cmds, true),
        Some(ToolsAct::Left | ToolsAct::Right) | None => return,
    };
    tools_msg(app, cmds, msg);
}

/// The open document of the question; None while the tool does not show: all notes, a slash
/// command, no document (TOOLS-1).
fn doc_id(app: &App, pass: Pass) -> Option<String> {
    let scope = crate::core::app::info::scope(app, pass);
    let slash = crate::core::app::info::composer(app).input().text().starts_with('/');
    open_doc(app, pass).filter(|_| scope != ALL_KEY && !slash)
}

/// The open document: its file in the checkout of the session, while its text is there; a new
/// note that is not saved yet is one document.
fn open_doc(app: &App, pass: Pass) -> Option<String> {
    let id = opened_in(app, pass)?;
    (id == NEW_KEY || app.docs.files().body_of(Path::new(&id)).is_some()).then_some(id)
}

/// The document that is open, also while its text is on its way: a reload of its text keeps the
/// choice (TOOLS-5).
fn opened(app: &App) -> Option<String> {
    opened_in(app, Pass::Front)
}

fn opened_in(app: &App, pass: Pass) -> Option<String> {
    if crate::core::app::info::scope(app, pass) == NEW_KEY {
        return Some(NEW_KEY.to_string());
    }
    app.docs.files().current().map(|p| crate::core::app::version::session_path(app, p).display().to_string())
}
