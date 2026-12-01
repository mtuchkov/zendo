//! The board component in the app (BOARD, ADR 0021): the parent gives it the threads of the
//! sessions, delivers what it won, and decides the deliveries with the sessions (COMP-3, COMP-7).
use super::*;
use crate::board::SessionInfo;
use crate::core::board_link::{Msg as BoardMsg, Out as BoardOut};
pub(crate) use crate::core::board_link::BOARD_REQUEST;

impl App {
    /// The agent of session `n` runs: a thread with an agent session, or Claude Code (BOARD-3).
    pub(crate) fn board_running(&self, n: usize) -> bool {
        self.cli.running(n) || self.threads.get(&session_key(n)).is_some_and(|t| t.session.is_some())
    }

    /// The board is a subscription while zendo has one: the source watches the journal and the
    /// processes of the posts, and beats.
    pub(crate) fn board_sub(&self) -> Option<Sub> {
        let dir = self.board.dir.clone()?;
        let repo = self.board.repo.clone();
        let posts = self.board.state.live_posts().filter(|p| p.post.repo == repo).filter_map(|p| Some((p.post.id.clone(), p.post.pid?, p.post.start))).collect();
        let sessions = (0..SESSIONS).map(|n| SessionInfo { id: n, name: self.session_name(n).unwrap_or_default(), state: self.board_state(n).into() }).collect();
        Some(Sub::Board(BoardWatch { dir, repo, posts, sessions }))
    }

    /// A message of the board: the messages that it won go to their sessions; with the newest
    /// state, the parent decides the deliveries (BOARD-2, BOARD-10, BOARD-21).
    pub fn board_msg(&mut self, msg: BoardMsg) {
        for out in self.board.update(msg) {
            match out {
                BoardOut::Won { session, msgs } => self.board_send(session, &msgs),
                BoardOut::Decide => {
                    self.board_deliver();
                    self.board_watched();
                    self.board_choose();
                }
                BoardOut::Command(cmd) => self.out.push(cmd),
                BoardOut::Context(_) => {}
            }
        }
    }

    /// After a message: the board reads the journal when its source told a change, and decides
    /// what follows from the board and from the sessions as they are now. One command runs at a
    /// time: while one runs, the state of the board is not the newest.
    pub fn board_tick(&mut self) {
        let threads = (0..SESSIONS).map(|n| self.threads.get(&session_key(n)).and_then(|t| t.session.clone())).collect();
        self.board_msg(BoardMsg::Tick(threads));
    }

    pub(crate) fn board_state_name(&self, n: usize) -> &'static str {
        self.board_state(n)
    }

    fn board_state(&self, n: usize) -> &'static str {
        let t = self.threads.get(&session_key(n));
        match () {
            _ if self.cli.running(n) => "claude code",
            _ if t.is_some_and(|t| t.busy.is_some()) => "works",
            _ if t.is_some_and(|t| t.asking().is_some()) => "waits",
            _ if t.is_some_and(|t| t.session.is_some()) => "idle",
            _ => "no thread",
        }
    }

    /// The posts that session `n` did not see yet, and the posts whose lease expired since it saw
    /// them, as context of its next question (BOARD-17).
    pub fn board_posts_context(&mut self, n: usize) -> String {
        let now = self.now.local.timestamp_millis().max(0) as u64;
        let outs = self.board.update(BoardMsg::Context { n, now });
        outs.into_iter().find_map(|out| if let BoardOut::Context(text) = out { Some(text) } else { None }).unwrap_or_default()
    }
}
