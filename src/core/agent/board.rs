//! The message board in the agent group (BOARD, ADR 0021): the group tells its board the zendo
//! sessions as its threads, its terminals and its forks know them (COMP-7), and builds the
//! subscription of the board, so the root names no type of the board (COMP-2).
use super::{Agent, Out, lift};
use crate::core::board_link::{self, BoardWatch, Session};
use crate::core::shared::board::SessionInfo;
use crate::core::{app, side_chats};

/// A source of events that the agent group listens to (SUB-1, SUB-4).
#[derive(Clone, Debug, PartialEq)]
pub enum Sub {
    /// The journal of the message board and the processes of its posts; the source also writes
    /// the heartbeat of this zendo (ADR 0021, BOARD-22).
    Board(BoardWatch),
}

/// After a message: the board hears the sessions as the group knows them now, then ticks;
/// `offline`: no agent runs in this zendo (BOARD-1 to BOARD-3).
pub(super) fn tick(g: &mut Agent, offline: bool, out: &mut Vec<Out>) {
    let sessions = g.board_sessions();
    let told = g.board.update(board_link::Msg::Sessions(sessions));
    let ticked = g.board.update(board_link::Msg::Tick { offline });
    out.extend(told.into_iter().chain(ticked).filter_map(lift::board_said));
}

impl Agent {
    /// The zendo sessions of this zendo: the agent sessions and their open forks (FORK-3,
    /// FORK-18).
    pub fn zendo_ids(&self) -> Vec<usize> {
        (0..app::SESSIONS).chain(self.sides.fork_ids()).collect()
    }

    /// The slot of the terminal that runs zendo session `id` now: of an agent session or of a
    /// fork (FORK-20).
    pub fn board_slot(&self, id: usize) -> Option<usize> {
        let n = if id < app::SESSIONS {
            Some(id)
        } else {
            self.cli.running_fork(id)
        };
        n.filter(|n| self.cli.running(*n))
    }

    /// The state of zendo session `id` on the board: Claude Code runs it, its thread works or
    /// waits for an answer of the user, it is idle with an agent session, or it has no thread
    /// (BOARD-22).
    pub fn session_state(&self, id: usize) -> &'static str {
        let t = self.threads.get(&Agent::key_of_id(id));
        match () {
            _ if self.board_slot(id).is_some() => "claude code",
            _ if t.is_some_and(|t| t.busy.is_some()) => "works",
            _ if t.is_some_and(|t| t.asking().is_some()) => "waits",
            _ if t.is_some_and(|t| t.session.is_some()) => "idle",
            _ => "no thread",
        }
    }

    /// The subscription of the board while zendo has one, with the zendo sessions `sessions`: the
    /// source watches the journal and the processes of the live posts of this repository, and
    /// writes the heartbeat with the sessions (ADR 0021, BOARD-22).
    pub fn board_sub(&self, sessions: Vec<SessionInfo>) -> Option<Sub> {
        self.board.watch(sessions).map(Sub::Board)
    }

    /// Each zendo session as the board needs it: its agent session, whether it waits for nothing
    /// (no answer runs and no question waits, or Claude Code runs), and whether an agent runs in
    /// it (BOARD-3).
    fn board_sessions(&self) -> Vec<Session> {
        let session = |id: usize| {
            let t = self.threads.get(&Agent::key_of_id(id));
            let busy = t.is_some_and(|t| t.busy.is_some() || t.asking().is_some());
            let slot = self.board_slot(id).is_some();
            let thread = t.and_then(|t| t.session.clone());
            Session {
                id,
                ready: !busy || slot,
                running: slot || thread.is_some(),
                thread,
            }
        };
        self.zendo_ids().into_iter().map(session).collect()
    }

    /// The key of the thread of zendo session `id`: an agent session or a fork.
    fn key_of_id(id: usize) -> String {
        if id < app::SESSIONS {
            app::session_key(id)
        } else {
            side_chats::fork_key(id)
        }
    }
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
