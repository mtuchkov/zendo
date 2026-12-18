//! What the side chats and the transcript tell, lifted into the outs of the group (COMP-3,
//! COMP-7): the group keeps what is its own and tells the root only what the root does.
use super::{Agent, ChatMsg, Cmd, Msg, Out, session_of};
use crate::core::app;
use crate::core::board_link::{self, BOARD_REQUEST};
use crate::core::chat_input::ComposerMsg;
use crate::core::chat_input::{ComposerOut, EditOut, Out as ChatOut};
use crate::core::shared::agent::Pick;
use crate::core::shared::{At, agent};
use crate::core::side_chats::{self, FORK_ASK};
use crate::core::{hold, link, transcript};

/// What the chat pane tells: a command goes on to the root as a command of the group.
pub(super) fn chat_said(o: ChatOut) -> Option<Out> {
    Some(match o {
        ChatOut::Input { out, .. } => return input_said(out),
        ChatOut::Edit { out, .. } => edit_said(out),
        ChatOut::Flash(text) => Out::ChipFlash(text),
        ChatOut::Cancel { session, ticket } => Out::ChipCancel { session, ticket },
        ChatOut::Do(cmd) => Out::Ask(Cmd::ChatInput(cmd)),
        ChatOut::FilesListed { session, files } => Out::FilesListed { session, files },
        ChatOut::Dropped { text, files } => Out::Dropped { text, files },
        ChatOut::Due => Out::DraftsDue,
    })
}

/// What the chat input tells, as the out of the group that names its kind.
fn input_said(out: ComposerOut) -> Option<Out> {
    Some(match out {
        ComposerOut::Label(label) => Out::InputLabel(label),
        ComposerOut::Text(text) => Out::InputText(text),
        ComposerOut::Pick(pick) => Out::InputPick(pick),
        ComposerOut::At(key) => Out::InputAt(key),
        ComposerOut::Slash => Out::InputSlash,
        ComposerOut::Question(question) => Out::InputQuestion(question),
        ComposerOut::Message(text, chips) => Out::InputMessage(text, chips),
        ComposerOut::Context(context) => Out::InputContext(context),
        ComposerOut::Attach(attach) => Out::InputAttach(attach),
        ComposerOut::Copied(text) => Out::InputCopied(text),
        ComposerOut::Took => Out::InputTook,
        // The pane lifts the list of the files as its command: it tells the group nothing.
        ComposerOut::ListFiles => return None,
    })
}

/// What the edits of the chat input tell, as the out of the group that names its kind.
fn edit_said(out: EditOut) -> Out {
    match out {
        EditOut::Paste => Out::EditPaste,
        EditOut::Templates => Out::EditTemplates,
        EditOut::Copy(text) => Out::EditCopy(text),
        EditOut::Send => Out::EditSend,
        EditOut::Below => Out::EditBelow,
    }
}

/// A message of the side chats (`Agent::sides_msg`).
pub(super) fn sides_msg(g: &mut Agent, msg: side_chats::Msg, at: At, out: &mut Vec<Out>) {
    g.sides_msg(msg, at, out);
}

/// What the transcript told (`Agent::transcript_said`).
pub(super) fn transcript_said(g: &mut Agent, o: transcript::Out, at: At, out: &mut Vec<Out>) {
    g.transcript_said(o, at, out);
}

impl Agent {
    /// A message of the side chats. A tab that closes takes its chat input with it (ASIDE-12),
    /// the answer to an edit of a fork inside its worktree goes to the agent (FORK-10, ASK-1), and
    /// a question for the runtime goes up as a command of the group (COMP-6); the root hears the
    /// other outs.
    fn sides_msg(&mut self, msg: side_chats::Msg, at: At, out: &mut Vec<Out>) {
        use crate::core::side_chats::Out as SidesOut;
        let outs = self.sides.update(msg);
        for o in &outs {
            if let SidesOut::Closed { input, .. } = o {
                self.chat.update(ChatMsg::Forget(*input), at);
            }
        }
        for o in outs {
            match o {
                SidesOut::Allow { request, option } => self.route(
                    Msg::Link(link::Msg::Send(agent::Cmd::Answer { request, option })),
                    at,
                    out,
                ),
                SidesOut::Ask(ask) => out.push(Out::Ask(Cmd::Forks(ask))),
                SidesOut::Opened { key, input } => out.push(Out::SideOpened { key, input }),
                SidesOut::Tells(tells) => out.push(Out::SideTells(tells)),
                SidesOut::Pending(pending) => out.push(Out::SidePending(pending)),
                SidesOut::Boundary(boundary) => out.push(Out::SideBoundary(boundary)),
                SidesOut::Refork(from) => out.push(Out::SideRefork(from)),
                SidesOut::Again => out.push(Out::SideAgain),
                SidesOut::Number { n, ticket } => out.push(Out::SideNumber { n, ticket }),
                SidesOut::Dirty { dirty, ticket } => out.push(Out::SideDirty { dirty, ticket }),
                SidesOut::Outside {
                    key,
                    request,
                    title,
                    choices,
                } => out.push(Out::SideOutside {
                    key,
                    request,
                    title,
                    choices,
                }),
                SidesOut::Failed { ticket } => out.push(Out::SideFailed { ticket }),
                // The group read these: the tab went with its chat input above, no one listens for
                // a full agent session, and the late event of a closed tab is for the group alone.
                SidesOut::Closed { .. } | SidesOut::Full | SidesOut::Late(_) => {}
            }
        }
    }

