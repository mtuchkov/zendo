use super::Fact;
use super::State;

// TERM-18, FAIL-1: the look of the quit at a shell gives the fact its busy state; a look that tells
// nothing keeps what the thread of the terminal saw, so a command that the thread saw still counts.
#[test]
fn a_look_that_tells_nothing_keeps_the_fact_of_the_thread() {
    let fact = |state, busy| Fact {
        state,
        pid: Some(7),
        busy,
        pending: None,
        result: None,
    };
    let works = fact(State::Works, true);
    assert_eq!(works.clone().after_look(None), works, "no look");
    assert_eq!(
        works.after_look(Some(false)),
        fact(State::Idle, false),
        "the command ended"
    );
    assert_eq!(
        fact(State::Idle, false).after_look(Some(true)),
        fact(State::Works, true),
        "a command started"
    );
}
