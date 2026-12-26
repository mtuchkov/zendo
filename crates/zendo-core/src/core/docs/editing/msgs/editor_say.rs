//! The messages of the mark of "say it here" of the editor that the root sends, built here so that
//! it names no message of a child of the group (COMP-5, step S6; NOTE-25).
use crate::core::docs::editing::Msg;
use crate::core::docs::editing::editor;
use crate::core::shared::edit_mode::Say;

impl Msg {
    /// The arrow of "say it here" starts, or ends.
    pub(in crate::core::docs) fn editor_start_say(say: Say) -> Msg {
        Msg::Editor(editor::Msg::StartSay(say))
    }

    /// The message `EndSay` of the editor.
    pub(in crate::core::docs) fn editor_end_say() -> Msg {
        Msg::Editor(editor::Msg::EndSay)
    }

    /// The user sends a question from the chat input of the thread: the question of the arrow, if
    /// the arrow has none yet (NOTE-27).
    pub(in crate::core::docs) fn editor_say_sent(text: String) -> Msg {
        Msg::Editor(editor::Msg::SaySent(text))
    }

    /// The question that came to the thread `key` has the number `n` (RESP-1, NOTE-27).
    pub(in crate::core::docs) fn editor_say_numbered(key: String, n: usize) -> Msg {
        Msg::Editor(editor::Msg::SayNumbered { key, n })
    }

    /// The turn of the question `n` of the thread `key` ended: the turn of the question of the
    /// arrow ends the arrow (NOTE-27).
    pub(in crate::core::docs) fn editor_say_turn_ended(key: String, n: Option<usize>) -> Msg {
        Msg::Editor(editor::Msg::SayTurnEnded { key, n })
    }

    /// The questions `ns` of the thread `key` went back into the chat input: the arrow whose
    /// question is one of them takes the next question that the user sends (NOTE-27).
    pub(in crate::core::docs) fn editor_say_withdrawn(key: String, ns: Vec<usize>) -> Msg {
        Msg::Editor(editor::Msg::SayWithdrawn { key, ns })
    }
}
