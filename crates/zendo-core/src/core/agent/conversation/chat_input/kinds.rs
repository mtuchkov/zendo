//! The messages of the chat pane for one agent session, each built from the message of its kind:
//! the changes of the input, its edits, and its chip window (COMP-5). The pane knows how each kind
//! goes into its message, so its parent names no message of the input.
use super::Msg;
use super::composer::composer_edit::EditMsg;
use super::composer::composer_msg::Msg as ComposerMsg;
use super::composer::window;
use crate::keys::{ChipAct, ToolsAct};

impl From<(usize, ComposerMsg)> for Msg {
    fn from((session, msg): (usize, ComposerMsg)) -> Msg {
        Msg::Input { session, msg }
    }
}

impl From<(usize, EditMsg)> for Msg {
    fn from((session, msg): (usize, EditMsg)) -> Msg {
        Msg::Edit { session, msg }
    }
}

impl From<(usize, window::Msg)> for Msg {
    fn from((session, msg): (usize, window::Msg)) -> Msg {
        Msg::Window { session, msg }
    }
}

impl Msg {
    /// The questions `parts` go back into the input of agent session `session` (CLAUDE-47).
    pub fn put_back(session: usize, parts: &[String]) -> Msg {
        let msg = ComposerMsg::PutBack(parts.join("\n"));
        Msg::Input { session, msg }
    }

    // The chip window and the chat tools of the input (CLAUDE-50, CLAUDE-51, TOOLS-2 to TOOLS-11).
    /// The key `act` of the chip window of the input of agent session `session`, with a page of
    /// `page` rows of `width` cells (CLAUDE-50).
    pub fn chip_key(session: usize, act: Option<ChipAct>, page: usize, width: usize) -> Msg {
        Msg::from((session, window::Msg::Key { act, page, width }))
    }

    /// The wheel moves the scroll of the chip window by `rows` rows of `width` cells (CLAUDE-50).
    pub fn chip_scroll(session: usize, rows: isize, width: usize) -> Msg {
        Msg::from((session, window::Msg::ScrollRows { rows, width }))
    }

    /// `esc` closes the chip window (CLAUDE-51).
    pub fn chip_close(session: usize) -> Msg {
        Msg::from((session, window::Msg::Close))
    }

    /// A click on the chip `label` of the input; the second one of a double-click opens it.
    pub fn chip_click(session: usize, label: String) -> Msg {
        Msg::from((session, window::Msg::ClickChip { label }))
    }

    /// A click on a chip of a message; the second one of a double-click opens it (CLAUDE-63).
    pub fn chip_click_message(session: usize, content: String) -> Msg {
        Msg::from((session, window::Msg::ClickMessage { content }))
    }

    /// Show the text `lines` that is no chip in the chip window, under `label` (INTER-15).
    pub fn chip_show(session: usize, label: String, lines: Vec<String>) -> Msg {
        Msg::from((session, window::Msg::Show { label, lines }))
    }

    /// `down` on the last row of the input: the cursor goes to the first of the `count` chat tools
    /// (TOOLS-6).
    pub fn tools_enter(session: usize, count: usize) -> Msg {
        Msg::from((session, window::Msg::tools_enter(count)))
    }

    /// The key `act` on the `count` chat tools; `doc`: the open document of the tool (TOOLS-4,
    /// TOOLS-7 to TOOLS-9).
    pub fn tools_key(
        session: usize,
        act: Option<ToolsAct>,
        count: usize,
        doc: Option<String>,
    ) -> Msg {
        Msg::from((session, window::Msg::tools_key(act, count, doc)))
    }

    /// A click, on the tool or elsewhere (TOOLS-4, PANES-46).
    pub fn tools_click(session: usize, on_tool: bool) -> Msg {
        Msg::from((session, window::Msg::tools_click(on_tool)))
    }

    /// The open document is `id`, and `count` chat tools show (TOOLS-2, TOOLS-11).
    pub fn tools_sync(session: usize, id: Option<String>, count: usize) -> Msg {
        Msg::from((session, window::Msg::tools_sync(id, count)))
    }

    /// A click on the tool `open document` of the document `id` (TOOLS-4).
    pub fn tools_toggle(session: usize, id: String) -> Msg {
        Msg::from((session, window::Msg::tools_toggle(id)))
    }

    /// The file or folder `old` has the name `new` now: the choice of a document follows (TOOLS-5).
    pub fn tools_moved(session: usize, old: String, new: String) -> Msg {
        Msg::from((session, window::Msg::tools_moved(old, new)))
    }
}
