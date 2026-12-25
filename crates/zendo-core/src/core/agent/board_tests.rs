//! The board of the agent group without the root (COMP-4): after a message the group ticks its
//! board with the sessions as its threads, its terminals and its forks know them, and builds the
//! subscription of the board. The tests give the group messages only.
use super::super::{Agent, Cmd, Msg, Out, Settle, Sub};
use crate::core::agent::board_link::{self, BoardAsk, Cmd as BoardCmd};
use crate::core::agent::support;
use crate::core::agent::{conversation::transcript, side_chats, terms_io};
use crate::core::shared::agent::{Question, session_key};
use crate::core::shared::board::{self, Event, SessionInfo};
use crate::core::shared::session::{Fact, News, SLOTS, State};
use crate::core::shared::{Ask, At, Item, Outgoing, SESSIONS};
use crate::core::times;
use crate::text::session_ids as ids;
use std::path::{Path, PathBuf};

fn at() -> At {
    times::now()
}

/// The thread of agent session `n` has the Claude session `id`.
fn session(g: &mut Agent, n: usize, id: &str) {
    let msg = transcript::Msg::Session {
        key: session_key(n),
        id: id.into(),
        resumed: false,
    };
    g.update(support::to_thread(msg), at());
}

/// The thread of agent session `n` answers a question.
fn busy(g: &mut Agent, n: usize) {
    let send = transcript::Msg::Send {
        key: session_key(n),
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
    g.update(support::to_thread(send), at());
}

/// The agent asks the user a question in the thread of agent session `n`, which waits for the
/// answer (ACT-4).
fn asking(g: &mut Agent, n: usize) {
    let question = Question {
        field: "f".into(),
        text: "which".into(),
        choices: vec![("a".into(), "A".into())],
        many: false,
        other: None,
    };
    let item = Item::Question(Box::new(Ask::new(7, vec![question])));
    let msg = transcript::Msg::Item {
        key: session_key(n),
        item,
    };
    g.update(support::to_thread(msg), at());
}

/// The terminals of the slots `slots` run Claude Code, as the runtime tells.
fn terminals_run(g: &mut Agent, slots: &[usize]) {
    let mut facts = vec![None; SLOTS];
    for n in slots {
        facts[*n] = Some(Fact {
            state: State::Works,
            pid: Some(7),
            busy: true,
            pending: None,
            result: None,
        });
    }
    let news = News {
        facts,
        ..News::default()
    };
    let msg = terms_io::Msg::News(terms_io::News::Terms(Box::new(news)));
    g.update(Msg::Terms(msg), at());
}

/// The group of a zendo with a board in `/b` for the repository `zendo`.
fn with_board() -> Agent {
    let mut g = Agent::default();
    g.update(Msg::board_open(PathBuf::from("/b"), "zendo".into()), at());
    g
}

/// A message of session 4 to every session that runs on the board.
fn to_all(g: &mut Agent) {
    let msg = board::Msg {
        id: "m1".into(),
        repo: "zendo".into(),
        from: 4,
        to: Some("all".into()),
        kind: board::Kind::Question,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: "hi".into(),
    };
    let line = board::Line {
        at: 1,
        ev: board::Event::Msg(msg),
    };
    g.update(Msg::from(board_link::Msg::Events(vec![line])), at());
}

/// The board commands among the outs of the group when it settles after a message.
fn ticked(g: &mut Agent) -> Vec<BoardAsk> {
    g.update(Msg::Settle(Settle::default()), at())
        .into_iter()
        .filter_map(|o| match o {
            Out::BoardCmd(Cmd::Board(BoardCmd { ask, .. })) => Some(ask),
            _ => None,
        })
        .collect()
}

/// The sessions that claim a message of the board.
fn claimants(asks: &[BoardAsk]) -> Vec<usize> {
    asks.iter()
        .filter_map(|a| match a {
            BoardAsk::Claim(claims) => Some(claims.iter().map(|(n, _)| *n).collect::<Vec<_>>()),
            _ => None,
        })
        .flatten()
        .collect()
}

// COMP-3, COMP-7, BOARD-7, BOARD-15 (#314): after a message, the root only tells the group to
// settle: the group ticks its board with the sessions as its threads know them, so a new Claude
// session of an agent session ends the thread of the board.
#[test]
fn the_group_tells_its_board_the_sessions_as_it_knows_them() {
    let mut g = with_board();
    session(&mut g, 0, "a");
    assert!(ticked(&mut g).is_empty());
    session(&mut g, 0, "b");
    let asks = ticked(&mut g);
    let ended = |ask: &BoardAsk| matches!(ask, BoardAsk::Append(events) if matches!(events.as_slice(), [Event::ThreadEnd { session: 0, .. }]));
    assert!(asks.iter().any(ended), "{asks:?}");
}

// BOARD-3, COMP-3 (#314): a session takes a message of the board while an agent runs in it (a thread
// with an agent session, or Claude Code) and it waits for nothing (no answer runs, or Claude Code
// runs it): an idle thread takes it, a busy thread and a session with no agent do not.
#[test]
fn a_session_takes_the_board_while_its_agent_runs_and_waits_for_nothing() {
    let mut g = with_board();
    to_all(&mut g);
    session(&mut g, 0, "a");
    session(&mut g, 1, "b");
    busy(&mut g, 1);
    assert_eq!(claimants(&ticked(&mut g)), [0]);
}

// BOARD-3, FORK-20, COMP-3 (#314): Claude Code in the terminal of a session runs its agent and takes
// the board, also while the thread is busy.
#[test]
fn claude_code_in_its_terminal_takes_the_board() {
    let mut g = with_board();
    to_all(&mut g);
    session(&mut g, 2, "c");
    busy(&mut g, 2);
    terminals_run(&mut g, &[2, 3]);
    assert_eq!(claimants(&ticked(&mut g)), [2, 3]);
}

// BOARD-3, ADR 0021, ACT-4, COMP-3 (#314): a session whose question waits for the user does not
// take a message of the board, and its state on the board is "waits"; while Claude Code runs it in
// its terminal, it takes the message.
#[test]
fn a_session_whose_question_waits_takes_the_board_only_in_claude_code() {
    let mut g = with_board();
    to_all(&mut g);
    session(&mut g, 0, "a");
    asking(&mut g, 0);
    assert_eq!(g.session_state(0), "waits");
    assert!(ticked(&mut g).is_empty(), "the question waits");
    terminals_run(&mut g, &[0]);
    assert_eq!(claimants(&ticked(&mut g)), [0]);
}

// BOARD-3, ADR 0021, FORK-18, FORK-20, COMP-2 (#314): the group tells the zendo sessions with their
// forks, the slot that runs each in a terminal, and the state of each on the board: no thread, idle
// with a Claude session, works while it answers, Claude Code while its terminal runs.
#[test]
fn the_group_tells_the_sessions_their_terminals_and_their_states() {
    let mut g = Agent::default();
    assert_eq!(g.zendo_ids(), (0..SESSIONS).collect::<Vec<_>>());
    let fork = ids::fork(0, 0);
    let open = side_chats::Msg::OpenFork {
        session: 0,
        id: fork,
        show: false,
    };
    g.update(Msg::Sides(open), at());
    assert_eq!(g.zendo_ids().last(), Some(&fork));
    assert_eq!(g.session_state(0), "no thread");
    session(&mut g, 0, "a");
    assert_eq!(g.session_state(0), "idle");
    busy(&mut g, 0);
    assert_eq!(g.session_state(0), "works");
    let outs = g.update(
        Msg::Terms(terms_io::Msg::ForkSlot {
            zid: fork,
            held: None,
        }),
        at(),
    );
    let Some(Out::ForkSlot(Some(slot))) = outs.first() else {
        panic!("a slot for the fork: {outs:?}")
    };
    let slot = *slot;
    assert_eq!(g.board_slot(fork), None, "its terminal does not run yet");
    terminals_run(&mut g, &[0, slot]);
    assert_eq!((g.board_slot(0), g.board_slot(fork)), (Some(0), Some(slot)));
    assert_eq!(
        (g.session_state(0), g.session_state(fork)),
        ("claude code", "claude code")
    );
    assert_eq!(g.board_slot(1), None);
}

// COMP-3, ADR 0021, BOARD-3 (#314): the group builds the subscription of its board, while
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
    g.update(Msg::board_open(PathBuf::from("/b"), "zendo".into()), at());
    assert!(g.has_board());
    let sub = g.board_sub(sessions());
    assert!(
        matches!(&sub, Some(Sub::Board(w)) if w.dir == Path::new("/b") && w.repo == "zendo" && w.posts.is_empty() && w.sessions == sessions()),
        "{sub:?}"
    );
}

// ADR 0021, BOARD-17, COMP-11: the group tells the folder, the repository and the state of its
// board as plain facts; with no board it has none.
#[test]
fn the_group_tells_its_board_as_facts() {
    let mut g = Agent::default();
    assert_eq!((g.board_dir(), g.board_repo()), (None, String::new()));
    g.update(Msg::board_open("/board".into(), "repo".into()), at());
    assert_eq!(g.board_dir().as_deref(), Some(Path::new("/board")));
    assert_eq!(g.board_repo(), "repo");
    assert_eq!(g.board_posts(), Vec::<bool>::new());
    assert_eq!(g.board_history(), 0);
    assert!(!g.board_has("no such message"));
    assert_eq!(g.board_taken(0), Vec::<String>::new());
}
