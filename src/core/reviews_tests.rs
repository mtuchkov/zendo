use super::{Msg, Out, Reviews, parse_review};
use crate::testing;

// WORK-13: the review is a summary and the confusing lines, with why.
#[test]
fn a_review_has_a_summary_and_lines() {
    let (summary, lines) = parse_review(
        "SUMMARY: The log keeps events.\nIt does not say for how long.\nLINE 3: \"soon\" has no time.\nLINE 7-8: two owners.\nnoise\nEND\n",
    );
    assert_eq!(
        summary,
        "The log keeps events. It does not say for how long."
    );
    assert_eq!(
        lines,
        vec![
            (2, "\"soon\" has no time.".to_string()),
            (6, "two owners.".to_string())
        ]
    );
    assert_eq!(parse_review("").0, "");
}

// COMP-4, ADR 0008: the reviews alone: the second press of the review key within the chord asks;
// one review of a file waits at a time; the answer shows; the review goes when another file is
// open.
#[test]
fn the_reviews_run_alone() {
    let (mut r, now) = (Reviews::default(), testing::now());
    assert_eq!(
        r.update(Msg::Key, now),
        [Out::Hint],
        "the first press waits"
    );
    assert_eq!(r.update(Msg::Key, now), [Out::Now]);
    assert_eq!(r.update(Msg::Ask("a.md".into()), now), [Out::Asked]);
    assert_eq!(r.update(Msg::Ask("a.md".into()), now), [], "it waits once");
    assert!(r.waits("a.md"));
    assert_eq!(r.update(Msg::Next, now), [Out::Start("a.md".into())]);
    let out = r.update(
        Msg::Done {
            rel: "a.md".into(),
            buf: "SUMMARY: s\nLINE 2: why".into(),
            failed: None,
        },
        now,
    );
    assert_eq!(out, [Out::Flash("review ready: 1 confusing line".into())]);
    r.update(Msg::Here(Some("a.md".into())), now);
    assert!(r.shown.is_some());
    r.update(Msg::Here(Some("b.md".into())), now);
    assert!(r.shown.is_none());
}

// MSG-3, COMP-4 (#316): the chord of the review key is measured with the time of the update: a
// second press later than the chord is a first press, and the review keeps the calendar time of
// the update that brought its answer.
#[test]
fn the_review_key_and_the_review_take_the_time_of_their_update() {
    let (mut r, now) = (Reviews::default(), testing::now());
    assert_eq!(r.update(Msg::Key, now), [Out::Hint]);
    let late = testing::at(now.instant + super::REVIEW_CHORD);
    assert_eq!(r.update(Msg::Key, late), [Out::Hint], "after the chord");
    let soon = testing::at(late.instant + super::REVIEW_CHORD / 2);
    assert_eq!(r.update(Msg::Key, soon), [Out::Now], "within the chord");
    let done = Msg::Done {
        rel: "a.md".into(),
        buf: "SUMMARY: s".into(),
        failed: None,
    };
    r.update(done, soon);
    assert_eq!(r.shown().as_ref().map(|review| review.at), Some(soon.local));
}
