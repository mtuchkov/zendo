use super::{Answer, SessionId, Shared};
use crate::agent::questions::Reply;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread;
use tokio::sync::mpsc::unbounded_channel;

// ACT-4: the end of a turn answers what waits in its thread with the one lock of the state free,
// so an answer that reaches the state again does not wait for itself (#193).
#[test]
fn what_waits_is_answered_with_the_state_free() {
    let (events, _rx) = unbounded_channel();
    let s = Arc::new(Shared::new(events));
    let (said, heard) = channel();
    let (to, on) = (said.clone(), s.clone());
    let answer: Answer = Box::new(move |_| {
        to.send(("answer", on.state.try_lock().is_ok())).unwrap();
    });
    let (to, on) = (said, s.clone());
    let reply: Reply = Box::new(move |_| {
        to.send(("reply", on.state.try_lock().is_ok())).unwrap();
    });
    s.state().answers.insert(1, ("k1".into(), answer));
    s.state().replies.insert(2, ("k1".into(), reply));
    s.drop_waiting("k1");
    let mut free: Vec<_> = heard.try_iter().collect();
    free.sort_unstable();
    assert_eq!(free, [("answer", true), ("reply", true)]);
}

// FAIL-9, ADR 0044 (#193): a panic while a side of the link holds the one lock of the state
// poisons it, and the next use of the state panics too: no side goes on with the state that the
// panic left. In zendo the hook of the panic ends the program before that next use.
#[test]
fn a_panic_while_the_state_is_in_use_stops_the_next_use() {
    let (events, _rx) = unbounded_channel();
    let s = Arc::new(Shared::new(events));
    let on = s.clone();
    let first = thread::spawn(move || {
        let _held = on.state();
        panic!("a defect while the state is in use");
    });
    assert!(first.join().is_err(), "the first side did not panic");
    let next = catch_unwind(AssertUnwindSafe(|| s.key_of(&SessionId::new("s1"))));
    assert!(
        next.is_err(),
        "the next use of the state went on after a panic: {next:?}"
    );
}
