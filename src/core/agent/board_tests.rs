//! The board of the agent group without the root (COMP-4): the group tells its board the sessions
//! as its threads and its terminals know them, and builds the subscription of the board.
use super::super::{Agent, Cmd, Msg, Out, Sub};
use crate::core::app::Outgoing;
use crate::core::board_link::{BoardAsk, Cmd as BoardCmd};
use crate::core::shared::board::{Event, SessionInfo};
use crate::core::{app, transcript};
use crate::testing;
use std::path::{Path, PathBuf};

/// The thread of agent session 0 has the Claude session `id`.
fn session(g: &mut Agent, id: &str) {
    let msg = transcript::Msg::Session {
        key: app::session_key(0),
        id: id.into(),
        resumed: false,
    };
    transcript::update(&mut g.threads, msg, testing::now());
}

/// The board commands among the outs of the group.
fn board_asks(outs: &[Out]) -> Vec<&BoardAsk> {
    outs.iter()
        .filter_map(|o| match o {
            Out::BoardCmd(Cmd::Board(BoardCmd { ask, .. })) => Some(ask),
            _ => None,
        })
        .collect()
}

// COMP-3, COMP-7, BOARD-7, BOARD-15 (#314): after a message, the root only tells the group to tick
// its board: the group tells the board the sessions as its threads know them, so a new Claude
// session of an agent session ends the thread of the board.
#[test]
fn the_group_tells_its_board_the_sessions_as_it_knows_them() {
    let mut g = Agent::default();
    g.update(
        Msg::board_open(PathBuf::from("/b"), "zendo".into()),
        testing::now(),
    );
    session(&mut g, "a");
    let first = g.update(Msg::board_tick(false), testing::now());
    assert!(board_asks(&first).is_empty(), "{first:?}");
    session(&mut g, "b");
    let outs = g.update(Msg::board_tick(false), testing::now());
    let ended = |ask: &&BoardAsk| matches!(ask, BoardAsk::Append(events) if matches!(events.as_slice(), [Event::ThreadEnd { session: 0, .. }]));
    assert!(board_asks(&outs).iter().any(ended), "{outs:?}");
}

// BOARD-3, BOARD-22, FORK-18, COMP-2 (#314): the group tells the zendo sessions, and the state of
// each on the board from its thread: no thread, idle with a Claude session, works while it answers.
#[test]
fn the_group_tells_the_state_of_each_session_on_the_board() {
    let mut g = Agent::default();
    assert_eq!(g.zendo_ids(), (0..app::SESSIONS).collect::<Vec<_>>());
    assert_eq!(g.session_state(0), "no thread");
    session(&mut g, "a");
    assert_eq!(g.session_state(0), "idle");
    assert_eq!(g.board_slot(0), None, "no terminal runs");
    let send = transcript::Msg::Send {
        key: app::session_key(0),
        out: Outgoing {
            question: "q".into(),
            text: String::new(),
            attach: Vec::new(),
            reads: Vec::new(),
            sent: None,
            command: false,
            n: 1,
            fresh: false,
        },
        known: None,
    };
    transcript::update(&mut g.threads, send, testing::now());
    assert_eq!(g.session_state(0), "works");
    assert_eq!(g.session_state(1), "no thread");
}

// COMP-3, ADR 0021, BOARD-3, BOARD-22 (#314): the group builds the subscription of its board, while
// it has one, with the sessions that the root names.
#[test]
fn the_group_builds_the_subscription_of_its_board() {
    let mut g = Agent::default();
    let sessions = || {
        vec![SessionInfo {
            id: 0,
            name: "one".into(),
            state: "idle".into(),
        }]
    };
    assert!(
        !g.has_board() && g.board_sub(sessions()).is_none(),
        "no board"
    );
    g.update(
        Msg::board_open(PathBuf::from("/b"), "zendo".into()),
        testing::now(),
    );
    assert!(g.has_board());
    let sub = g.board_sub(sessions());
    assert!(
        matches!(&sub, Some(Sub::Board(w)) if w.dir == Path::new("/b") && w.repo == "zendo" && w.posts.is_empty() && w.sessions == sessions()),
        "{sub:?}"
    );
}
