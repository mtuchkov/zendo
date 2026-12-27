//! The choice of a terminal alone (COMP-4).
use super::{ring_step, shell};
use crate::core::agent::sessions::terms_io::{Msg, Out, Terminals as Terms};
use zendo_test_support::testing;

fn choose(terms: &mut Terms, msg: Msg) -> Vec<Out> {
    terms.update(msg, testing::now())
}

// COMP-4, TERM-11, TERM-21, TERM-54: with no terminal open, `F5` shows the `F5` terminal, a new
// one is the first `[>]`, and a command goes to the `F5` terminal and then into it.
#[test]
fn the_choice_of_a_terminal_runs_alone() {
    let mut terms = Terms::default();
    assert_eq!(choose(&mut terms, Msg::Next), [Out::Open(0)]);
    assert_eq!(choose(&mut terms, Msg::New), [Out::Open(1)]);
    let out = choose(
        &mut terms,
        Msg::Put {
            command: "ls".into(),
            run: true,
        },
    );
    assert_eq!(
        out,
        [
            Out::Open(0),
            Out::Then {
                i: 0,
                command: "ls".into(),
                run: true
            }
        ]
    );
    assert_eq!(
        choose(
            &mut terms,
            Msg::StepInChat {
                forward: true,
                session: 2
            }
        ),
        [Out::Session(3)]
    );
    assert_eq!(
        choose(&mut terms, Msg::StepFull { forward: true }),
        [],
        "no full screen"
    );
    assert_eq!(ring_step(&[1, 5, 6], 6, true), 1, "a ring");
    assert_eq!(ring_step(&[1, 5, 6], 1, false), 6);
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime shows the chat of an agent session as `F6` to
// `F10` do; the choice tells its parent, and the slot on the full screen and the terminal in the
// chat pane stay as they were.
#[test]
fn the_chat_of_a_session_shows_through_the_parent() {
    let mut terms = Terms::default();
    choose(&mut terms, Msg::View(Some(2)));
    choose(&mut terms, Msg::Pane(Some(shell(1))));
    assert_eq!(choose(&mut terms, Msg::Session(3)), [Out::Session(3)]);
    assert_eq!(
        (terms.view, terms.pane),
        (Some(2), Some(shell(1))),
        "the choice is as it was"
    );
}
