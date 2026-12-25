//! The conversation of the agent pillar, a group of the agent group (COMP-1, COMP-8): the chat
//! threads, the view of the chat pane, the chat inputs, the session view that waits for the end of
//! a turn, and the names of pasted images. The group routes what one child tells another; what
//! needs a sibling group or the root goes up as plain data (COMP-3, COMP-7), and the agent group
//! routes it.
pub(in crate::core::agent) mod chat_input;
mod chat_msgs;
pub(in crate::core::agent) mod hold;
pub(in crate::core::agent) mod images;
mod input_msgs;
mod inputs;
mod msgs;
mod out;
mod reads;
mod said;
mod thread_msgs;
pub(in crate::core::agent) mod transcript;
mod view_msgs;

pub use out::Out;
// What the root builds or reads of a chat input and of the session view that waits, which the
// agent group gives on (COMP-5): the changes and the edits of an input, the rows of the `@`
// suggestions, the label of a chip as it shows, and the prompt after a stop (HANDOFF-5).
pub use chat_input::composer::shown_chip;
pub use chat_input::{AT_ROWS, ComposerMsg, EditMsg};
pub use hold::CONTINUE;
// The threads and the rows of the chat view, which the agent group reads and gives on: the root
// reads the threads, and the view draws the rows (VIEW-1, MODEL-7, step S6).
pub(in crate::core::agent) use transcript::lay::Known;
pub use transcript::{Drawn, Shown, Thread, Threads};

/// The rows of a thread for the view of the root, which the agent group gives on: the rows after
/// its items, the time of a step and the chips of a message (VIEW-1, MODEL-7).
pub(in crate::core::agent) mod lay {
    pub(in crate::core) use super::transcript::lay::after::{quiet_at, room_ends_at, spin};
    pub(in crate::core) use super::transcript::lay::chips::chip_inks;
}

use crate::core::shared::At;
use chat_input::{ChatPane, Msg as ChatMsg};
use hold::Hold;
use images::ImageNames;
use transcript::{ChatView, ViewMsg};

/// The models of the conversation.
#[derive(Default)]
pub struct Conversation {
    /// The pasted images that the name model names (CLAUDE-37).
    images: ImageNames,
    /// The chat threads: their items, turns and queues.
    threads: Threads,
    /// The view of the chat pane: shown, the pinned thread, the transcript cursor, the scroll.
    view: ChatView,
    /// The chat input of each agent session: what goes into its next question (ADR 0011).
    chat: ChatPane,
    /// `ctrl-o` while the chat answers: the session view waits for the end of the turn (HANDOFF-1).
    hold: Option<Hold>,
}

/// A message of the conversation: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    Images(images::Msg),
    Transcript(transcript::Msg),
    Hold(hold::Msg),
    View(ViewMsg),
    /// A message of the chat inputs: the drafts, and the changes, the edits and the chip window of
    /// the input of an agent session.
    Chat(ChatMsg),
}

impl Conversation {
    /// The message goes to its child; what one child tells another stays in the group, the rest
    /// goes up as plain data. `at`: the time of the message (MSG-3).
    pub(in crate::core::agent) fn update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        let mut out = Vec::new();
        self.route(msg, at, &mut out);
        out
    }

    fn route(&mut self, msg: Msg, at: At, out: &mut Vec<Out>) {
        match msg {
            Msg::Images(msg) => {
                let outs = self.images.update(msg);
                outs.into_iter().for_each(|o| self.image_said(o, at, out));
            }
            Msg::Transcript(msg) => {
                let outs = transcript::rounds::update(&mut self.view, &mut self.threads, msg, at);
                outs.into_iter()
                    .for_each(|o| self.transcript_said(o, at, out));
            }
            Msg::Hold(msg) => said::hold_said(hold::update(&mut self.hold, msg), out),
            Msg::View(msg) => {
                let (said, told) =
                    transcript::view_rounds::update(&mut self.view, &mut self.threads, msg, at);
                told.into_iter()
                    .for_each(|o| self.transcript_said(o, at, out));
                out.extend(said.into_iter().filter_map(said::view_said));
            }
            Msg::Chat(msg) => {
                let outs = self.chat.update(msg, at);
                out.extend(outs.into_iter().filter_map(said::chat_said));
            }
        }
    }

    /// The questions of the queue of agent session `session` go back into its chat input, also
    /// while another one is active (CLAUDE-47).
    fn put_back(&mut self, session: usize, parts: Vec<String>, at: At) {
        self.chat.update(ChatMsg::put_back(session, &parts), at);
    }
}

#[cfg(test)]
#[path = "conversation_tests.rs"]
mod tests;
