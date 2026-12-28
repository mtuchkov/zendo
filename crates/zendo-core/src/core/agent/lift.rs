//! What the sessions tell, lifted into the outs of the group (COMP-3, COMP-7): the group keeps
//! what is its own and tells the root only what the root does.
use super::{Agent, Cmd, Msg, Out, conversation, out, sessions};
use crate::core::shared::agent::SideOut;
use crate::core::shared::board::BoardOut;
use crate::core::shared::{At, agent};

impl Agent {
    /// A message of the sessions, with what the connection told: whether the agent copies a
    /// session, and whether a question for a name waits (ASIDE-6, FORK-9, PROFILE-14, NAMES-21).
    pub(super) fn sessions_update(&mut self, msg: sessions::Msg, at: At) -> Vec<sessions::Out> {
        let facts = (self.cannot_fork, self.naming_off || self.api_pending);
        self.sessions.update(msg, at.instant, facts)
    }

    /// A message of the sessions. A tab that closes takes its chat input with it (ASIDE-12); the
    /// group lifts the other outs (`sessions_said`).
    pub(super) fn sessions_msg(&mut self, msg: sessions::Msg, at: At, out: &mut Vec<Out>) {
        let outs = self.sessions_update(msg, at);
        for o in &outs {
            if let sessions::Out::Sides(SideOut::Closed { input, .. }) = o {
                let forget = conversation::Msg::chat_forget(*input);
                self.conversation.update(forget, at);
            }
        }
        outs.into_iter()
            .for_each(|o| self.sessions_said(o, at, out));
    }

    /// What the sessions tell: the terminals, the board and the names tell the root; the answer
    /// of the user to a question that no fork and no board asked goes to the agent (ASK-1); the
    /// root says why a side chat or a fork did not open (ASIDE-6, FORK-9, ASIDE-22).
    fn sessions_said(&mut self, o: sessions::Out, at: At, out: &mut Vec<Out>) {
        match o {
            sessions::Out::Terms(o) => out.push(out::term_io_said(o)),
            sessions::Out::Board(o) => out.extend(board_said(o)),
            sessions::Out::Names(o) => out.push(Out::Names(o)),
            sessions::Out::Sides(o) => self.side_said(o, at, out),
            sessions::Out::Refused(why) => out.push(Out::SideRefused(why)),
            sessions::Out::Unreplied { request, picks } => {
                self.route(Msg::send(agent::Cmd::Reply { request, picks }), at, out)
            }
        }
    }

    /// What the side chats tell. The answer to an edit of a fork, inside its worktree or by the
    /// user, goes to the agent (FORK-10, ASK-1), and a question for the runtime goes up as a
    /// command of the group (COMP-6); the root hears the other outs.
    fn side_said(&mut self, o: SideOut, at: At, out: &mut Vec<Out>) {
        match o {
            SideOut::Allow { request, option } => {
                self.route(Msg::send(agent::Cmd::Answer { request, option }), at, out)
            }
            SideOut::Ask(ask) => out.push(Out::Ask(Cmd::Forks(ask))),
            SideOut::Fork {
                key,
                from,
                servers_of,
                read_only,
                ticket,
            } => {
                let fork = agent::Cmd::Fork {
                    key,
                    from,
                    servers_of,
                    read_only,
                    ticket,
                };
                self.route(Msg::send(fork), at, out)
            }
            SideOut::Opened { key, input } => out.push(Out::SideOpened { key, input }),
            SideOut::Tells(tells) => out.push(Out::SideTells(tells)),
            SideOut::Pending(pending) => out.push(Out::SidePending(pending)),
            SideOut::Boundary(boundary) => out.push(Out::SideBoundary(boundary)),
            SideOut::Refork(from) => out.push(Out::SideRefork(from)),
            SideOut::Again => out.push(Out::SideAgain),
            SideOut::Number { n, ticket } => out.push(Out::SideNumber { n, ticket }),
            SideOut::Dirty { dirty, ticket } => out.push(Out::SideDirty { dirty, ticket }),
            SideOut::Outside {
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
            SideOut::Failed { ticket } => out.push(Out::SideFailed { ticket }),
            // The group read these: the tab went with its chat input above, no one listens for
            // a full agent session, and the late event of a closed tab and the check of a copy
            // that came are for the group alone.
            SideOut::Closed { .. }
            | SideOut::Full
            | SideOut::Late(_)
            | SideOut::ForkCame(_)
            | SideOut::ForkOfOther(_) => {}
        }
    }

    /// The answer of the user to the question `request` of the agent: to the permission of a fork,
    /// the board or the agent; the sessions tell which (FORK-10, BOARD-10).
    pub(super) fn replied(
        &mut self,
        request: u64,
        picks: Option<Vec<agent::Pick>>,
        at: At,
        out: &mut Vec<Out>,
    ) {
        self.sessions_msg(sessions::Msg::Reply { request, picks }, at, out);
    }
}

/// What the board tells goes on to the root as an out of the group, and its command as a command
/// of the group (COMP-3, COMP-6). The sessions keep the reply to a question of the board
/// (`sessions::Out::of_board`).
pub(super) fn board_said(o: BoardOut) -> Option<Out> {
    Some(match o {
        BoardOut::Won { session, msgs } => Out::BoardWon { session, msgs },
        BoardOut::Held(n) => Out::BoardHeld(n),
        BoardOut::Watched { session, msg } => Out::BoardWatched { session, msg },
        BoardOut::Ask { request, msg } => Out::BoardAsk { request, msg },
        BoardOut::Context(text) => Out::BoardContext(text),
        BoardOut::Command(cmd) => Out::BoardCmd(Cmd::Board(cmd)),
        BoardOut::Replied => return None,
    })
}
