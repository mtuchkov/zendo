//! The messages of the session view that waits and the messages of the group that the agent group
//! routes, built here, so that the agent group names no message of a child (COMP-2, COMP-5).
use super::Msg;
use super::chat_input::Msg as ChatMsg;
use super::{hold, images};
use crate::core::shared::agent::Command;
use std::path::PathBuf;
use std::time::Instant;

impl Msg {
    /// `ctrl-o` while the chat of agent session `n` answers (HANDOFF-1, HANDOFF-2).
    pub(in crate::core::agent) fn hold_start(n: usize, at: Instant) -> Msg {
        Msg::Hold(hold::Msg::Start { n, at })
    }

    /// `ctrl-o` in the waiting view: a second one within 5 s stops the turn (HANDOFF-4).
    pub(in crate::core::agent) fn hold_again(at: Instant) -> Msg {
        Msg::Hold(hold::Msg::Again(at))
    }

    /// The leave key, or a key of another session (HANDOFF-9, HANDOFF-10).
    pub(in crate::core::agent) fn hold_leave() -> Msg {
        Msg::Hold(hold::Msg::Leave)
    }

    /// The turn of agent session `n` ended (HANDOFF-3).
    pub(in crate::core::agent) fn hold_turn_ended(n: usize) -> Msg {
        Msg::Hold(hold::Msg::TurnEnded(n))
    }

    /// The time is `at`: a stopped turn that did not end within 5 s (HANDOFF-6).
    pub(in crate::core::agent) fn hold_tick(at: Instant) -> Msg {
        Msg::Hold(hold::Msg::Tick(at))
    }
}

/// The messages that the agent group routes to the conversation from a sibling.
impl Msg {
    /// The questions `parts` of the queue of agent session `session` go back into its chat input
    /// (CLAUDE-47).
    pub(in crate::core::agent) fn put_back(session: usize, parts: &[String]) -> Msg {
        Msg::Chat(ChatMsg::put_back(session, parts))
    }

    /// The slash commands of the agent for the chat inputs (CLAUDE-28).
    pub(in crate::core::agent) fn chat_commands(list: Vec<Command>) -> Msg {
        Msg::Chat(ChatMsg::Commands(list))
    }

    /// The tab whose chat input is the slot `input` went, and its input with it (ASIDE-12).
    pub(in crate::core::agent) fn chat_forget(input: usize) -> Msg {
        Msg::Chat(ChatMsg::Forget(input))
    }

    /// The text `text` of the throwaway session `key` that names an image (CLAUDE-38).
    pub(in crate::core::agent) fn image_text(key: String, text: String) -> Msg {
        Msg::Images(images::Msg::Text { key, text })
    }

    /// The throwaway session `key` that names an image ended; `ok`: with no error (CLAUDE-38).
    pub(in crate::core::agent) fn image_ended(key: String, ok: bool) -> Msg {
        Msg::Images(images::Msg::Ended { key, ok })
    }

    /// The light model answered `answer` for the name of the image at `path` (CLAUDE-37).
    pub(in crate::core::agent) fn image_answer(path: PathBuf, answer: String) -> Msg {
        Msg::Images(images::Msg::Answer { path, answer })
    }

    /// No light model answered for the name of the image at `path` (CLAUDE-38).
    pub(in crate::core::agent) fn image_unasked(path: PathBuf) -> Msg {
        Msg::Images(images::Msg::Unasked(path))
    }
}
