//! The facts of the chat view that the root reads from the group (COMP-11, step S6).
use super::super::{Agent, Msg};
use crate::core::shared::agent::AfterFacts;
use crate::core::times;

// PANES-15: the root reads whether the chat pane shows from the group, and a message changes it.
#[test]
fn the_group_tells_whether_the_chat_pane_shows() {
    let mut g = Agent::default();
    assert!(!g.chat_shown(), "closed at the start");
    g.update(Msg::view_show(), times::now());
    assert!(g.chat_shown(), "open after the show");
    g.update(Msg::view_hide(), times::now());
    assert!(!g.chat_shown(), "closed after the hide");
}

// PANES-15: a thread shown regardless of the note is a fact of the group, until the unpin.
#[test]
fn the_group_tells_the_pinned_thread() {
    let mut g = Agent::default();
    assert_eq!(g.chat_pinned(), None);
    g.update(Msg::view_pin("all".into()), times::now());
    assert_eq!(g.chat_pinned(), Some("all"));
    g.update(Msg::view_unpin(), times::now());
    assert_eq!(g.chat_pinned(), None);
}

// PANES-46: the root reads from the group whether the transcript has the keys, and where its
// cursor is; with no selection, it selects nothing.
#[test]
fn the_group_tells_the_keys_and_the_cursor_of_the_transcript() {
    let mut g = Agent::default();
    assert!(!g.transcript_on());
    g.update(Msg::view_focus(true), times::now());
    assert!(g.transcript_on(), "the transcript has the keys");
    assert_eq!(g.transcript_cursor(), (0, 0));
    assert!(!g.transcript_selecting());
    assert!(!g.transcript_selects());
    g.update(Msg::view_focus(false), times::now());
    assert!(!g.transcript_on(), "the keys went back");
}

/// The group with the rows `rows` after the items of a thread with no items, laid from the facts
/// of the root: what the chat says before the first question (MODEL-7).
fn with_rows(rows: &[&str]) -> Agent {
    let mut g = Agent::default();
    let facts = AfterFacts {
        empty: rows.iter().map(|r| r.to_string()).collect(),
        ..AfterFacts::default()
    };
    g.update(Msg::lay_after("a".into(), 1000, facts), times::now());
    g
}

// PANES-50, TERM-11: the text under the cursor of the transcript, its shell block and the time of
// the scroll to the end are facts of the group: the root copies the text, puts the block into a
// terminal and wakes at the time, and reads none of them from the view.
#[test]
fn the_group_tells_the_text_and_the_block_under_the_cursor() {
    let g = with_rows(&["hello", "world", "", "after"]);
    assert_eq!(
        g.transcript_text(),
        "hello\nworld",
        "the message under the cursor"
    );
    assert_eq!(g.transcript_block(), None, "no shell block in plain rows");
    assert!(!g.shows_block());
    assert_eq!(
        g.follow_at(times::now().instant),
        None,
        "no scroll to the end"
    );
}

// LINK-1, ADR 0031: the texts in which the root looks for the link under the cursor of the
// transcript: its row, joined with the next row and with the row before, which the wrap broke.
#[test]
fn the_group_tells_the_texts_of_the_link_under_the_cursor() {
    let mut g = with_rows(&["hello", "  world", "", "after"]);
    let texts = |pairs: &[(&str, usize)]| {
        let pairs = pairs.iter().map(|(t, c)| (t.to_string(), *c)).collect();
        Some(pairs)
    };
    assert_eq!(g.link_texts(), texts(&[("hello", 0), ("helloworld", 0)]));
    g.update(Msg::view_place(1, 3), times::now());
    assert_eq!(
        g.link_texts(),
        texts(&[("  world", 3), ("  world", 3), ("helloworld", 6)])
    );
    g.update(Msg::view_place(9, 0), times::now());
    assert_eq!(g.link_texts(), None, "no row under the cursor");
}
