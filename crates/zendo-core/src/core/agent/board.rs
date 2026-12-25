//! The message board in the agent group (BOARD, ADR 0021): the group tells its board the zendo
//! sessions as its threads, its terminals and its forks know them (COMP-7), and builds the
//! subscription of the board, so the root names no type of the board (COMP-2).
use super::{Agent, Msg, Out};
use crate::core::agent::board_link::{self, Session};
use crate::core::shared::At;
use crate::core::shared::SESSIONS;
use crate::core::shared::agent;
use crate::core::shared::board::{BoardWatch, SessionInfo};
use std::path::PathBuf;

/// A source of events that the agent group listens to (SUB-1, SUB-4).
#[derive(Clone, Debug, PartialEq)]
pub enum Sub {
    /// The journal of the message board and the processes of its posts; the source also writes
    /// the heartbeat of this zendo (ADR 0021, BOARD-22).
    Board(BoardWatch),
}

/// After a message: the board ticks with the sessions as the group knows them now; `offline`: no
/// agent runs in this zendo (BOARD-1 to BOARD-3).
pub(super) fn tick(g: &mut Agent, offline: bool, at: At, out: &mut Vec<Out>) {
    let sessions = g.board_sessions();
    let tick = board_link::Msg::Tick { sessions, offline };
    g.route(Msg::Board(tick), at, out);
}

impl Agent {
    /// The zendo sessions of this zendo: the agent sessions and their open forks (FORK-3,
    /// FORK-18).
    pub fn zendo_ids(&self) -> Vec<usize> {
        (0..SESSIONS).chain(self.sides.fork_ids()).collect()
    }

    /// The slot of the terminal that runs zendo session `id` now: of an agent session or of a
    /// fork (FORK-20).
    pub fn board_slot(&self, id: usize) -> Option<usize> {
        let n = if id < SESSIONS {
            Some(id)
        } else {
            self.cli.running_fork(id)
        };
        n.filter(|n| self.cli.running(*n))
    }

    /// The state of zendo session `id` on the board: Claude Code runs it, its thread works or
    /// waits for an answer of the user, it is idle with an agent session, or it has no thread; the
    /// heartbeat of this zendo carries it (ADR 0021).
    pub fn session_state(&self, id: usize) -> &'static str {
        let t = self.threads().get(&agent::key_of_id(id));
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

    /// The folder of the board, while zendo has one (ADR 0021).
    pub fn board_dir(&self) -> Option<PathBuf> {
        self.board.dir()
    }

    /// The repository on the board (ADR 0021).
    pub fn board_repo(&self) -> String {
        self.board.repo()
    }

    /// The live posts of the board, each with whether its lease expired (BOARD-17).
    pub fn board_posts(&self) -> Vec<bool> {
        self.board.posts()
    }

    /// The number of the posts of the recent history of the board (BOARD-17).
    pub fn board_history(&self) -> usize {
        self.board.history()
    }

    /// The board holds the message `id` (ADR 0021).
    pub fn board_has(&self, id: &str) -> bool {
        self.board.has(id)
    }

    /// The ids of the messages of this repository that zendo session `r` took (BOARD-9).
    pub fn board_taken(&self, r: usize) -> Vec<String> {
        self.board.taken(r)
    }

    /// Each zendo session as the board needs it: its agent session, whether it waits for nothing
    /// (no answer runs and no question waits, or Claude Code runs), and whether an agent runs in
    /// it (BOARD-3).
    fn board_sessions(&self) -> Vec<Session> {
        let session = |id: usize| {
            let t = self.threads().get(&agent::key_of_id(id));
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
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
