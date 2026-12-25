//! The leaving group alone: a model and a message, and its model and its out-messages (COMP-4),
//! with no other component.
use super::{Leaving, Msg, Out};

// COMP-4, WRITE-7, CORE-3: the ending asks the parent for the steps of the quit and keeps what
// they decided, which the loop reads through the group.
#[test]
fn the_ending_asks_for_the_steps_of_the_quit_and_keeps_their_end() {
    let mut leaving = Leaving::default();
    assert_eq!(leaving.update(Msg::settle()), [Out::Settle]);
    assert!(!leaving.ends(), "no end before the steps decide");
    assert_eq!(leaving.update(Msg::settled(true)), []);
    assert!(leaving.ends(), "the steps of the quit ended zendo");
    assert_eq!(leaving.update(Msg::settle()), [Out::Settle]);
    assert!(!leaving.ends(), "a new settle waits for its steps again");
}

// COMP-4, WRITE-7, RESP-9: the way out, the quit of a test and the end of the actions go out of
// the group to the parent.
#[test]
fn the_quits_of_the_ending_go_to_the_parent() {
    let mut leaving = Leaving::default();
    let mut outs = |msg| leaving.update(msg);
    assert_eq!(outs(Msg::way_out()), [Out::Quit { again: false }]);
    assert_eq!(outs(Msg::quit()), [Out::Quit { again: true }]);
    assert_eq!(outs(Msg::end_actions()), [Out::EndActions]);
}
