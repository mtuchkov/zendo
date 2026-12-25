//! The conversation of the agent pillar, a group of the agent group (COMP-1, COMP-8): the chat
//! inputs, the session view that waits for the end of a turn, and the names of pasted images. The
//! group routes what one child tells another; what needs a sibling or the root goes up as plain
//! data (COMP-3, COMP-7), and the agent group routes it.
pub(in crate::core::agent) mod chat_input;
mod chat_msgs;
pub(in crate::core::agent) mod hold;
pub(in crate::core::agent) mod images;
mod inputs;
mod msgs;
mod out;
mod reads;
mod said;

pub use out::Out;

use crate::core::shared::At;
use chat_input::{ChatPane, Msg as ChatMsg};
use hold::Hold;
use images::ImageNames;

/// The models of the conversation.
#[derive(Default)]
pub struct Conversation {
    /// The pasted images that the name model names (CLAUDE-37).
    images: ImageNames,
    /// The chat input of each agent session: what goes into its next question (ADR 0011).
    chat: ChatPane,
    /// `ctrl-o` while the chat answers: the session view waits for the end of the turn (HANDOFF-1).
    hold: Option<Hold>,
}

/// A message of the conversation: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    Images(images::Msg),
    Hold(hold::Msg),
    /// A message of the chat inputs: the drafts, and the changes, the edits and the chip window of
    /// the input of an agent session.
    Chat(ChatMsg),
}

impl Conversation {
    /// The message goes to its child; what one child tells another stays in the group, the rest
    /// goes up as plain data. `at`: the time of the message (MSG-3).
    pub(in crate::core::agent) fn update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        match msg {
            Msg::Images(msg) => {
                let outs = self.images.update(msg);
                outs.into_iter()
                    .flat_map(|o| self.image_said(o, at))
                    .collect()
            }
            Msg::Hold(msg) => said::hold_said(hold::update(&mut self.hold, msg)),
            Msg::Chat(msg) => self.chat_msg(msg, at),
        }
    }

    /// A message of the chat inputs; what they tell goes up.
    fn chat_msg(&mut self, msg: ChatMsg, at: At) -> Vec<Out> {
        let outs = self.chat.update(msg, at);
        outs.into_iter().filter_map(said::chat_said).collect()
    }
}

#[cfg(test)]
#[path = "conversation_tests.rs"]
mod tests;
