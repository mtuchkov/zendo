use super::{Answer, Shared};
use crate::agent::questions::Reply;
use std::sync::Arc;
use std::sync::mpsc::channel;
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
