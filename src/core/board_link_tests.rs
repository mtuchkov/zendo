//! The board alone (COMP-4).
use super::*;

// COMP-4, BOARD-7, BOARD-22, BOARD-37: the board alone: a tick with no change of the journal
// asks the parent to decide; a new thread of a session appends its end; the quit unbeats; the
// question of the user starts the fuse again.
#[test]
fn the_board_runs_alone() {
    let mut b = BoardLink::open("/board", "r".into());
    let session = |thread: &str| Session { thread: Some(thread.into()), ready: true, running: true };
    assert!(b.update(Msg::Tick { sessions: vec![session("a")], offline: false }).is_empty());
    b.update(Msg::Tick { sessions: vec![session("b")], offline: false });
    assert!(b.asks.iter().any(|ask| matches!(ask, BoardAsk::Append(events) if matches!(events.as_slice(), [Event::ThreadEnd { session: 0, .. }]))), "{:?}", b.asks);
    b.update(Msg::Stirred(Vec::new()));
    b.update(Msg::Tick { sessions: Vec::new(), offline: false });
    assert!(matches!(b.asks.last(), Some(BoardAsk::Poll)), "a stir reads the journal first");
    assert!(matches!(b.update(Msg::Quit).as_slice(), [Out::Command(Cmd::Board { .. })]));
    b.turns = 3;
    b.update(Msg::UserAsked);
    assert_eq!(b.turns, 0);
}
