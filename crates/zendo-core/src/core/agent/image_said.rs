//! What the image names tell, routed in the group (CLAUDE-37 to CLAUDE-39, COMP-7), and the key of
//! the thread of a slot of the terminals (FORK-20).
use super::{Agent, ChatMsg, Msg, Out, connection, images};
use crate::core::shared::{At, agent};

impl Agent {
    /// What the image names tell: the link asks the light model or a throwaway session of the
    /// agent, where it sets the name model first (NAMES-12), and forgets the session; a name labels
    /// the chip of the image in the chat input (CLAUDE-37 to CLAUDE-39).
    pub(super) fn image_said(&mut self, o: images::Out, at: At, out: &mut Vec<Out>) {
        use crate::core::agent::images::{IMAGE_PROMPT, Out as Images};
        use crate::core::shared::agent::api::Asked;
        use crate::core::shared::agent::{Attachment, Cmd};
        match o {
            // With the naming off, nothing names an image (PROFILE-14).
            Images::AskApi(_) if self.connection.naming_off() => {}
            Images::AskApi(path) => {
                let question = Asked::Image(path.clone());
                let ask = connection::Msg::ask_light(question, IMAGE_PROMPT.into(), Some(path));
                self.route(Msg::Connection(ask), at, out);
            }
            Images::Ask { key, path } => {
                let attach = vec![Attachment::Image(path)];
                let ask = connection::Msg::throwaway(key, IMAGE_PROMPT.into(), attach);
                self.route(Msg::Connection(ask), at, out);
            }
            Images::Forget(key) => self.route(Msg::send(Cmd::Forget { key }), at, out),
            Images::Named { path, name } => {
                self.chat_msg(ChatMsg::LabelImage { path, name }, at, out)
            }
        }
    }

    /// The key of the thread of slot `n` of the terminals: an agent session or a fork (FORK-20).
    pub(super) fn key_of_slot(&self, n: usize) -> String {
        agent::key_of_id(self.cli.zendo_id(n))
    }
}
