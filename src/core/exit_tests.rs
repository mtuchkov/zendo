//! The exit alone (COMP-4).
use super::{Exit, Msg, Out, Shown};

// WRITE-7, COMP-3: the loop leaves at an error of its draw; the exit asks its parent to quit, and
// keeps no state of its own for it.
#[test]
fn a_way_out_asks_for_the_quit() {
    let mut exit = Exit::default();
    assert_eq!(exit.update(Msg::WayOut), [Out::Quit]);
    assert_eq!(exit, Exit::default(), "a way out changes no state");
}

// WRITE-7, CORE-3: the writes of the exit ended; the exit asks its parent for the steps of the
// quit, and shows what they decided, which the loop reads.
#[test]
fn the_exit_keeps_what_the_steps_of_the_quit_decided() {
    let mut exit = Exit::default();
    assert_eq!(exit.view(), Shown { ends: false });
    assert_eq!(exit.update(Msg::Settle), [Out::Settle]);
    assert!(exit.update(Msg::Settled(true)).is_empty());
    assert_eq!(exit.view(), Shown { ends: true });
}

// WRITE-7, SESSIONS-6: a new settle forgets the answer of the one before it, so a quit that the
// steps keep open does not read an older end.
#[test]
fn a_new_settle_forgets_the_end_before_it() {
    let mut exit = Exit::default();
    exit.update(Msg::Settled(true));
    assert_eq!(exit.update(Msg::Settle), [Out::Settle]);
    assert_eq!(exit.view(), Shown { ends: false });
    exit.update(Msg::Settled(false));
    assert_eq!(exit.view(), Shown { ends: false });
}
