//! The board component in the app (BOARD, ADR 0021): the parent tells it the sessions as they
//! are, delivers what it won, and writes into the chats what it tells (COMP-3, COMP-7).
use super::{App, BoardWatch, Cmd, Commands, SESSIONS, Sub};
use crate::board::SessionInfo;
use crate::core::board_link::{Msg as BoardMsg, Out as BoardOut};

use crate::core::app::side_info::{key_of_id, zendo_ids, zendo_name};
use crate::core::app::{board_deliver, cli, events};
use crate::core::{agent, board_link};

/// The agent of zendo session `n` runs: a thread with an agent session, or Claude Code (BOARD-3).
fn board_running(app: &App, n: usize) -> bool {
    board_slot(app, n).is_some()
        || app
            .agent
            .threads()
            .get(&key_of_id(n))
            .is_some_and(|t| t.session.is_some())
}

/// The slot of the terminal that runs zendo session `id` now: of an agent session or of a fork
/// (FORK-20).
pub(crate) fn board_slot(app: &App, id: usize) -> Option<usize> {
    let n = if id < SESSIONS {
        Some(id)
    } else {
        cli::fork_slot_running(app, id)
    };
    n.filter(|n| app.agent.cli().running(*n))
}

/// The board is a subscription while zendo has one: the source watches the journal and the
/// processes of the posts, and beats.
pub(crate) fn board_sub(app: &App) -> Option<Sub> {
    let dir = app.agent.board().dir().clone()?;
    let repo = app.agent.board().repo().clone();
    let posts = app
        .agent
        .board()
        .state()
        .live_posts()
        .filter(|p| p.post.repo == repo)
        .filter_map(|p| Some((p.post.id.clone(), p.post.pid?, p.post.start)))
        .collect();
    let sessions = zendo_ids(app)
        .into_iter()
        .map(|n| SessionInfo {
            id: n,
            name: zendo_name(app, n).unwrap_or_default(),
            state: board_state(app, n).into(),
        })
        .collect();
    Some(Sub::Board(BoardWatch {
        dir,
        repo,
        posts,
        sessions,
    }))
}

/// After a message: the board reads the journal when its source told a change, and decides
/// what follows from the board and from the sessions as they are now. While an ask of the board
/// waits for its answer, the state of the board is not the newest, and the board waits.
pub fn board_tick(app: &mut App, cmds: &mut Commands) {
    let session = |id: usize| {
        let t = app.agent.threads().get(&key_of_id(id));
        let busy = t.is_some_and(|t| t.busy.is_some() || t.asking().is_some());
        board_link::Session {
            id,
            thread: t.and_then(|t| t.session.clone()),
            ready: !busy || board_slot(app, id).is_some(),
            running: board_running(app, id),
        }
    };
    let sessions = zendo_ids(app).into_iter().map(session).collect();
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Board(BoardMsg::Tick {
            sessions,
            offline: app.cfg.offline,
        }),
    );
}

pub(crate) fn board_state_name(app: &App, n: usize) -> &'static str {
    board_state(app, n)
}

/// The posts that session `n` did not see yet, and the posts whose lease expired since it saw
/// them, as context of its next question (BOARD-17).
pub fn board_posts_context(app: &mut App, n: usize) -> String {
    let now = app.now.local.timestamp_millis().max(0) as u64;
    let outs = app
        .agent
        .update(agent::Msg::Board(BoardMsg::Context { n, now }), app.now);
    let context = |out| {
        if let agent::Out::Board(BoardOut::Context(text)) = out {
            Some(text)
        } else {
            None
        }
    };
    outs.into_iter().find_map(context).unwrap_or_default()
}

/// The posts that the next question of session `n` carries, read with no change: a query
/// (BOARD-17, CORE-3).
pub fn posts_context(app: &App, n: usize) -> String {
    let now = app.now.local.timestamp_millis().max(0) as u64;
    app.agent.board().unseen_posts(n, now)
}

fn board_state(app: &App, n: usize) -> &'static str {
    let t = app.agent.threads().get(&key_of_id(n));
    match () {
        _ if board_slot(app, n).is_some() => "claude code",
        _ if t.is_some_and(|t| t.busy.is_some()) => "works",
        _ if t.is_some_and(|t| t.asking().is_some()) => "waits",
        _ if t.is_some_and(|t| t.session.is_some()) => "idle",
        _ => "no thread",
    }
}

/// What the board tells: the messages that it won go to their sessions, and the chats get what
/// it tells (BOARD-2, BOARD-10, BOARD-21, BOARD-37).
pub(crate) fn board_said(app: &mut App, cmds: &mut Commands, out: BoardOut) {
    match out {
        BoardOut::Won { session, msgs } => board_deliver::board_send(app, cmds, session, &msgs),
        BoardOut::Held(r) => board_deliver::board_held(app, cmds, r),
        BoardOut::Watched { session, msg } => {
            board_deliver::board_show_watched(app, cmds, session, &msg)
        }
        BoardOut::Ask { request, msg } => board_deliver::board_ask(app, cmds, request, &msg),
        BoardOut::Command(cmd) => cmds.push(Cmd::agent(cmd)),
        BoardOut::Context(_) | BoardOut::Replied => {}
    }
}
