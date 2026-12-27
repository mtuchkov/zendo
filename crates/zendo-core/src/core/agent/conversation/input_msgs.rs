//! The messages of a chat input of one agent session, built here from the data of each kind: its
//! changes, its edits, its chip window and its chat tools (COMP-5), so that the agent group and
//! the root name no message of a child of the conversation but the changes and the edits.
use super::Msg;
use super::chat_input::{ComposerMsg, EditMsg, Msg as ChatMsg};
use crate::keys::{ChipAct, ToolsAct};

impl Msg {
    /// A message of the chat input of agent session `session`: its changes.
    pub(in crate::core::agent) fn input(session: usize, msg: ComposerMsg) -> Msg {
        Msg::Chat((session, msg).into())
    }

    /// A message of the edits of the chat input of agent session `session`.
    pub(in crate::core::agent) fn edit(session: usize, msg: EditMsg) -> Msg {
        Msg::Chat((session, msg).into())
    }

    /// The key `act` of the chip window of the input of agent session `session`, with a page of
    /// `page` rows of `width` cells (CLAUDE-50).
    pub(in crate::core::agent) fn chip_key(
        session: usize,
        act: Option<ChipAct>,
        page: usize,
        width: usize,
    ) -> Msg {
        Msg::Chat(ChatMsg::chip_key(session, act, page, width))
    }

    /// The wheel moves the scroll of the chip window by `rows` rows of `width` cells (CLAUDE-50).
    pub(in crate::core::agent) fn chip_scroll(session: usize, rows: isize, width: usize) -> Msg {
        Msg::Chat(ChatMsg::chip_scroll(session, rows, width))
    }

    /// `esc` closes the chip window (CLAUDE-51).
    pub(in crate::core::agent) fn chip_close(session: usize) -> Msg {
        Msg::Chat(ChatMsg::chip_close(session))
    }

    /// A click on the chip `label` of the input; the second one of a double-click opens it.
    pub(in crate::core::agent) fn chip_click(session: usize, label: String) -> Msg {
        Msg::Chat(ChatMsg::chip_click(session, label))
    }

    /// A click on a chip of a message; the second one of a double-click opens it (CLAUDE-63).
    pub(in crate::core::agent) fn chip_click_message(session: usize, content: String) -> Msg {
        Msg::Chat(ChatMsg::chip_click_message(session, content))
    }

    /// Show the text `lines` that is no chip in the chip window, under `label` (INTER-15).
    pub(in crate::core::agent) fn chip_show(
        session: usize,
        label: String,
        lines: Vec<String>,
    ) -> Msg {
        Msg::Chat(ChatMsg::chip_show(session, label, lines))
    }

    /// `down` on the last row of the input: the cursor goes to the first of the `count` chat tools
    /// (TOOLS-6).
    pub(in crate::core::agent) fn tools_enter(session: usize, count: usize) -> Msg {
        Msg::Chat(ChatMsg::tools_enter(session, count))
    }

    /// The key `act` on the `count` chat tools; `doc`: the open document of the tool (TOOLS-4,
    /// TOOLS-7 to TOOLS-9).
    pub(in crate::core::agent) fn tools_key(
        session: usize,
        act: Option<ToolsAct>,
        count: usize,
        doc: Option<String>,
    ) -> Msg {
        Msg::Chat(ChatMsg::tools_key(session, act, count, doc))
    }

    /// A click, on the tool or elsewhere (TOOLS-4, PANES-46).
    pub(in crate::core::agent) fn tools_click(session: usize, on_tool: bool) -> Msg {
        Msg::Chat(ChatMsg::tools_click(session, on_tool))
    }

    /// The open document is `id`, and `count` chat tools show (TOOLS-2, TOOLS-11).
    pub(in crate::core::agent) fn tools_sync(
        session: usize,
        id: Option<String>,
        count: usize,
    ) -> Msg {
        Msg::Chat(ChatMsg::tools_sync(session, id, count))
    }

    /// A click on the tool `open document` of the document `id` (TOOLS-4).
    pub(in crate::core::agent) fn tools_toggle(session: usize, id: String) -> Msg {
        Msg::Chat(ChatMsg::tools_toggle(session, id))
    }

    /// The file or folder `old` has the name `new` now: the choice of a document follows (TOOLS-5).
    pub(in crate::core::agent) fn tools_moved(session: usize, old: String, new: String) -> Msg {
        Msg::Chat(ChatMsg::tools_moved(session, old, new))
    }
}
