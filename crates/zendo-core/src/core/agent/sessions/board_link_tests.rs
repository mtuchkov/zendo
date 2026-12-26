//! The board alone (COMP-4).
use super::{BOARD_REQUEST, BoardAsk, BoardLink, Cmd, Event, Msg, Out, PathBuf, SESSIONS, Session};
use crate::core::shared::board;
use crate::core::shared::board::{BoardNews, FUSE};
use crate::text::session_ids as ids;

/// The commands among the outs of a step of the board.
fn commands(out: &[Out]) -> Vec<&Cmd> {
    out.iter()
        .filter_map(|o| {
            if let Out::Command(cmd) = o {
                Some(cmd)
            } else {
                None
            }
        })
        .collect()
}

/// Each command of `out` answered with no news: the board waits for none of them.
fn answer(b: &mut BoardLink, out: &[Out]) {
    commands(out).into_iter().for_each(|c| {
        drop(b.update(Msg::News(BoardNews::Done {
            ticket: c.ticket,
            won: Vec::new(),
        })))
    });
}

/// A tick after a message, with the sessions as the parent knows them (COMP-7).
fn tick_with(b: &mut BoardLink, sessions: Vec<Session>, offline: bool) -> Vec<Out> {
    b.update(Msg::Tick { sessions, offline })
}

/// The command of the stirred journal: a change that the source told, then a tick.
fn poll(b: &mut BoardLink) -> Vec<Out> {
    b.update(Msg::News(BoardNews::Stirred(Vec::new())));
    tick_with(b, Vec::new(), false)
}

// COMP-4, BOARD-7, BOARD-22, BOARD-37: the board alone: a tick with nothing to deliver gives
// nothing; a new thread of a session appends its end; the quit unbeats; the question of the user
// starts the fuse again.
#[test]
fn the_board_runs_alone() {
    let mut b = BoardLink::open("/board", "r".into());
    let session = |thread: &str| Session {
        id: 0,
        thread: Some(thread.into()),
        ready: true,
        running: true,
    };
    assert!(tick_with(&mut b, vec![session("a")], false).is_empty());
    let out = tick_with(&mut b, vec![session("b")], false);
    assert!(commands(&out).iter().any(|c| matches!(&c.ask, BoardAsk::Append(events) if matches!(events.as_slice(), [Event::ThreadEnd { session: 0, .. }]))), "{out:?}");
    answer(&mut b, &out);
    assert!(
        matches!(
            commands(&poll(&mut b))[..],
            [Cmd {
                ask: BoardAsk::Poll,
                ..
            }]
        ),
        "a stir reads the journal first"
    );
    assert!(matches!(
        commands(&b.update(Msg::Quit))[..],
        [Cmd {
            ask: BoardAsk::Unbeat,
            ..
        }]
    ));
    b.turns = 3;
    b.update(Msg::UserAsked);
    assert_eq!(b.turns, 0);
}

/// A message of session `from` of the repository `r`: to `to`, or a task without a target.
fn msg(id: &str, from: usize, to: Option<&str>, kind: board::Kind) -> board::Msg {
    board::Msg {
        id: id.into(),
        repo: "r".into(),
        from,
        to: to.map(str::to_string),
        kind,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: format!("text {id}"),
    }
}

fn line(at: u64, m: board::Msg) -> board::Line {
    board::Line {
        at,
        ev: Event::Msg(m),
    }
}

/// The sessions, each ready and running.
fn ready() -> Vec<Session> {
    (0..SESSIONS)
        .map(|id| Session {
            id,
            thread: None,
            ready: true,
            running: true,
        })
        .collect()
}

/// The ids of the messages of the board, in the order that it folded them.
fn ids(b: &BoardLink) -> Vec<&str> {
    b.state.msgs.iter().map(|(_, m)| m.id.as_str()).collect()
}

/// A tick with each session ready and running.
fn tick(b: &mut BoardLink) -> Vec<Out> {
    tick_with(b, ready(), false)
}

