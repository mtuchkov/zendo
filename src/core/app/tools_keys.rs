//! The chat tools under the chat input at the root (docs/zendo/chat-tools.md): the tool `open
//! document`, the cursor on the tools, and their keys (TOOLS-1 to TOOLS-16). The model is the
//! composer of the session; the parent tells it which document is open and how many tools show.
//! The document of the tool is the one of the note pane, as the screen shows it when a question
//! goes: a float over it does not change it, and the draw, the keys and the send take the same one
//! (TOOLS-16). Its id is its path in the repository without the worktree, so a checkout of its own
//! for the session does not change it (TOOLS-5).
use super::{ALL_KEY, App, Commands, NEW_KEY, Pass, Path, PathBuf, SESSIONS};
use crate::core::chat_input::tools::Msg;

/// The number of the chat tools that show: the tool `open document`, or none (TOOLS-1).
pub fn count(app: &App) -> usize {
    usize::from(doc_id(app).is_some())
}

/// The tool with the cursor, while the tools show (TOOLS-7, TOOLS-11).
pub fn cursor(app: &App) -> Option<usize> {
    crate::core::app::info::composer(app)
        .tools()
        .cursor()
        .filter(|_| count(app) > 0)
}

/// The tool `open document`: Some(true) for `[x]`, Some(false) for `[ ]`, None while it does not
/// show (TOOLS-1, TOOLS-3).
pub fn doc_line(app: &App) -> Option<bool> {
    let id = doc_id(app)?;
    Some(
        crate::core::app::info::composer(app)
            .tools()
            .doc_selected(&id),
    )
}

fn tools_msg(app: &mut App, cmds: &mut Commands, msg: Msg) {
    super::chip_msg(
        app,
        cmds,
        crate::core::app::side_info::input_slot(app),
        crate::core::chat_input::window::Msg::Tools(msg),
    );
}

/// The tool `open document` after a click or a key on it (`toggle`), or after each message: another
/// document, or no document, ends the choice, and the cursor leaves tools that do not show
/// (TOOLS-2, TOOLS-4, TOOLS-11).
pub(crate) fn doc_msg(app: &mut App, cmds: &mut Commands, toggle: bool) {
    if toggle {
        return doc_id(app)
            .into_iter()
            .for_each(|id| tools_msg(app, cmds, Msg::ToggleDoc { id }));
    }
    tools_msg(app, cmds, Msg::SyncDoc { id: opened(app) });
    if count(app) == 0
        && crate::core::app::info::composer(app)
            .tools()
            .cursor()
            .is_some()
    {
        tools_msg(app, cmds, Msg::Leave);
    }
}

/// The user selected the open document in the input that shows: the question goes with it, also
/// a `/side`, `/btw` or `/fork` question, where the tool does not show (TOOLS-3).
pub(crate) fn chosen(app: &App) -> bool {
    open_doc(app).is_some_and(|id| {
        crate::core::app::info::composer(app)
            .tools()
            .doc_selected(&id)
    })
}

/// A click: on the tool, the cursor stays where it is; elsewhere, the cursor leaves the tools, so
/// that the keys go where the click put the focus (TOOLS-4, PANES-46).
pub(crate) fn click(app: &mut App, cmds: &mut Commands, on_tool: bool) {
    if !on_tool
        && crate::core::app::info::composer(app)
            .tools()
            .cursor()
            .is_some()
    {
        tools_msg(app, cmds, Msg::Leave);
    }
}

/// `down` on the last row of the chat input: the cursor goes to the first tool, when one shows
/// (TOOLS-6).
pub(crate) fn enter(app: &mut App, cmds: &mut Commands) {
    if count(app) > 0 {
        tools_msg(app, cmds, Msg::Enter);
    }
}

