//! The group lays the rows of the window of the chat and of the end of the thread in the session
//! view that waits (MODEL-7, VIEW-4, HANDOFF-1): the root asks with a message and decides nothing
//! of the rounds (step S6, item 5).
use super::super::{Agent, Msg};
use crate::core::agent::transcript;
use crate::core::agent::transcript::rounds;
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

/// The same with no budget: each cycle counts a part of the guesses.
fn counting() -> Agent {
    let (mut g, now) = (Agent::default(), testing::now());
    let text = "字".repeat(300);
    (0..30).for_each(|_| {
        let item = transcript::Msg::Item {
            key: "a".into(),
            item: app::Item::Agent(text.clone()),
        };
        g.update(Msg::Transcript(item), times::at(now));
    });
    g.update(Msg::transcript_fit("a".into(), 40), times::at(now));
    g
}

// MODEL-7, VIEW-4, PANES-51 (review of pass 3, F1): the group lays the thread again only when its
// rows are of another width, or while the transcript holds its rows; the root decides nothing.
#[test]
fn a_refit_lays_the_thread_only_at_another_width_or_while_the_rows_hold() {
    let (mut g, at) = (counting(), times::at(testing::now()));
    let before = moves(&g);
    g.update(Msg::transcript_refit("a".into(), 40, false), at);
    assert_eq!(moves(&g), before, "the rows have the width: no fit");
    g.update(Msg::transcript_refit("a".into(), 40, true), at);
    assert_ne!(
        moves(&g),
        before,
        "while the rows hold, a fit counts more guesses"
    );
    g.update(Msg::transcript_refit("a".into(), 50, false), at);
    assert!(g.threads.laid_at("a", 50), "another width lays the thread");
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
    assert!(
        g.threads.laid_at("a", 40),
        "the thread has rows at the width 40"
    );
    assert!(!g.threads.laid_at("a", 50));
    assert!(
        g.threads.laid_at("none", 50),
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

// MODEL-7, VIEW-4, LAYOUT-3, HANDOFF-1 (review of pass 3, F3): the transcript lays the rounds on its
// own data, the view of the window and the laid rows of the thread, until no row moves; the group
// only routes.
#[test]
fn the_transcript_lays_the_rounds_on_its_own_data() {
    let (mut g, at) = (guessed(), times::now());
    let before = moves(&g);
    let window = || transcript::Msg::SettleWindow {
        key: "a".into(),
        w: 40,
        h: 20,
    };
    let told = rounds::update(&g.view, &mut g.threads, window(), at);
    assert!(told.is_empty(), "{told:?}");
    assert_ne!(moves(&g), before, "the rows of the window are laid");
    let laid = moves(&g);
    rounds::update(&g.view, &mut g.threads, window(), at);
    assert_eq!(moves(&g), laid, "the rounds were all done");
    let mut g = guessed();
    let before = moves(&g);
    let tail = transcript::Msg::SettleTail {
        key: "a".into(),
        h: 20,
    };
    let told = rounds::update(&g.view, &mut g.threads, tail, at);
    assert!(told.is_empty(), "{told:?}");
    assert_ne!(moves(&g), before, "the rows of the end are laid");
}