/// The request ids of the questions of the board among the outs.
fn requests(out: &[Out]) -> Vec<u64> {
    out.iter()
        .filter_map(|o| {
            if let Out::Ask { request, .. } = o {
                Some(*request)
            } else {
                None
            }
        })
        .collect()
}

/// A board with a question of session 1 to session 2 and a task of session 1 without a target.
fn question_and_task() -> BoardLink {
    let mut b = BoardLink::open("/board", "r".into());
    let question = line(1, msg("q", 1, Some("session:2"), board::Kind::Question));
    b.update(Msg::News(BoardNews::Events(vec![
        question,
        line(2, msg("t", 1, None, board::Kind::Task)),
    ])));
    b
}

// COMP-4, BOARD-2, BOARD-10, BOARD-12: the deliveries alone: a message for a session that waits
// for nothing is claimed; a task without a target asks once, with a request id of the board, and
// its reply appends the choice.
#[test]
fn the_board_decides_its_deliveries() {
    let mut b = question_and_task();
    let out = tick(&mut b);
    assert_eq!(requests(&out), [BOARD_REQUEST + 1], "{out:?}");
    let claim = commands(&out).into_iter().find(|c| matches!(&c.ask, BoardAsk::Claim(c) if c.iter().any(|(r, ids)| *r == 2 && ids == &["q".to_string()]))).cloned();
    let claim = claim.unwrap_or_else(|| panic!("the claim of the message: {out:?}"));
    assert!(
        tick(&mut b).is_empty(),
        "the board waits for the answer of its claim"
    );
    b.update(Msg::News(BoardNews::Done {
        ticket: claim.ticket,
        won: Vec::new(),
    }));
    let again = tick(&mut b);
    assert!(requests(&again).is_empty(), "the task asks once");
    answer(&mut b, &again);
    let reply = b.update(Msg::Reply {
        request: BOARD_REQUEST + 1,
        to: Some(3),
    });
    assert!(
        matches!(commands(&reply)[..], [Cmd { ask: BoardAsk::Append(events), .. }] if matches!(events[..], [Event::Choice { to: Some(3), .. }])),
        "{reply:?}"
    );
    assert!(matches!(reply.last(), Some(Out::Replied)), "{reply:?}");
}

// COMP-4, BOARD-37: after FUSE turns the fuse holds the messages, claims none of them, and says so
// once.
#[test]
fn the_fuse_holds_the_deliveries() {
    let mut b = question_and_task();
    b.turns = FUSE;
    let held = |out: &[Out]| out.iter().filter(|o| matches!(o, Out::Held(2))).count();
    let first = tick(&mut b);
    assert!(
        !commands(&first)
            .iter()
            .any(|c| matches!(c.ask, BoardAsk::Claim(_))),
        "the fuse claims nothing: {first:?}"
    );
    assert_eq!(held(&first), 1, "the fuse says it once");
    answer(&mut b, &first);
    assert_eq!(held(&tick(&mut b)), 0);
}

// COMP-4, COMP-6, TICKET-1, BOARD-1: each ask of the journal gives its command at once, also while
// the answer of another one waits, each with a ticket of its own; the model keeps no place in
// the journal and no queue of asks.
#[test]
fn an_ask_gives_its_command_at_once() {
    let mut b = BoardLink::open("/board", "r".into());
    b.update(Msg::News(BoardNews::Events(vec![line(
        1,
        msg("t", 1, None, board::Kind::Task),
    )])));
    let request = tick_with(&mut b, ready(), false).iter().find_map(|o| {
        if let Out::Ask { request, .. } = o {
            Some(*request)
        } else {
            None
        }
    });
    let polled = poll(&mut b);
    let [
        Cmd {
            dir,
            ticket: first,
            ask: BoardAsk::Poll,
        },
    ] = &commands(&polled)[..]
    else {
        panic!("one poll: {polled:?}")
    };
    assert_eq!(dir, &PathBuf::from("/board"));
    let reply = b.update(Msg::Reply {
        request: request.expect("the question of the task"),
        to: Some(2),
    });
    let [
        Cmd {
            ticket: second,
            ask: BoardAsk::Append(_),
            ..
        },
    ] = &commands(&reply)[..]
    else {
        panic!("the choice goes at once: {reply:?}")
    };
    let quit = b.update(Msg::Quit);
    let [
        Cmd {
            ticket: third,
            ask: BoardAsk::Unbeat,
            ..
        },
    ] = &commands(&quit)[..]
    else {
        panic!("the quit goes at once: {quit:?}")
    };
    let mut tickets = vec![*first, *second, *third];
    tickets.dedup();
    assert_eq!(
        tickets.len(),
        3,
        "each ask has a ticket of its own: {tickets:?}"
    );
}

