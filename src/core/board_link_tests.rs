//! The board alone (COMP-4).
use super::*;

// COMP-4, BOARD-7, BOARD-22, BOARD-37: the board alone: a tick with no change of the journal
// asks the parent to decide; a new thread of a session appends its end; the quit unbeats; the
// question of the user starts the fuse again.
#[test]
fn the_board_runs_alone() {
    let mut b = BoardLink::open("/board", "r".into());
    assert!(matches!(b.update(Msg::Tick(vec![Some("a".into())])).as_slice(), [Out::Decide]));
    b.update(Msg::Tick(vec![Some("b".into())]));
    assert!(b.asks.iter().any(|ask| matches!(ask, BoardAsk::Append(events) if matches!(events.as_slice(), [Event::ThreadEnd { session: 0, .. }]))), "{:?}", b.asks);
    b.update(Msg::Stirred(Vec::new()));
    b.update(Msg::Tick(Vec::new()));
    assert!(matches!(b.asks.last(), Some(BoardAsk::Poll)), "a stir reads the journal first");
    assert!(matches!(b.update(Msg::Quit).as_slice(), [Out::Command(Cmd::Board { .. })]));
    b.turns = 3;
    b.update(Msg::UserAsked);
    assert_eq!(b.turns, 0);
}
