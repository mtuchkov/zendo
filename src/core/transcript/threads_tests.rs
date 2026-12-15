//! The threads without an app (ADR 0008).
use super::Threads;
use std::time::Instant;

// ADR 0008: a thread comes with its first use, and keeps its items under a new key.
#[test]
fn a_thread_comes_with_its_first_use_and_moves_to_a_new_key() {
    let mut t = Threads::default();
    assert!(t.get("a").is_none() && !t.busy("a"));
    t.entry("a").busy = Some(Instant::now());
    assert!(t.busy("a") && t["a"].busy.is_some());
    t.rename("a", "b".into());
    assert!(t.get("a").is_none() && t.busy("b"));
    t.rename("none", "c".into());
    assert_eq!(t.keys().collect::<Vec<_>>(), ["b"]);
    t.values_mut().for_each(|th| th.busy = None);
    assert!(t.values().all(|th| th.busy.is_none()));
    assert!(t.remove("b").is_some() && t.get_mut("b").is_none());
}

// RESP-1: each question gets a number of its own, also in a new thread of the same key.
#[test]
fn each_question_gets_a_new_number() {
    let mut t = Threads::default();
    let a = t.number();
    t.entry("a");
    t.remove("a");
    assert_eq!((a, t.number()), (1, 2), "a clear of a thread does not start the numbers again");
}
