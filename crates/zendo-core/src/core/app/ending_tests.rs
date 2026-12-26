//! The ending alone (COMP-4).
use super::{Decided, Ending, Msg, Out, Shown};

// WRITE-7, COMP-3: the loop leaves at an error of its draw; the ending asks its parent to quit, and
// keeps no state of its own for it.
#[test]
fn a_way_out_asks_for_the_quit() {
    let mut ending = Ending::default();
    assert_eq!(ending.update(Msg::WayOut), [Out::Quit { again: false }]);
    assert_eq!(ending, Ending::default(), "a way out changes no state");
}

// WRITE-7, CORE-3: the writes of the exit ended; the ending asks its parent for the steps of the
// quit, and shows what they decided, which the loop reads.
#[test]
fn the_ending_keeps_what_the_steps_of_the_quit_decided() {
    let mut ending = Ending::default();
    assert_eq!(ending.view(), Shown { ends: false });
    assert_eq!(ending.update(Msg::Settle), [Out::Settle]);
    assert!(ending.update(Msg::Settled(Decided(true))).is_empty());
    assert_eq!(ending.view(), Shown { ends: true });
}

// WRITE-7, SESSIONS-6: a new settle forgets the answer of the one before it, so a quit that the
// steps keep open does not read an older end.
#[test]
fn a_new_settle_forgets_the_end_before_it() {
    let mut ending = Ending::default();
    ending.update(Msg::Settled(Decided(true)));
    assert_eq!(ending.update(Msg::Settle), [Out::Settle]);
    assert_eq!(ending.view(), Shown { ends: false });
    ending.update(Msg::Settled(Decided(false)));
    assert_eq!(ending.view(), Shown { ends: false });
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime asks for a quit as the quit key does, also
// when a quit is asked already, and for the end of the actions at the end of a run; the ending
// asks its parent for both, and keeps no state of its own for them.
#[test]
fn a_quit_and_the_end_of_the_actions_go_to_the_parent() {
    let mut ending = Ending::default();
    assert_eq!(ending.update(Msg::Quit), [Out::Quit { again: true }]);
    assert_eq!(ending.update(Msg::EndActions), [Out::EndActions]);
    assert_eq!(ending, Ending::default(), "neither changes the state");
}
