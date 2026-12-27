//! The sessions of the agent pillar, a group of the agent group (COMP-1, COMP-8): the terminals of
//! Claude Code and of the shells, the message board between the zendo sessions, the questions for
//! the names of the agent sessions, and the side chats and the forks of the second row of tabs.
//! The group routes what one child needs of another: the terminal that a fork runs in, the slots
//! of the sessions on the board, and the answer of the user to a question of a fork or of the
//! board. What a sibling group or the root needs goes up as the outs of the group, which the agent
//! group routes (COMP-3, COMP-7).
pub(in crate::core::agent) mod board_link;
mod board_msgs;
pub(in crate::core::agent) mod names;
mod out;
mod reads;
pub(in crate::core::agent) mod side_chats;
mod side_msgs;
mod term_msgs;
pub(in crate::core::agent) mod terms_io;

use crate::core::shared::Programs;
use crate::core::shared::agent::{FORK_ASK, MOST_TABS, Pick, SideOut, fork_id};
use crate::core::shared::board::BOARD_REQUEST;
use board_link::{BoardLink, Session};
use names::Names;
pub use out::Out;
use side_chats::SideChats;
use std::collections::BTreeMap;
use std::time::Instant;
use terms_io::Terminals;

/// The models of the sessions.
#[derive(Default)]
pub struct Sessions {
    /// The Claude Code sessions of the agent sessions and the shells, in terminals that zendo
    /// owns.
    cli: Terminals,
    /// The message board between the sessions (BOARD, ADR 0021); none without a folder.
    board: BoardLink,
    /// The questions for the names of the agent sessions (NAMES-10).
    names: Names,
    /// The side chats and the forks of the agent sessions, the second row of tabs (ASIDE, FORK).
    sides: SideChats,
}

/// A message of the sessions: the message of one child (COMP-5), a tick of the board, or the
/// answer of the user to a question.
#[derive(Debug)]
pub enum Msg {
    /// A message of the terminals: the programs in them, and the choice of the terminal that shows.
    Terms(terms_io::Msg),
    Board(board_link::Msg),
    Names(names::Msg),
    Sides(side_chats::Msg),
    /// After a message: the board ticks with each zendo session as its thread knows it: its id,
    /// whether its thread waits for nothing, and the agent session of its thread; `offline`: no
    /// agent runs in this zendo (BOARD-1 to BOARD-3).
    Tick {
        threads: Vec<(usize, bool, Option<String>)>,
        offline: bool,
    },
    /// The answer `picks` of the user to the question `request`: of the permission of a fork, of
    /// the board, else of the agent (FORK-10, BOARD-10).
    Reply {
        request: u64,
        picks: Option<Vec<Pick>>,
    },
}

impl Sessions {
    /// The sessions of a run that started at `at`, with the variables of the agents for a Claude
    /// Code session and for a shell (`env`), and the programs of the machine (ENV-1, ENV-5).
    pub(in crate::core::agent) fn of_run(
        at: Instant,
        (env, shell_env): (BTreeMap<String, String>, BTreeMap<String, String>),
        programs: Programs,
    ) -> Sessions {
        Sessions {
            cli: Terminals::of_run(at, env, shell_env).with_programs(programs),
            ..Sessions::default()
        }
    }

    /// The message goes to its child at the time `now` (MSG-3). `cannot_fork`: the agent copies no
    /// session, so no side chat and no fork opens (ASIDE-6, FORK-9); `names_wait`: the naming is
    /// off, or zendo checks the login of the light model, so no question for a name is due
    /// (PROFILE-14, NAMES-21).
    pub(in crate::core::agent) fn update(
        &mut self,
        msg: Msg,
        now: Instant,
        (cannot_fork, names_wait): (bool, bool),
    ) -> Vec<Out> {
        match msg {
            // The root takes the messages of Claude Code and the ends in their order: a new Claude
            // session needs the sessions that the repository keeps (NAMES-4, SESSIONS-13). The
            // root opens a terminal before its command goes in: the order stays with the root.
            Msg::Terms(msg) => self
                .cli
                .update(msg, now)
                .into_iter()
                .map(Out::Terms)
                .collect(),
            Msg::Board(msg) => self.board_msg(msg),
            Msg::Names(names::Msg::Check { .. }) if names_wait => Vec::new(),
            Msg::Names(msg) => self.names.update(msg).into_iter().map(Out::Names).collect(),
            Msg::Sides(msg) => self.sides_msg(msg, cannot_fork),
            Msg::Tick { threads, offline } => {
                let sessions = self.board_sessions(threads);
                self.board_msg(board_link::Msg::Tick { sessions, offline })
            }
            Msg::Reply { request, picks } => self.reply(request, picks),
        }
    }

