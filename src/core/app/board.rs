//! The board component in the app (BOARD, ADR 0021): the parent tells it the sessions as they
//! are, delivers what it won, and writes into the chats what it tells (COMP-3, COMP-7).
use super::*;
use crate::board::SessionInfo;
use crate::core::board_link::{Msg as BoardMsg, Out as BoardOut};

impl App {
    /// The agent of session `n` runs: a thread with an agent session, or Claude Code (BOARD-3).
    pub(crate) fn board_running(&self, n: usize) -> bool {
        self.agent.cli.running(n) || self.agent.threads.get(&session_key(n)).is_some_and(|t| t.session.is_some())
    }

    /// The board is a subscription while zendo has one: the source watches the journal and the
    /// processes of the posts, and beats.
    pub(crate) fn board_sub(&self) -> Option<Sub> {
        let dir = self.agent.board.dir.clone()?;
        let repo = self.agent.board.repo.clone();
        let posts = self.agent.board.state.live_posts().filter(|p| p.post.repo == repo).filter_map(|p| Some((p.post.id.clone(), p.post.pid?, p.post.start))).collect();
        let sessions = (0..SESSIONS).map(|n| SessionInfo { id: n, name: crate::agent::work::names::session_name(self, n).unwrap_or_default(), state: board_state(self, n).into() }).collect();
        Some(Sub::Board(BoardWatch { dir, repo, posts, sessions }))
    }

    /// After a message: the board reads the journal when its source told a change, and decides
    /// what follows from the board and from the sessions as they are now. One command runs at a
    /// time: while one runs, the state of the board is not the newest.
    pub fn board_tick(&mut self) {
        let session = |n: usize| {
            let t = self.agent.threads.get(&session_key(n));
            let busy = t.is_some_and(|t| t.busy.is_some() || t.asking().is_some());
            crate::core::board_link::Session { thread: t.and_then(|t| t.session.clone()), ready: !busy || self.agent.cli.running(n), running: self.board_running(n) }
        };
        let sessions = (0..SESSIONS).map(session).collect();
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Board(BoardMsg::Tick { sessions, offline: self.cfg.offline }));
    }

    pub(crate) fn board_state_name(&self, n: usize) -> &'static str {
        board_state(self, n)
    }

    /// The posts that session `n` did not see yet, and the posts whose lease expired since it saw
    /// them, as context of its next question (BOARD-17).
    pub fn board_posts_context(&mut self, n: usize) -> String {
        let now = self.now.local.timestamp_millis().max(0) as u64;
        let outs = self.agent.update(crate::core::agent::Msg::Board(BoardMsg::Context { n, now }), self.now.instant);
        let context = |out| if let crate::core::agent::Out::Board(BoardOut::Context(text)) = out { Some(text) } else { None };
        outs.into_iter().find_map(context).unwrap_or_default()
    }
}

fn board_state(app: &App, n: usize) -> &'static str {
    let t = app.agent.threads.get(&session_key(n));
    match () {
        _ if app.agent.cli.running(n) => "claude code",
        _ if t.is_some_and(|t| t.busy.is_some()) => "works",
        _ if t.is_some_and(|t| t.asking().is_some()) => "waits",
        _ if t.is_some_and(|t| t.session.is_some()) => "idle",
        _ => "no thread",
    }
}

/// What the board tells: the messages that it won go to their sessions, and the chats get what
/// it tells (BOARD-2, BOARD-10, BOARD-21, BOARD-37).
pub(crate) fn board_said(app: &mut App, out: BoardOut) {
    match out {
        BoardOut::Won { session, msgs } => crate::app::board_deliver::board_send(app, session, &msgs),
        BoardOut::Held(r) => crate::app::board_deliver::board_held(app, r),
        BoardOut::Watched { session, msg } => crate::app::board_deliver::board_show_watched(app, session, &msg),
        BoardOut::Ask { request, msg } => crate::app::board_deliver::board_ask(app, request, &msg),
        BoardOut::Command(cmd) => app.out.push(cmd),
        BoardOut::Context(_) | BoardOut::Replied => {}
    }
}