// COMP-4, BOARD-1: the board folds the events that the runtime sends, in their order, and an
// answer gives the messages that this zendo won from the state that it folded.
#[test]
fn the_events_fold_in_order() {
    let mut b = BoardLink::open("/board", "r".into());
    b.update(Msg::News(BoardNews::Events(vec![line(
        1,
        msg("a", 1, Some("session:2"), board::Kind::Question),
    )])));
    let out = tick_with(&mut b, ready(), false);
    let claim = commands(&out)
        .first()
        .map(|c| c.ticket)
        .expect("the claim of a");
    b.update(Msg::News(BoardNews::Events(vec![line(
        2,
        msg("b", 1, Some("session:3"), board::Kind::Question),
    )])));
    b.update(Msg::News(BoardNews::Events(vec![line(
        3,
        msg("c", 1, Some("session:4"), board::Kind::Question),
    )])));
    assert_eq!(ids(&b), ["a", "b", "c"]);
    let won = b.update(Msg::News(BoardNews::Done {
        ticket: claim,
        won: vec![(2, vec!["a".into()])],
    }));
    assert!(
        matches!(&won[..], [Out::Won { session: 2, msgs }] if msgs.iter().map(|m| m.id.as_str()).eq(["a"])),
        "{won:?}"
    );
    assert_eq!(b.turns, 1, "the board started one turn");
}

// COMP-4, ADR 0021, BOARD-1: after a compaction the runtime tells that the journal starts again:
// the board folds the new file from its start, and no event of the old one stays twice.
#[test]
fn the_restart_folds_from_the_start() {
    let mut b = BoardLink::open("/board", "r".into());
    let a = || line(1, msg("a", 1, Some("session:2"), board::Kind::Question));
    b.update(Msg::News(BoardNews::Events(vec![
        a(),
        line(2, msg("b", 1, Some("session:3"), board::Kind::Question)),
    ])));
    b.update(Msg::News(BoardNews::Restart(vec![a()])));
    assert_eq!(ids(&b), ["a"], "the state of the new file alone");
    b.update(Msg::News(BoardNews::Events(vec![line(
        3,
        msg("c", 1, Some("session:4"), board::Kind::Question),
    )])));
    assert_eq!(ids(&b), ["a", "c"]);
}

// COMP-4, TICKET-1: the board takes an answer only while it waits for its ticket: a late or a
// second answer of a ticket is dropped. While an answer waits, the board keeps that from its own
// command and decides nothing on a state that is not the newest.
#[test]
fn a_late_answer_of_an_old_ticket_is_dropped() {
    let mut b = BoardLink::open("/board", "r".into());
    b.update(Msg::News(BoardNews::Events(vec![line(
        1,
        msg("a", 1, Some("session:2"), board::Kind::Question),
    )])));
    assert!(
        b.update(Msg::News(BoardNews::Done {
            ticket: 99,
            won: vec![(2, vec!["a".into()])]
        }))
        .is_empty(),
        "no ask has the ticket 99"
    );
    let polled = poll(&mut b);
    let ticket = commands(&polled)[0].ticket;
    assert!(
        tick_with(&mut b, ready(), false).is_empty(),
        "the board waits for the answer of its poll"
    );
    b.update(Msg::News(BoardNews::Done {
        ticket,
        won: Vec::new(),
    }));
    assert!(
        b.update(Msg::News(BoardNews::Done {
            ticket,
            won: vec![(2, vec!["a".into()])]
        }))
        .is_empty(),
        "a second answer of the ticket"
    );
    assert!(
        !commands(&tick_with(&mut b, ready(), false)).is_empty(),
        "the board claims again after the answer"
    );
}

