//! The sessions group alone (COMP-4): a model and a message, and its outs, with no other group.
use super::{Msg, Out, Sessions};
use crate::core::shared::agent::FORK_ASK;
use crate::core::shared::agent::{NamesOut, Pick, SideOut};
use crate::core::shared::board::{self, BoardAsk, BoardNews, BoardOut, Cmd as BoardCmd};
use crate::core::shared::items::Told;
use crate::core::shared::session::{Fact, News, SLOTS, State, TermNews};
use crate::core::times;

/// The sessions after the message `msg`, where the agent copies a session unless `cannot_fork`,
/// and the names wait while `names_wait`.
fn step(s: &mut Sessions, msg: Msg, (cannot_fork, names_wait): (bool, bool)) -> Vec<Out> {
    s.update(msg, times::now().instant, (cannot_fork, names_wait))
}

/// The answer `value` of the user to the question `request`.
fn reply(request: u64, value: &str) -> Msg {
    let pick = Pick {
        values: vec![value.to_string()],
        ..Pick::default()
    };
    Msg::Reply {
        request,
        picks: Some(vec![pick]),
    }
}

// FORK-10, BOARD-10, ASK-1, COMP-7: the answer of the user to an edit of a fork outside its
// worktree goes to the permission of the agent with the request of the agent; an answer that no
// fork and no board asked goes on for the agent.
#[test]
fn the_sessions_route_the_answer_of_the_user() {
    let mut s = Sessions::default();
    let outs = step(&mut s, reply(FORK_ASK + 4, "once"), (false, false));
    assert!(
        matches!(&outs[..], [Out::Sides(SideOut::Allow { request: 4, option: Some(o) })] if o == "once"),
        "{outs:?}"
    );
    let outs = step(&mut s, reply(7, "yes"), (false, false));
    assert!(
        matches!(
            &outs[..],
            [Out::Unreplied {
                request: 7,
                picks: Some(_)
            }]
        ),
        "{outs:?}"
    );
}

// ASIDE-6, FORK-9, COMP-3: an agent that copies no session gets no side chat and no number for a
// fork; the sessions tell why, and open nothing.
#[test]
fn the_sessions_refuse_the_tabs_of_an_agent_that_copies_no_session() {
    let mut s = Sessions::default();
    let outs = step(&mut s, Msg::side_open(0), (true, false));
    assert!(
        matches!(&outs[..], [Out::Refused(why)] if why.contains("no side chats")),
        "{outs:?}"
    );
    assert!(s.side_tabs(0).is_empty());
    let outs = step(&mut s, Msg::side_ask_number(0, 0, 1), (true, false));
    assert!(
        matches!(&outs[..], [Out::Refused(why)] if why.contains("cannot copy a session")),
        "{outs:?}"
    );
    let outs = step(&mut s, Msg::side_open(0), (false, false));
    assert!(
        matches!(&outs[..], [Out::Sides(SideOut::Opened { .. })]),
        "{outs:?}"
    );
}

// PROFILE-14, NAMES-21, NAMES-1: while the names wait, a due check asks no name; else the question
// goes up, and the sessions know when they asked.
#[test]
fn the_names_ask_only_while_they_do_not_wait() {
    let check = || {
        let told = Told {
            asked: true,
            complete: true,
            size: 100,
        };
        Msg::name_check(0, "c".into(), told, None, times::now().instant)
    };
    let mut s = Sessions::default();
    assert!(step(&mut s, check(), (false, true)).is_empty());
    assert_eq!(s.name_asked("c"), None);
    let outs = step(&mut s, check(), (false, false));
    assert!(
        matches!(&outs[..], [Out::Names(NamesOut::Ask { n: 0, id })] if id == "c"),
        "{outs:?}"
    );
    assert_eq!(s.name_asked("c"), Some(100));
}

/// A board in `/b` for the repository `zendo`, with a message `kind` of session 4 to `to`.
fn with_board(to: Option<&str>, kind: board::Kind) -> Sessions {
    let mut s = Sessions::default();
    step(
        &mut s,
        Msg::board_open("/b".into(), "zendo".into()),
        (false, false),
    );
    let msg = board::Msg {
        id: "m1".into(),
        repo: "zendo".into(),
        from: 4,
        to: to.map(str::to_string),
        kind,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: "hi".into(),
    };
    let line = board::Line {
        at: 1,
        ev: board::Event::Msg(msg),
    };
    step(
        &mut s,
        Msg::from(BoardNews::Events(vec![line])),
        (false, false),
    );
    s
}

/// The terminal of slot `n` runs Claude Code, as the runtime tells.
fn terminal_runs(s: &mut Sessions, n: usize) {
    let mut facts = vec![None; SLOTS];
    facts[n] = Some(Fact {
        state: State::Works,
        pid: Some(7),
        busy: true,
        pending: None,
        result: None,
    });
    let news = News {
        facts,
        ..News::default()
    };
    step(
        s,
        Msg::from(TermNews::Terms(Box::new(news))),
        (false, false),
    );
}

/// The sessions that claim a message of the board among the outs.
fn claimants(outs: &[Out]) -> Vec<usize> {
    let claims = |o: &Out| match o {
        Out::Board(BoardOut::Command(BoardCmd {
            ask: BoardAsk::Claim(claims),
            ..
        })) => Some(claims.iter().map(|(n, _)| *n).collect::<Vec<_>>()),
        _ => None,
    };
    outs.iter().filter_map(claims).flatten().collect()
}

// BOARD-3, FORK-20, COMP-4 (#314): the sessions alone decide the slots on the board: Claude Code
// in the terminal of a session runs its agent and waits for nothing, so the session takes the
// board also while its thread is busy and has no agent session; a session with no agent and no
// terminal does not take it.
#[test]
fn claude_code_in_its_terminal_takes_the_board_of_the_sessions() {
    let mut s = with_board(Some("all"), board::Kind::Question);
    terminal_runs(&mut s, 2);
    let tick = Msg::Tick {
        threads: vec![(0, true, None), (2, false, None)],
        offline: false,
    };
    let outs = step(&mut s, tick, (false, false));
    assert_eq!(claimants(&outs), [2], "{outs:?}");
}

// BOARD-10, COMP-4, COMP-7: the answer of the user to a question of the board goes to the board
// alone: the choice goes to the journal, and nothing goes on for the agent.
#[test]
fn the_answer_to_a_question_of_the_board_stays_with_the_board() {
    let mut s = with_board(None, board::Kind::Task);
    let tick = Msg::Tick {
        threads: Vec::new(),
        offline: false,
    };
    let outs = step(&mut s, tick, (false, false));
    let Some(request) = outs.iter().find_map(|o| match o {
        Out::Board(BoardOut::Ask { request, .. }) => Some(*request),
        _ => None,
    }) else {
        panic!("the board asks who takes the task: {outs:?}")
    };
    let outs = step(&mut s, reply(request, "2"), (false, false));
    let chose = |o: &Out| {
        matches!(o, Out::Board(BoardOut::Command(BoardCmd { ask: BoardAsk::Append(events), .. }))
            if matches!(events.as_slice(), [board::Event::Choice { to: Some(2), .. }]))
    };
    assert!(outs.iter().any(chose), "{outs:?}");
    assert!(
        !outs.iter().any(|o| matches!(o, Out::Unreplied { .. })),
        "{outs:?}"
    );
}
