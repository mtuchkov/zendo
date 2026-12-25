//! The messages of the chat pane for one agent session, each built from the message of its kind:
//! the changes of the input, its edits, and its chip window (COMP-5). The pane knows how each kind
//! goes into its message, so its parent names no message of the input.
use super::Msg;
use super::composer::composer_edit::EditMsg;
use super::composer::composer_msg::Msg as ComposerMsg;
use super::composer::window;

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
}