// BOARD-17, CORE-3: the posts that the next question of a session carries read with no change:
// the read gives the text that the question takes, and only the question marks them as seen.
#[test]
fn the_read_of_the_posts_marks_none_and_the_question_marks_them() {
    let mut b = BoardLink::open("/board", "r".into());
    let post = board::Post {
        id: "p".into(),
        repo: "/other".into(),
        session: 3,
        resource: "port:5220".into(),
        text: "dev server".into(),
        pid: None,
        start: None,
    };
    b.update(Msg::News(BoardNews::Events(vec![board::Line {
        at: 1,
        ev: Event::Post(post),
    }])));
    let read = b.unseen_posts(1, 2);
    assert!(read.contains("port:5220"), "{read}");
    assert_eq!(b.unseen_posts(1, 2), read, "a read marks nothing");
    let asked = b.update(Msg::Context { n: 1, now: 2 });
    assert!(
        matches!(&asked[..], [Out::Context(text)] if *text == read),
        "{asked:?}"
    );
    assert_eq!(b.unseen_posts(1, 2), "", "the question marked them");
}

// COMP-4, BOARD-37: the fuse marks each session whose deliveries it holds, also a session past
// the agent sessions (fork `0-0`), on each tick while it holds them, also after it said so once;
// each tick marks again, so a session that gets no delivery loses its mark; the question of the
// user ends the marks, and the deliveries go.
#[test]
fn the_fuse_marks_the_sessions_whose_deliveries_it_holds() {
    let mut b = question_and_task();
    let fork = ids::fork(0, 0);
    let to_fork = msg("f", 1, Some(&ids::inbox(fork)), board::Kind::Question);
    b.update(Msg::News(BoardNews::Events(vec![line(3, to_fork)])));
    let mut sessions = ready();
    sessions.push(Session {
        id: fork,
        thread: None,
        ready: true,
        running: true,
    });
    let tick_all = |b: &mut BoardLink| tick_with(b, sessions.clone(), false);
    b.turns = FUSE;
    let marks = |b: &BoardLink| {
        (0..fork + 1)
            .filter(|n| b.view().holds(*n))
            .collect::<Vec<_>>()
    };
    assert!(marks(&b).is_empty(), "nothing is held before a tick");
    let first = tick_all(&mut b);
    assert_eq!(marks(&b), [2, fork], "the fuse holds both");
    answer(&mut b, &first);
    tick_all(&mut b);
    assert_eq!(
        marks(&b),
        [2, fork],
        "the marks stay after the fuse said so"
    );
    let busy = sessions
        .iter()
        .map(|s| Session {
            ready: s.id != 2,
            ..s.clone()
        })
        .collect();
    tick_with(&mut b, busy, false);
    assert_eq!(
        marks(&b),
        [fork],
        "a session that is not ready gets no delivery: its mark goes"
    );
    b.update(Msg::UserAsked);
    assert!(
        marks(&b).is_empty(),
        "the question of the user ends the marks"
    );
    let next = tick_all(&mut b);
    assert!(
        commands(&next)
            .iter()
            .any(|c| matches!(c.ask, BoardAsk::Claim(_))),
        "the deliveries go: {next:?}"
    );
    assert!(marks(&b).is_empty());
}

// BOARD-37, VIEW-1: the view of the board gives what the screen draws of it: the sessions whose
// deliveries the fuse holds, none before the fuse holds one.
#[test]
fn the_view_gives_the_sessions_whose_deliveries_the_fuse_holds() {
    let mut b = question_and_task();
    assert!(b.view().held.is_empty(), "the fuse holds nothing");
    b.turns = FUSE;
    tick_with(&mut b, ready(), false);
    let view = b.view();
    assert_eq!(view.held, [2]);
    assert!(view.holds(2) && !view.holds(1));
}
