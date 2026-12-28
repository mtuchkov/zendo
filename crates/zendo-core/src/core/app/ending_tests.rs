//! The ending alone (COMP-4).
use super::{Decided, Ending, Follow, Msg, NO_ANSWER, Out, Pressed, Shown};
use crate::core::times;
use std::path::PathBuf;
use std::time::{Duration, Instant};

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

/// The facts of a step: a quit asked or not, the files that it waits for, whether no write waits.
fn follow(quit: bool, files: &[&str], done: bool, now: Instant) -> Msg {
    Msg::Follow(Follow {
        quit,
        files: files.iter().map(PathBuf::from).collect(),
        done,
        now,
    })
}

// WRITE-42, SESSIONS-6, COMP-4: the quit key gives up only after the offer; what the user gave up
// stays given up when the steps of the quit keep zendo open and the user quits again; a new file
// holds the quit; once no write waits, nothing stays given up.
#[test]
fn what_the_user_gave_up_stays_given_up_until_the_writes_end() {
    let t0 = times::now().instant;
    let secs = |n: u64| t0 + Duration::from_secs(n);
    let mut ending = Ending::default();
    ending.update(follow(true, &["a.md"], false, t0));
    assert!(ending.holds(false), "the quit waits for a.md");
    ending.update(Msg::QuitKey(Pressed(secs(9))));
    assert!(
        ending.holds(false),
        "the quit key before the offer does nothing"
    );
    ending.update(Msg::QuitKey(Pressed(secs(10))));
    assert!(!ending.holds(false), "the user gave a.md up");
    ending.update(follow(false, &["a.md"], false, secs(10)));
    ending.update(follow(true, &["a.md"], false, secs(11)));
    assert!(
        !ending.holds(false),
        "a.md stays given up at the quit again"
    );
    ending.update(follow(true, &["a.md", "b.md"], false, secs(12)));
    assert!(ending.holds(false), "a new file holds the quit");
    ending.update(follow(false, &[], true, secs(13)));
    ending.update(follow(true, &["a.md"], false, secs(14)));
    assert!(
        ending.holds(false),
        "no write waited: nothing stays given up"
    );
}

// WRITE-42, WRITE-7: a change in order that the user gave up stays given up too.
#[test]
fn a_change_in_order_given_up_stays_given_up() {
    let t0 = times::now().instant;
    let mut ending = Ending::default();
    ending.update(follow(true, &[], true, t0));
    ending.update(Msg::InOrder(true));
    assert!(ending.holds(true), "the quit waits for the change in order");
    ending.update(Msg::QuitKey(Pressed(t0 + NO_ANSWER)));
    ending.update(follow(false, &[], true, t0 + NO_ANSWER));
    ending.update(follow(true, &[], true, t0 + NO_ANSWER));
    assert!(!ending.holds(true), "it stays given up while it runs");
    ending.update(Msg::InOrder(false));
    ending.update(follow(true, &[], true, t0 + NO_ANSWER));
    ending.update(Msg::InOrder(true));
    assert!(
        ending.holds(true),
        "a new change after its end holds the quit"
    );
}

// WRITE-42, WRITE-7: a file given up stays given up only while its write still waits: once it
// answered, also with no quit asked, a new write of that file at a later quit holds the quit.
#[test]
fn a_new_write_of_a_given_up_file_holds_the_quit() {
    let t0 = times::now().instant;
    let secs = |n: u64| t0 + Duration::from_secs(n);
    let mut ending = Ending::default();
    ending.update(follow(true, &["a.md"], false, t0));
    ending.update(Msg::InOrder(true));
    ending.update(Msg::QuitKey(Pressed(secs(10))));
    ending.update(follow(false, &[], false, secs(10)));
    ending.update(follow(false, &[], true, secs(20)));
    ending.update(follow(true, &["a.md"], false, secs(60)));
    assert!(ending.holds(false), "the new write of a.md holds the quit");
}
