//! The parent of the view of the chat pane, for the tests of the view: it lays the rows that the
//! view asks for, as the agent group does (COMP-3, COMP-7), so that a test of the view gives it a
//! message and checks its state.
use super::super::{ChatView, Msg, Out, Threads};
use crate::core::agent::transcript;
use crate::core::app;
use crate::testing;
use std::time::Instant;

/// The message to the view, with each round of rows that it asks for laid in `threads` and
/// answered with `Settled`, in the order of the agent group: what else the view tells.
pub(in crate::core::app::chat_view) fn send(
    view: &mut ChatView,
    msg: Msg,
    threads: &mut Threads,
) -> Vec<Out> {
    let (mut said, mut next) = (Vec::new(), Some(msg));
    while let Some(msg) = next.take() {
        for o in view.update(msg, threads) {
            match o {
                Out::Settle { key, rows } => {
                    transcript::update(
                        threads,
                        transcript::Msg::Settle { key, rows },
                        testing::now(),
                    );
                    next = Some(Msg::Settled);
                }
                o => said.push(o),
            }
        }
    }
    said
}

// MODEL-7, COMP-3, COMP-4: the view does not lay the items of the thread itself; it asks its
// parent with `Settle`, and goes on with `Settled` until no row moves.
#[test]
fn the_view_asks_its_parent_to_lay_its_rows() {
    let (mut t, mut th, now) = (ChatView::default(), Threads::default(), Instant::now());
    let text = "words that wrap over the rows of a narrow pane again and again, ".repeat(20);
    (0..30).for_each(|_| {
        th.entry_in_test("a")
            .push(app::Item::Agent(text.clone()), now)
    });
    transcript::update(
        &mut th,
        transcript::Msg::Fit {
            key: "a".into(),
            width: 40,
        },
        testing::now(),
    );
    let fit = || Msg::Fit {
        key: "a".into(),
        width: 40,
        height: 20,
        hold: false,
        now: testing::now(),
    };
    let moves = |th: &Threads| th.get("a").map(|t| t.laid().moves());
    let (before, mut outs, mut rounds) = (moves(&th), t.update(fit(), &th), 0);
    assert_eq!(
        moves(&th),
        before,
        "the view leaves the threads as they are"
    );
    while let [Out::Settle { key, rows }] = &outs[..] {
        assert_eq!(key, "a");
        transcript::update(
            &mut th,
            transcript::Msg::Settle {
                key: key.clone(),
                rows: rows.clone(),
            },
            testing::now(),
        );
        (outs, rounds) = (t.update(Msg::Settled, &th), rounds + 1);
    }
    assert!(
        outs.is_empty() && rounds >= 1,
        "rounds until no row moves: {rounds}, {outs:?}"
    );
    let (mut u, mut tu) = (ChatView::default(), Threads::default());
    (0..30).for_each(|_| {
        tu.entry_in_test("a")
            .push(app::Item::Agent(text.clone()), now)
    });
    transcript::update(
        &mut tu,
        transcript::Msg::Fit {
            key: "a".into(),
            width: 40,
        },
        testing::now(),
    );
    send(&mut u, fit(), &mut tu);
    assert_eq!(
        t.start_rows(&t.rows(&th), 20, false),
        u.start_rows(&u.rows(&tu), 20, false),
        "as the runner of the tests lays them"
    );
    assert_eq!(
        t.start_rows(&t.rows(&th), 20, false),
        t.rows(&th).len() - 20,
        "the view is at the end"
    );
}

// COMP-3, TICKET-1: a round that no `Settled` answers goes with the next message: a later
// `Settled` does not take up a fit of the past.
#[test]
fn a_round_with_no_answer_goes_with_the_next_message() {
    let (mut t, mut th, now) = (ChatView::default(), Threads::default(), Instant::now());
    let text = "words that wrap over the rows of a narrow pane again and again, ".repeat(20);
    (0..30).for_each(|_| {
        th.entry_in_test("a")
            .push(app::Item::Agent(text.clone()), now)
    });
    transcript::update(
        &mut th,
        transcript::Msg::Budget {
            key: "a".into(),
            bytes: 0,
        },
        testing::now(),
    );
    transcript::update(
        &mut th,
        transcript::Msg::Fit {
            key: "a".into(),
            width: 40,
        },
        testing::now(),
    );
    let fit = Msg::Fit {
        key: "a".into(),
        width: 40,
        height: 20,
        hold: false,
        now: testing::now(),
    };
    assert!(
        matches!(&t.update(fit, &th)[..], [Out::Settle { .. }]),
        "the fit asks for its rows"
    );
    t.update(Msg::Scroll { up: true, n: 30 }, &th);
    transcript::update(
        &mut th,
        transcript::Msg::Settle {
            key: "a".into(),
            rows: 0..usize::MAX,
        },
        testing::now(),
    );
    let scroll = t.scroll;
    assert!(t.update(Msg::Settled, &th).is_empty(), "no round waits");
    assert_eq!(t.scroll, scroll, "the scroll of the user stays");
}
