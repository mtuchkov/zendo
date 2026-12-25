//! The group lays the rows of the window of the chat and of the end of the thread in the session
//! view that waits (MODEL-7, VIEW-4, HANDOFF-1): the root asks with a message and decides nothing
//! of the rounds (step S6, item 5).
use super::super::{Agent, Msg};
use crate::core::agent::transcript;
use crate::core::app;
use crate::core::times;
use zendo_test_support::testing;

/// A group with thread `a` of 30 long messages of wide chars, laid at the width 40 with no count.
fn guessed() -> Agent {
    let (mut g, now) = (Agent::default(), testing::now());
    // Wide chars: the count has fewer rows than the guess by bytes, so a round that lays the
    // window lets in items above it that the round did not lay.
    let text = "字".repeat(300);
    (0..30).for_each(|_| {
        let item = transcript::Msg::Item {
            key: "a".into(),
            item: app::Item::Agent(text.clone()),
        };
        g.update(Msg::Transcript(item), times::at(now));
    });
    let budget = transcript::Msg::Budget {
        key: "a".into(),
        bytes: 0,
    };
    g.update(Msg::Transcript(budget), times::at(now));
    g.update(Msg::transcript_fit("a".into(), 40), times::at(now));
    g
}

fn moves(g: &Agent) -> Option<u64> {
    g.threads().get("a").map(|t| t.laid().moves())
}

// MODEL-7, VIEW-4, LAYOUT-3: the group lays the items of the window of the chat and of a screen
// around it until no row moves: the same message again lays nothing.
#[test]
fn the_group_lays_the_window_of_the_chat_until_no_row_moves() {
    let mut g = guessed();
    let before = moves(&g);
    let out = g.update(Msg::settle_window("a".into(), (40, 20)), times::now());
    assert!(out.is_empty(), "{out:?}");
    assert_ne!(moves(&g), before, "the rows of the window are laid");
    let laid = moves(&g);
    g.update(Msg::settle_window("a".into(), (40, 20)), times::now());
    assert_eq!(moves(&g), laid, "the rounds were all done");
    assert!(g.laid_at("a", 40), "the thread has rows at the width 40");
    assert!(!g.laid_at("a", 50));
    assert!(
        g.laid_at("none", 50),
        "a thread with no rows gets them with a fit"
    );
}

// HANDOFF-1, MODEL-7: the group lays the last rows of the thread for the session view that waits,
// until no row moves.
#[test]
fn the_group_lays_the_end_of_the_thread_until_no_row_moves() {
    let mut g = guessed();
    let before = moves(&g);
    let out = g.update(Msg::settle_tail("a".into(), 20), times::now());
    assert!(out.is_empty(), "{out:?}");
    assert_ne!(moves(&g), before, "the last rows are laid");
    let laid = moves(&g);
    g.update(Msg::settle_tail("a".into(), 20), times::now());
    assert_eq!(moves(&g), laid, "the rounds were all done");
}
