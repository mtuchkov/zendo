//! The rounds in which the transcript lays the rows that the chat shows, on its own data (MODEL-7,
//! VIEW-4, LAYOUT-3, HANDOFF-1; COMP-4).
use super::super::{ChatView, Msg, Threads};
use super::{moves_of, update};
use crate::core::shared::Item;
use crate::core::times;
use zendo_test_support::testing;

/// The threads with thread `a` of 30 long messages of wide chars, laid at the width 40 with no
/// count.
fn guessed() -> Threads {
    let (mut threads, at) = (Threads::default(), times::at(testing::now()));
    // Wide chars: the count has fewer rows than the guess by bytes, so a round that lays the
    // window lets in items above it that the round did not lay.
    let text = "字".repeat(300);
    (0..30).for_each(|_| {
        let item = Msg::Item {
            key: "a".into(),
            item: Item::Agent(text.clone()),
        };
        super::super::update(&mut threads, item, at);
    });
    let budget = Msg::Budget {
        key: "a".into(),
        bytes: 0,
    };
    super::super::update(&mut threads, budget, at);
    let fit = Msg::Fit {
        key: "a".into(),
        width: 40,
    };
    super::super::update(&mut threads, fit, at);
    threads
}

// MODEL-7, VIEW-4, LAYOUT-3, HANDOFF-1 (review of pass 3, F3): the transcript lays the rounds on its
// own data, the view of the window and the laid rows of the thread, until no row moves; the group
// only routes.
#[test]
fn the_transcript_lays_the_rounds_on_its_own_data() {
    let (mut view, at) = (ChatView::default(), times::now());
    let mut threads = guessed();
    let moves = |threads: &Threads| moves_of(threads, "a");
    let before = moves(&threads);
    let window = || Msg::SettleWindow {
        key: "a".into(),
        w: 40,
        h: 20,
    };
    let told = update(&mut view, &mut threads, window(), at);
    assert!(told.is_empty(), "{told:?}");
    assert_ne!(moves(&threads), before, "the rows of the window are laid");
    let laid = moves(&threads);
    update(&mut view, &mut threads, window(), at);
    assert_eq!(moves(&threads), laid, "the rounds were all done");
    let mut threads = guessed();
    let before = moves(&threads);
    let tail = Msg::SettleTail {
        key: "a".into(),
        h: 20,
    };
    let told = update(&mut view, &mut threads, tail, at);
    assert!(told.is_empty(), "{told:?}");
    assert_ne!(moves(&threads), before, "the rows of the end are laid");
}
