//! What the children of the conversation tell, lifted into the outs of the group (COMP-3, COMP-7):
//! the group keeps what is its own and tells the agent group the rest as plain data.
use super::chat_input::{ComposerOut, EditOut, Msg as ChatMsg, Out as ChatOut};
use super::images::{self, IMAGE_PROMPT};
use super::{Conversation, Out, hold};
use crate::core::shared::At;
use crate::core::shared::agent;
use crate::core::shared::input_out::InputOut;

impl Conversation {
    /// What the image names tell: a name goes to the chip of the image in the group, a question
    /// and the end of a session go up (CLAUDE-37, CLAUDE-38).
    pub(super) fn image_said(&mut self, o: images::Out, at: At) -> Vec<Out> {
        match o {
            images::Out::AskApi(path) => vec![Out::ImageAskApi {
                path,
                prompt: IMAGE_PROMPT.into(),
            }],
            images::Out::Ask { key, path } => vec![Out::ImageAsk {
                key,
                path,
                prompt: IMAGE_PROMPT.into(),
            }],
            images::Out::Forget(key) => vec![Out::Send(agent::Cmd::Forget { key })],
            images::Out::Named { path, name } => {
                self.chat_msg(ChatMsg::LabelImage { path, name }, at)
            }
        }
    }
}

/// What the session view that waits tells goes up: the agent group knows the thread of each slot.
/// After the start of Claude Code a late stop says so: this message stays (HANDOFF-6).
pub(super) fn hold_said(outs: Vec<hold::Out>) -> Vec<Out> {
    let late = outs.iter().any(|o| matches!(o, hold::Out::Late(_)));
    let mut out: Vec<Out> = outs
        .into_iter()
        .map(|o| match o {
            hold::Out::Cancel(n) => Out::HoldCancel(n),
            hold::Out::Late(n) => Out::HoldLate(n),
            hold::Out::Start { n, stopped } => Out::HoldStart { n, stopped },
        })
        .collect();
    if late {
        out.push(Out::Flash(
            "the turn did not stop within 5 s: {cli} started anyway".into(),
        ));
    }
    out
}

/// What the chat pane tells: a command goes up as a command of the group.
pub(super) fn chat_said(o: ChatOut) -> Option<Out> {
    Some(match o {
        ChatOut::Input { out, .. } => return input_said(out),
        ChatOut::Edit { out, .. } => edit_said(out),
        ChatOut::Flash(text) => Out::ChipFlash(text),
        ChatOut::Cancel { session, ticket } => Out::ChipCancel { session, ticket },
        ChatOut::Do(cmd) => Out::ChatAsk(cmd),
        ChatOut::FilesListed { session, files } => Out::FilesListed { session, files },
        ChatOut::Dropped { text, files } => Out::Dropped { text, files },
        ChatOut::Due => Out::DraftsDue,
        ChatOut::Drafts(drafts) => Out::Drafts(drafts),
    })
}

/// What the chat input tells, as the out of the group that names its kind.
fn input_said(out: ComposerOut) -> Option<Out> {
    Some(Out::Chat(match out {
        ComposerOut::Label(label) => InputOut::Label(label),
        ComposerOut::Text(text) => InputOut::Text(text),
        ComposerOut::Pick(pick) => InputOut::Pick(pick),
        ComposerOut::At(key) => InputOut::At(key),
        ComposerOut::Slash => InputOut::Slash,
        ComposerOut::Question(question) => InputOut::Question(question),
        ComposerOut::Message(text, chips) => InputOut::Message(text, chips),
        ComposerOut::Context(context) => InputOut::Context(context),
        ComposerOut::Attach(attach) => InputOut::Attach(attach),
        ComposerOut::Copied(text) => InputOut::Copied(text),
        ComposerOut::Took => InputOut::Took,
        // The pane lifts the list of the files as its command: it tells the group nothing.
        ComposerOut::ListFiles => return None,
    }))
}

/// What the edits of the chat input tell, as the out of the group that names its kind.
fn edit_said(out: EditOut) -> Out {
    Out::Chat(match out {
        EditOut::Paste => InputOut::Paste,
        EditOut::Templates => InputOut::Templates,
        EditOut::Copy(text) => InputOut::Copy(text),
        EditOut::Send => InputOut::Send,
        EditOut::Below => InputOut::Below,
    })
}
