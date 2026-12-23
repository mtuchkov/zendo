//! The message board of the agent group in the app (BOARD, ADR 0021): the root tells the group to
//! tick its board after a message, delivers what the board won, and writes into the chats what it
//! tells (COMP-3, COMP-7).
use super::{App, Cmd, Commands, Sub};
use crate::core::shared::board::SessionInfo;

use crate::core::agent;
use crate::core::app::side_info::{zendo_ids, zendo_name};
use crate::core::app::{board_deliver, events};

/// The slot of the terminal that runs zendo session `id` now: of an agent session or of a fork
/// (FORK-20).
pub(crate) fn board_slot(app: &App, id: usize) -> Option<usize> {
    app.agent.board_slot(id)
}

/// The board is a subscription of the agent group while zendo has one: the source watches the
/// journal and the processes of the posts, and beats with the sessions as they are (BOARD-22). The
/// sessions are built only while zendo has a board.
pub(crate) fn board_sub(app: &App) -> Option<Sub> {
    if !app.agent.has_board() {
        return None;
    }
    let sessions = zendo_ids(app)
        .into_iter()
        .map(|n| SessionInfo {
            id: n,
            name: zendo_name(app, n).unwrap_or_default(),
            state: app.agent.session_state(n).into(),
        })
        .collect();
    app.agent.board_sub(sessions).map(Sub::Agent)
}

/// After a message: the board reads the journal when its source told a change, and decides what
/// follows from the board and from the sessions as the agent group knows them now. While an ask of
/// the board waits for its answer, the state of the board is not the newest, and the board waits.
pub fn board_tick(app: &mut App, cmds: &mut Commands) {
    events::agent_msg(app, cmds, agent::Msg::board_tick(app.cfg.offline));
}

pub(crate) fn board_state_name(app: &App, n: usize) -> &'static str {
    app.agent.session_state(n)
}

/// The posts that session `n` did not see yet, and the posts whose lease expired since it saw
/// them, as context of its next question (BOARD-17).
pub fn board_posts_context(app: &mut App, n: usize) -> String {
    let now = app.now.local.timestamp_millis().max(0) as u64;
    let outs = app.agent.update(agent::Msg::board_context(n, now), app.now);
    let context = |out| {
        if let agent::Out::BoardContext(text) = out {
            Some(text)
        } else {
            None
        }
    };
    outs.into_iter().find_map(context).unwrap_or_default()
}

/// What the board tells: the messages that it won go to their sessions, and the chats get what
/// it tells (BOARD-2, BOARD-10, BOARD-21, BOARD-37); its command goes in the order of the outs.
/// The posts of a session go to the caller that asked for them (`board_posts_context`).
pub(crate) fn board_said(app: &mut App, cmds: &mut Commands, out: agent::Out) {
    match out {
        agent::Out::BoardWon { session, msgs } => {
            board_deliver::board_send(app, cmds, session, &msgs)
        }
        agent::Out::BoardHeld(r) => board_deliver::board_held(app, cmds, r),
        agent::Out::BoardWatched { session, msg } => {
            board_deliver::board_show_watched(app, cmds, session, &msg)
        }
        agent::Out::BoardAsk { request, msg } => board_deliver::board_ask(app, cmds, request, &msg),
        agent::Out::BoardCmd(cmd) => cmds.push(Cmd::Agent(cmd)),
        agent::Out::BoardContext(_) => {}
        // `agent_said` gives only the outs of the board here: another one is a defect of its
        // routing (COMP-3).
        other => debug_assert!(
            false,
            "`agent_said` gave `board_said` another out: {other:?}"
        ),
    }
}
