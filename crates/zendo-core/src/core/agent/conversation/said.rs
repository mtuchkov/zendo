//! What the children of the conversation tell, lifted into the outs of the group (COMP-3, COMP-7):
//! the group keeps what is its own and tells the agent group the rest as plain data.
use super::chat_input::{ComposerOut, EditOut, Msg as ChatMsg, Out as ChatOut};
use super::images::{self, IMAGE_PROMPT};
use super::transcript::{self, ViewOut};
use super::{Conversation, Out, hold};
use crate::core::shared::agent::{self, session_of};
use crate::core::shared::input_out::InputOut;
use crate::core::shared::{At, SESSIONS};

impl Conversation {
    /// What the transcript told: the prompt and the answer of a question go to the agent group,
    /// the questions of a queue of a session go back into its input, and the rest goes up.
    pub(super) fn transcript_said(&mut self, o: transcript::Out, at: At, out: &mut Vec<Out>) {
        use transcript::Out as T;
        out.push(match o {
            T::Prompt {
                key,
                known,
                text,
                attach,
                reads,
            } => Out::Send(agent::Cmd::Prompt {
                key,
                known,
                text,
                attach,
                reads,
            }),
            T::Steer {
                key,
                ticket,
                priority,
                zendo,
                prompt,
            } => Out::Send(agent::Cmd::Steer {
                key,
                ticket,
                priority,
                zendo,
                prompt,
            }),
            T::Reply { request, picks } => Out::Reply { request, picks },
            // The questions of the queue go back into the input of the session of the thread,
            // also while another one is active (CLAUDE-47).
            T::Queued { key, parts } if session_of(&key) < SESSIONS => {
                return self.put_back(session_of(&key), parts, at);
            }
            T::Held(key) => Out::Held(key),
            T::KeepSession(key) => Out::KeepSession(key),
            T::Reload => Out::Reload,
            T::Dispatch { key, out } => Out::Dispatch { key, out },
            T::Numbered { key, n } => Out::Numbered { key, n },
            T::Answered { key, n } => Out::Answered { key, n },
            T::Withdrawn { key, ns } => Out::Withdrawn { key, ns },
            T::Queued { key, parts } => Out::Queued { key, parts },
            T::Unsent { key, parts } => Out::Unsent { key, parts },
            T::Open(key) => Out::OpenSession(key),
            T::CliAnswered(key) => Out::CliAnswered(key),
            T::OpenStepFile { place, line } => Out::OpenStepFile {
                place,
                line,
                output: None,
            },
            T::Ended {
                key,
                stop,
                follows,
                next,
            } => Out::TurnEnded {
                key,
                stop,
                follows,
                next,
            },
            T::Late => Out::Late,
        });
    }

    /// What the image names tell: a name goes to the chip of the image in the group, a question
    /// and the end of a session go up (CLAUDE-37, CLAUDE-38).
    pub(super) fn image_said(&mut self, o: images::Out, at: At, out: &mut Vec<Out>) {
        match o {
            images::Out::AskApi(path) => out.push(Out::ImageAskApi {
                path,
                prompt: IMAGE_PROMPT.into(),
            }),
            images::Out::Ask { key, path } => out.push(Out::ImageAsk {
                key,
                path,
                prompt: IMAGE_PROMPT.into(),
            }),
            images::Out::Forget(key) => out.push(Out::Send(agent::Cmd::Forget { key })),
            images::Out::Named { path, name } => {
                let outs = self.chat.update(ChatMsg::LabelImage { path, name }, at);
                out.extend(outs.into_iter().filter_map(chat_said));
            }
        }
    }
}

/// What the session view that waits tells goes up: the agent group knows the thread of each slot.
/// After the start of Claude Code a late stop says so: this message stays (HANDOFF-6).
pub(super) fn hold_said(outs: Vec<hold::Out>, out: &mut Vec<Out>) {
    let late = outs.iter().any(|o| matches!(o, hold::Out::Late(_)));
    out.extend(outs.into_iter().map(|o| match o {
        hold::Out::Cancel(n) => Out::HoldCancel(n),
        hold::Out::Late(n) => Out::HoldLate(n),
        hold::Out::Start { n, stopped } => Out::HoldStart { n, stopped },
    }));
    if late {
        out.push(Out::Flash(
            "the turn did not stop within 5 s: {cli} started anyway".into(),
        ));
    }
}

/// What the view of the chat pane tells goes on to the root; a round of rows to lay stays in the
/// group (`view::view_msg`).
pub(super) fn view_said(o: ViewOut) -> Option<Out> {
    match o {
        ViewOut::Open => Some(Out::OpenPanel),
        ViewOut::Unused => Some(Out::KeyUnused),
        ViewOut::OpenStepFile {
            place,
            line,
            output,
        } => Some(Out::OpenStepFile {
            place,
            line,
            output,
        }),
        ViewOut::Settle { .. } | ViewOut::Step { .. } => None,
    }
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
        EditOut::Send(way) => InputOut::Send(way),
        EditOut::Recalled(text) => InputOut::Recalled(text),
        EditOut::Unrecalled(text) => InputOut::Unrecalled(text),
        EditOut::Below => InputOut::Below,
    })
}
