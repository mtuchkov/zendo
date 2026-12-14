//! The choice of a terminal alone (COMP-4).
use super::{Msg, Out, Terms, ring_step};

// COMP-4, TERM-11, TERM-21, TERM-54: with no terminal open, `F5` shows the `F5` terminal, a new
// one is the first `[>]`, and a command goes to the `F5` terminal and then into it.
#[test]
fn the_choice_of_a_terminal_runs_alone() {
    let mut terms = Terms::default();
    assert_eq!(terms.choose(Msg::Next), [Out::Open(0)]);
    assert_eq!(terms.choose(Msg::New), [Out::Open(1)]);
    let out = terms.choose(Msg::Put { command: "ls".into(), run: true });
    assert_eq!(out, [Out::Open(0), Out::Then { i: 0, command: "ls".into(), run: true }]);
    assert_eq!(terms.choose(Msg::StepInChat { forward: true, session: 2 }), [Out::Session(3)]);
    assert_eq!(terms.choose(Msg::StepFull { forward: true }), [], "no full screen");
    assert_eq!(ring_step(&[1, 5, 6], 6, true), 1, "a ring");
    assert_eq!(ring_step(&[1, 5, 6], 1, false), 6);
}