    /// The answer of the user to the question `request` of the agent: to the permission of a fork,
    /// the board or the agent.
    fn replied(&mut self, request: u64, picks: Option<Vec<Pick>>, at: At, out: &mut Vec<Out>) {
        // The answer of the user to an edit of a fork outside its worktree goes to the
        // permission of the agent (FORK-10).
        if (FORK_ASK..BOARD_REQUEST).contains(&request) {
            let option = picks
                .as_deref()
                .and_then(|p| p.first())
                .and_then(|p| p.values.first())
                .cloned();
            let answer = agent::Cmd::Answer {
                request: request - FORK_ASK,
                option,
            };
            return self.route(Msg::Link(link::Msg::Send(answer)), at, out);
        }
        let to = picks
            .as_deref()
            .and_then(|p| p.first())
            .and_then(|p| p.values.first())
            .and_then(|v| v.parse().ok());
        // The choice of the user goes to the journal with the command of the board.
        let board = self.board.update(board_link::Msg::Reply { request, to });
        let replied = board.iter().any(|o| matches!(o, board_link::Out::Replied));
        out.extend(board.into_iter().map(Out::Board));
        if !replied {
            let reply = agent::Cmd::Reply { request, picks };
            self.route(Msg::Link(link::Msg::Send(reply)), at, out);
        }
    }

    fn transcript_said(&mut self, o: transcript::Out, at: At, out: &mut Vec<Out>) {
        use crate::core::transcript::Out as T;
        match o {
            T::Prompt {
                key,
                known,
                text,
                attach,
                reads,
            } => {
                self.route(
                    Msg::Link(link::Msg::Send(agent::Cmd::Prompt {
                        key,
                        known,
                        text,
                        attach,
                        reads,
                    })),
                    at,
                    out,
                );
            }
            T::Reply { request, picks } => self.replied(request, picks, at, out),
            // The questions of the queue go back into the input of the session of the thread,
            // also while another one is active (CLAUDE-47).
            T::Queued { key, parts } if session_of(&key) < app::SESSIONS => {
                let session = session_of(&key);
                self.chat.update(
                    ChatMsg::Input {
                        session,
                        msg: ComposerMsg::PutBack(parts.join("\n")),
                    },
                    at,
                );
            }
            T::Held(key) => {
                out.push(Out::Reload);
                // The slot of a fork is the one that its terminal has (FORK-20).
                let n = side_chats::fork_id(&key)
                    .and_then(|zid| self.cli.slot_of_fork(zid))
                    .unwrap_or_else(|| session_of(&key));
                self.route(Msg::Hold(hold::Msg::TurnEnded(n)), at, out);
            }
            T::KeepSession(key) => out.push(Out::KeepSession(key)),
            T::Reload => out.push(Out::Reload),
            T::Dispatch { key, out: send } => out.push(Out::Dispatch { key, out: send }),
            T::Queued { key, parts } => out.push(Out::Queued { key, parts }),
            T::Unsent { key, parts } => out.push(Out::Unsent { key, parts }),
            T::Open(key) => out.push(Out::OpenSession(key)),
            T::CliAnswered(key) => out.push(Out::CliAnswered(key)),
            T::OpenStepFile { place, line } => out.push(Out::OpenStepFile { place, line }),
            T::Ended {
                key,
                stop,
                follows,
                next,
            } => out.push(Out::TurnEnded {
                key,
                stop,
                follows,
                next,
            }),
            // The news of a thread whose late turn the chat ended is for the group alone.
            T::Late(_) => {}
        }
    }
}

impl Out {
    /// The out comes from the chat input or its edits. The match lists each out, so that a new
    /// out of the group fails to compile here until it is placed.
    pub fn is_chat_input(&self) -> bool {
        match self {
            Out::InputLabel(..)
            | Out::InputText(..)
            | Out::InputPick(..)
            | Out::InputAt(..)
            | Out::InputSlash
            | Out::InputQuestion(..)
            | Out::InputMessage(..)
            | Out::InputContext(..)
            | Out::InputAttach(..)
            | Out::InputCopied(..)
            | Out::InputTook
            | Out::EditPaste
            | Out::EditTemplates
            | Out::EditCopy(..)
            | Out::EditSend
            | Out::EditBelow => true,
            Out::Flash(..)
            | Out::KeepSession(..)
            | Out::Dispatch { .. }
            | Out::Queued { .. }
            | Out::Unsent { .. }
            | Out::OpenSession(..)
            | Out::CliAnswered(..)
            | Out::OpenStepFile { .. }
            | Out::TurnEnded { .. }
            | Out::Reload
            | Out::StartCli { .. }
            | Out::Board(..)
            | Out::Names(..)
            | Out::Titles(..)
            | Out::View(..)
            | Out::OpenTerminal(..)
            | Out::ThenPut { .. }
            | Out::ShowSession(..)
            | Out::ThenFull(..)
            | Out::TermFlash(..)
            | Out::CliEnded(..)
            | Out::CliFinished(..)
            | Out::CliMessage(..)
            | Out::CliFailed { .. }
            | Out::QuitReady(..)
            | Out::QuitStops(..)
            | Out::ForkSlot(..)
            | Out::Jobs(..)
            | Out::SideOpened { .. }
            | Out::SideTells(..)
            | Out::SidePending(..)
            | Out::SideBoundary(..)
            | Out::SideRefork(..)
            | Out::SideAgain
            | Out::SideNumber { .. }
            | Out::SideDirty { .. }
            | Out::SideOutside { .. }
            | Out::SideFailed { .. }
            | Out::ChipFlash(..)
            | Out::ChipCancel { .. }
            | Out::FilesListed { .. }
            | Out::Dropped { .. }
            | Out::DraftsDue
            | Out::LinkAsk(..)
            | Out::Hints(..)
            | Out::Named { .. }
            | Out::Titled { .. }
            | Out::TermsAsk(..)
            | Out::Ask(..)
            | Out::Heard(..) => false,
        }
    }
}
