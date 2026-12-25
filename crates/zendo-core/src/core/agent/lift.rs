//! What the side chats and the transcript tell, lifted into the outs of the group (COMP-3,
//! COMP-7): the group keeps what is its own and tells the root only what the root does.
use super::{Agent, ChatMsg, Cmd, InputOut, Msg, Out};
use crate::core::agent::board_link::{self, BOARD_REQUEST};
use crate::core::agent::chat_input::ComposerMsg;
use crate::core::agent::chat_input::{ComposerOut, EditOut, Out as ChatOut};
use crate::core::agent::side_chats::{self, FORK_ASK};
use crate::core::agent::{hold, link, transcript};
use crate::core::app;
use crate::core::shared::agent::{Pick, fork_id, session_of};
use crate::core::shared::{At, agent};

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
        ChatOut::Drafts(drafts) => Out::Drafts(drafts),
    })
}

/// What the chat input tells, as the out of the group that names its kind.
fn input_said(out: ComposerOut) -> Option<Out> {
    Some(match out {
        ComposerOut::Label(label) => Out::Chat(InputOut::Label(label)),
        ComposerOut::Text(text) => Out::Chat(InputOut::Text(text)),
        ComposerOut::Pick(pick) => Out::Chat(InputOut::Pick(pick)),
        ComposerOut::At(key) => Out::Chat(InputOut::At(key)),
        ComposerOut::Slash => Out::Chat(InputOut::Slash),
        ComposerOut::Question(question) => Out::Chat(InputOut::Question(question)),
        ComposerOut::Message(text, chips) => Out::Chat(InputOut::Message(text, chips)),
        ComposerOut::Context(context) => Out::Chat(InputOut::Context(context)),
        ComposerOut::Attach(attach) => Out::Chat(InputOut::Attach(attach)),
        ComposerOut::Copied(text) => Out::Chat(InputOut::Copied(text)),
        ComposerOut::Took => Out::Chat(InputOut::Took),
        // The pane lifts the list of the files as its command: it tells the group nothing.
        ComposerOut::ListFiles => return None,
    })
}

/// What the edits of the chat input tell, as the out of the group that names its kind.
fn edit_said(out: EditOut) -> Out {
    match out {
        EditOut::Paste => Out::Chat(InputOut::Paste),
        EditOut::Templates => Out::Chat(InputOut::Templates),
        EditOut::Copy(text) => Out::Chat(InputOut::Copy(text)),
        EditOut::Send => Out::Chat(InputOut::Send),
        EditOut::Below => Out::Chat(InputOut::Below),
    }
}

/// A message of the side chats (`Agent::sides_msg`). An agent that copies no session gets no side
/// chat: the group opens none, and the root says why (ASIDE-6). A fork that cannot open gets no
/// number: the group tells the root why (FORK-9, ASIDE-22).
pub(super) fn sides_msg(g: &mut Agent, msg: side_chats::Msg, at: At, out: &mut Vec<Out>) {
    if g.link.cannot_fork() && matches!(msg, side_chats::Msg::Open { .. }) {
        return out.push(Out::SideRefused(
            "this agent cannot copy a session, so it has no side chats",
        ));
    }
    if let side_chats::Msg::AskNumber { parent, .. } = &msg
        && let Some(why) = g.no_fork_why(*parent)
    {
        return out.push(Out::SideRefused(why));
    }
    g.sides_msg(msg, at, out);
}

/// What the transcript told (`Agent::transcript_said`).
pub(super) fn transcript_said(g: &mut Agent, o: transcript::Out, at: At, out: &mut Vec<Out>) {
    g.transcript_said(o, at, out);
}

impl Agent {
    /// Why agent session `s` gets no fork now, as the user reads it; none while one can open: its
    /// tab that shows is a fork, its thread runs in its terminal, the agent copies no session, or
    /// it has the most forks (FORK-9, ASIDE-22).
    fn no_fork_why(&self, s: usize) -> Option<&'static str> {
        match () {
            _ if self.sides.shown(s).and_then(fork_id).is_some() => {
                Some("a fork has no forks of its own")
            }
            _ if self.cli.running(s) => {
                Some("this thread runs in its terminal: make the fork when it is back in zendo")
            }
            _ if self.link.cannot_fork() => {
                Some("this agent cannot copy a session, so it has no forks")
            }
            _ if self.sides.forks_of(s) >= side_chats::MOST => {
                Some("this agent session has 5 forks: close one first")
            }
            _ => None,
        }
    }

    /// A message of the side chats. A tab that closes takes its chat input with it (ASIDE-12),
    /// the answer to an edit of a fork inside its worktree goes to the agent (FORK-10, ASK-1), and
    /// a question for the runtime goes up as a command of the group (COMP-6); the root hears the
    /// other outs.
    fn sides_msg(&mut self, msg: side_chats::Msg, at: At, out: &mut Vec<Out>) {
        use crate::core::agent::side_chats::Out as SidesOut;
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
                SidesOut::Go(keys) => out.push(Out::SidesGo(keys)),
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
        out.extend(board.into_iter().filter_map(board_said));
        if !replied {
            let reply = agent::Cmd::Reply { request, picks };
            self.route(Msg::Link(link::Msg::Send(reply)), at, out);
        }
    }

    fn transcript_said(&mut self, o: transcript::Out, at: At, out: &mut Vec<Out>) {
        use crate::core::agent::transcript::Out as T;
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
                let n = fork_id(&key)
                    .and_then(|zid| self.cli.slot_of_fork(zid))
                    .unwrap_or_else(|| session_of(&key));
                self.route(Msg::Hold(hold::Msg::TurnEnded(n)), at, out);
            }
            T::KeepSession(key) => out.push(Out::KeepSession(key)),
            T::Reload => out.push(Out::Reload),
            T::Dispatch { key, out: send } => out.push(Out::Dispatch { key, out: send }),
            T::Numbered { key, n } => out.push(Out::Numbered { key, n }),
            T::Answered { key, n } => out.push(Out::Answered { key, n }),
            T::Withdrawn { key, ns } => out.push(Out::Withdrawn { key, ns }),
            T::Queued { key, parts } => out.push(Out::Queued { key, parts }),
            T::Unsent { key, parts } => out.push(Out::Unsent { key, parts }),
            T::Open(key) => out.push(Out::OpenSession(key)),
            T::CliAnswered(key) => out.push(Out::CliAnswered(key)),
            T::OpenStepFile { place, line } => out.push(Out::OpenStepFile {
                place,
                line,
                output: None,
            }),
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
            T::Late => {}
        }
    }
}

/// What the board tells goes on to the root as an out of the group, and its command as a command
/// of the group (COMP-3, COMP-6). The reply to a question of the board is for the group alone
/// (`replied`).
pub(super) fn board_said(o: board_link::Out) -> Option<Out> {
    use crate::core::agent::board_link::Out as B;
    Some(match o {
        B::Won { session, msgs } => Out::BoardWon { session, msgs },
        B::Held(n) => Out::BoardHeld(n),
        B::Watched { session, msg } => Out::BoardWatched { session, msg },
        B::Ask { request, msg } => Out::BoardAsk { request, msg },
        B::Context(text) => Out::BoardContext(text),
        B::Command(cmd) => Out::BoardCmd(Cmd::Board(cmd)),
        B::Replied => return None,
    })
}