/// A key while the cursor is on the tools. Each tool is on a line of its own, so `left` and
/// `right` have no tool to go to; the only tool is a checkbox, which needs no confirmation
/// (TOOLS-4, TOOLS-7 to TOOLS-9).
pub(crate) fn key_tools(app: &mut App, cmds: &mut Commands, act: Option<crate::keys::ToolsAct>) {
    use crate::keys::ToolsAct;
    let count = count(app);
    let msg = match act {
        Some(ToolsAct::Up) => Msg::Step {
            by: -1,
            count,
            out: true,
        },
        Some(ToolsAct::Down) => Msg::Step {
            by: 1,
            count,
            out: false,
        },
        Some(ToolsAct::Back) => Msg::Leave,
        Some(ToolsAct::Toggle | ToolsAct::Confirm) => return doc_msg(app, cmds, true),
        Some(ToolsAct::Left | ToolsAct::Right) | None => return,
    };
    tools_msg(app, cmds, msg);
}

/// The file or folder `old` has the name `new` now: the choice of the inputs of each session whose
/// checkout holds it follows it, and of the tabs of that session; a note that shows as it is
/// (SPEC-11) has its full path as its id (TOOLS-5, TOOLS-15).
pub(crate) fn moved(app: &mut App, cmds: &mut Commands, old: &Path, new: &Path) {
    let (at, to) = (app.cfg.root.join(old), app.cfg.root.join(new));
    let keys = (
        crate::core::app::version::doc_key(app, old),
        crate::core::app::version::doc_key(app, new),
    );
    for (slot, (old, new)) in holding(app, &at)
        .into_iter()
        .map(|s| (s, keys.clone()))
        .chain([(
            crate::core::app::side_info::input_slot(app),
            (at.display().to_string(), to.display().to_string()),
        )])
    {
        super::chip_msg(
            app,
            cmds,
            slot,
            crate::core::chat_input::window::Msg::Tools(Msg::Moved { old, new }),
        );
    }
}

/// The first save of a new note of the note pane: its choice goes with it to its file, in each
/// input that holds it (TOOLS-5).
pub(crate) fn first_save(app: &mut App, cmds: &mut Commands, new: bool, path: &Path) {
    let key = crate::core::app::version::doc_key(app, path);
    for slot in holding(app, &app.cfg.root.join(path))
        .into_iter()
        .filter(|_| new)
    {
        super::chip_msg(
            app,
            cmds,
            slot,
            crate::core::chat_input::window::Msg::Tools(Msg::Moved {
                old: NEW_KEY.to_string(),
                new: key.clone(),
            }),
        );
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
    let sessions = (0..SESSIONS).filter(|s| crate::core::app::version::holds(app, *s, at));
    sessions
        .flat_map(|s| std::iter::once(s).chain(tabs(s)))
        .collect()
}

/// The open document of the question; None while the tool does not show: all notes, a slash
/// command, no document (TOOLS-1).
fn doc_id(app: &App) -> Option<String> {
    let scope = crate::core::app::info::scope(app, Pass::Screen);
    let slash = crate::core::app::info::composer(app)
        .input()
        .text()
        .starts_with('/');
    open_doc(app).filter(|_| scope != ALL_KEY && !slash)
}

/// The open document while its text is there, in the checkout of the session; a new note of the
/// note pane that is not saved yet is one document.
fn open_doc(app: &App) -> Option<String> {
    let id = opened(app)?;
    let text = |p: &PathBuf| {
        app.docs
            .body_of(&crate::core::app::version::session_path(app, p))
            .is_some()
    };
    (id == NEW_KEY || app.docs.library_view().current.is_some_and(text)).then_some(id)
}

/// The document of the note pane, also while its text is on its way: a reload of its text keeps
/// the choice (TOOLS-5, TOOLS-16).
fn opened(app: &App) -> Option<String> {
    if crate::core::app::info::scope(app, Pass::Screen) == NEW_KEY {
        return Some(NEW_KEY.to_string());
    }
    let p = app.docs.library_view().current?;
    Some(if app.docs.as_is(p) {
        p.display().to_string()
    } else {
        crate::core::app::version::doc_key(app, p)
    })
}
