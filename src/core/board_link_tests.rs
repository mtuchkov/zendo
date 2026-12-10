//! The board alone (COMP-4).
use super::*;

// COMP-4, BOARD-7, BOARD-22, BOARD-37: the board alone: a tick with nothing to deliver gives
// nothing; a new thread of a session appends its end; the quit unbeats; the question of the user
// starts the fuse again.
#[test]
fn the_board_runs_alone() {
    let mut b = BoardLink::open("/board", "r".into());
    let session = |thread: &str| Session { id: 0, thread: Some(thread.into()), ready: true, running: true };
    assert!(b.update(Msg::Tick { sessions: vec![session("a")], offline: false }).is_empty());
    b.update(Msg::Tick { sessions: vec![session("b")], offline: false });
    assert!(b.asks.iter().any(|ask| matches!(ask, BoardAsk::Append(events) if matches!(events.as_slice(), [Event::ThreadEnd { session: 0, .. }]))), "{:?}", b.asks);
    b.update(Msg::Stirred(Vec::new()));
    b.update(Msg::Tick { sessions: Vec::new(), offline: false });
    assert!(matches!(b.asks.last(), Some(BoardAsk::Poll)), "a stir reads the journal first");
    assert!(matches!(b.update(Msg::Quit).as_slice(), [Out::Command(Cmd { .. })]));
    b.turns = 3;
    b.update(Msg::UserAsked);
    assert_eq!(b.turns, 0);
}

/// A message of session `from` of the repository `r`: to `to`, or a task without a target.
fn msg(id: &str, from: usize, to: Option<&str>, kind: crate::board::Kind) -> crate::board::Msg {
    crate::board::Msg { id: id.into(), repo: "r".into(), from, to: to.map(str::to_string), kind, status: None, in_reply_to: None, reply_to: None, text: format!("text {id}") }
}

fn line(at: u64, m: crate::board::Msg) -> crate::board::Line {
    crate::board::Line { at, ev: Event::Msg(m) }
}

/// The sessions, each ready and running.
fn ready() -> Vec<Session> {
    (0..SESSIONS).map(|id| Session { id, thread: None, ready: true, running: true }).collect()
}

// COMP-4, BOARD-2, BOARD-10, BOARD-12, BOARD-37: the deliveries alone: a message for a session
// that waits for nothing is claimed; a task without a target asks once, with a request id of the
// board, and its reply appends the choice; after FUSE turns the fuse holds the messages and says
// so once.
#[test]
fn the_board_decides_its_deliveries() {
    let mut b = BoardLink::open("/board", "r".into());
    b.state.apply(line(1, msg("q", 1, Some("session:2"), crate::board::Kind::Question)));
    b.state.apply(line(2, msg("t", 1, None, crate::board::Kind::Task)));
    let out = b.update(Msg::Tick { sessions: ready(), offline: false });
    let asked: Vec<u64> = out.iter().filter_map(|o| if let Out::Ask { request, .. } = o { Some(*request) } else { None }).collect();
    assert_eq!(asked, [BOARD_REQUEST + 1], "{out:?}");
    assert!(b.asks.iter().any(|a| matches!(a, BoardAsk::Claim(c) if c.iter().any(|(r, ids)| *r == 2 && ids == &["q".to_string()]))), "{:?}", b.asks);
    assert!(!b.update(Msg::Tick { sessions: ready(), offline: false }).iter().any(|o| matches!(o, Out::Ask { .. })), "the task asks once");
    assert!(matches!(b.update(Msg::Reply { request: BOARD_REQUEST + 1, to: Some(3) }).as_slice(), [Out::Replied]));
    b.turns = crate::board::FUSE;
    let held = |out: Vec<Out>| out.iter().filter(|o| matches!(o, Out::Held(2))).count();
    assert_eq!(held(b.update(Msg::Tick { sessions: ready(), offline: false })), 1, "the fuse says it once");
    assert_eq!(held(b.update(Msg::Tick { sessions: ready(), offline: false })), 0);
}