    /// What the board tells, but the reply to a question of the board, which the group took.
    fn board_msg(&mut self, msg: board_link::Msg) -> Vec<Out> {
        let outs = self.board.update(msg).into_iter();
        outs.filter_map(Out::of_board).collect()
    }

    /// A message of the side chats. An agent that copies no session gets no side chat, and a fork
    /// that cannot open gets no number: the group tells why (ASIDE-6, FORK-9, ASIDE-22).
    fn sides_msg(&mut self, msg: side_chats::Msg, cannot_fork: bool) -> Vec<Out> {
        if cannot_fork && matches!(msg, side_chats::Msg::Open { .. }) {
            return vec![Out::Refused(
                "this agent cannot copy a session, so it has no side chats",
            )];
        }
        if let side_chats::Msg::AskNumber { parent, .. } = &msg
            && let Some(why) = self.no_fork_why(*parent, cannot_fork)
        {
            return vec![Out::Refused(why)];
        }
        self.sides.update(msg).into_iter().map(Out::Sides).collect()
    }

    /// Why agent session `s` gets no fork now, as the user reads it; none while one can open: its
    /// tab that shows is a fork, its thread runs in its terminal, the agent copies no session, or
    /// it has the most forks (FORK-9, ASIDE-22).
    fn no_fork_why(&self, s: usize, cannot_fork: bool) -> Option<&'static str> {
        match () {
            _ if self.sides.shown(s).and_then(fork_id).is_some() => {
                Some("a fork has no forks of its own")
            }
            _ if self.cli.running(s) => {
                Some("this thread runs in its terminal: make the fork when it is back in zendo")
            }
            _ if cannot_fork => Some("this agent cannot copy a session, so it has no forks"),
            _ if self.sides.forks_of(s) >= MOST_TABS => {
                Some("this agent session has 5 forks: close one first")
            }
            _ => None,
        }
    }

    /// The answer of the user to the question `request`: to an edit of a fork outside its
    /// worktree, which goes to the permission of the agent (FORK-10); to a question of the board,
    /// whose choice goes to the journal with the command of the board (BOARD-10); else to the
    /// agent.
    fn reply(&mut self, request: u64, picks: Option<Vec<Pick>>) -> Vec<Out> {
        let first = picks
            .as_deref()
            .and_then(|p| p.first())
            .and_then(|p| p.values.first())
            .cloned();
        if (FORK_ASK..BOARD_REQUEST).contains(&request) {
            let request = request - FORK_ASK;
            let allow = SideOut::Allow {
                request,
                option: first,
            };
            return vec![Out::Sides(allow)];
        }
        let to = first.and_then(|v| v.parse().ok());
        let board = self.board.update(board_link::Msg::Reply { request, to });
        let replied = board.iter().any(|o| matches!(o, board_link::Out::Replied));
        let mut outs: Vec<Out> = board.into_iter().filter_map(Out::of_board).collect();
        if !replied {
            outs.push(Out::Unreplied { request, picks });
        }
        outs
    }

    /// Each zendo session as the board needs it, from what its thread tells: whether it waits for
    /// nothing (no answer runs and no question waits, or Claude Code runs), and whether an agent
    /// runs in it (BOARD-3).
    fn board_sessions(&self, threads: Vec<(usize, bool, Option<String>)>) -> Vec<Session> {
        let session = |(id, ready, thread): (usize, bool, Option<String>)| {
            let slot = self.board_slot(id).is_some();
            Session {
                id,
                ready: ready || slot,
                running: slot || thread.is_some(),
                thread,
            }
        };
        threads.into_iter().map(session).collect()
    }
}

#[cfg(test)]
#[path = "sessions_tests.rs"]
mod tests;
