//! The messages of the chat inputs and of the pasted images, built here, so that the agent group
//! names no message of a child of the conversation (COMP-2, COMP-5).
use super::Msg;
use super::chat_input::{Msg as ChatMsg, News};
use super::images;
use crate::core::shared::state::InputDraft;
use std::collections::BTreeMap;
use std::path::PathBuf;

impl Msg {
    /// A message of the chat input of one agent session, of its kind: the changes, the edits or
    /// the chip window, with the session (`chat_input::kinds`).
    pub(in crate::core::agent) fn chat(msg: impl Into<ChatMsg>) -> Msg {
        Msg::Chat(msg.into())
    }

    /// The drafts of the chat inputs that the state file kept, by agent session (ADR 0011).
    pub(in crate::core::agent) fn chat_load(drafts: BTreeMap<usize, InputDraft>) -> Msg {
        Msg::Chat(ChatMsg::Load(drafts))
    }

    /// A tick of the clock: a draft that changed goes to the state file in time (ADR 0011).
    pub(in crate::core::agent) fn chat_tick() -> Msg {
        Msg::Chat(ChatMsg::Tick)
    }

    /// The drafts go to the state file now, as at the quit (ADR 0011).
    pub(in crate::core::agent) fn chat_save() -> Msg {
        Msg::Chat(ChatMsg::Save)
    }

    /// The text `text` came from the clipboard into the chat input that has the keys (CLAUDE-16).
    pub(in crate::core::agent) fn chat_pasted(text: String) -> Msg {
        Msg::Chat(ChatMsg::Pasted(text))
    }

    /// The user pasted the image at `path`: the group chooses how its name is asked (CLAUDE-37,
    /// CLAUDE-39).
    pub(in crate::core::agent) fn image_pasted(path: PathBuf) -> Msg {
        Msg::Images(images::Msg::Pasted(path))
    }
}

/// What the runtime tells the chat inputs (COMP-6).
impl Msg {
    /// The news `news` of a command of the chat inputs.
    pub(in crate::core::agent) fn chat_news(news: News) -> Msg {
        Msg::Chat(ChatMsg::News(news))
    }
}
