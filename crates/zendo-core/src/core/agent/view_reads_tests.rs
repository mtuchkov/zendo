//! The facts of the chat view that the root reads from the group (COMP-11, step S6).
use super::super::{Agent, Msg};
use crate::core::app::ViewMsg;
use crate::core::times;

// PANES-15: the root reads whether the chat pane shows from the group, and a message changes it.
#[test]
fn the_group_tells_whether_the_chat_pane_shows() {
    let mut g = Agent::default();
    assert!(!g.chat_shown(), "closed at the start");
    g.update(Msg::View(ViewMsg::Show), times::now());
    assert!(g.chat_shown(), "open after the show");
    g.update(Msg::View(ViewMsg::Hide), times::now());
    assert!(!g.chat_shown(), "closed after the hide");
}

// PANES-15: a thread shown regardless of the note is a fact of the group, until the unpin.
#[test]
fn the_group_tells_the_pinned_thread() {
    let mut g = Agent::default();
    assert_eq!(g.chat_pinned(), None);
    g.update(Msg::View(ViewMsg::Pin("all".into())), times::now());
    assert_eq!(g.chat_pinned(), Some("all"));
    g.update(Msg::View(ViewMsg::Unpin), times::now());
    assert_eq!(g.chat_pinned(), None);
}

// PANES-46: the root reads from the group whether the transcript has the keys, and where its
// cursor is; with no selection, it selects nothing.
#[test]
fn the_group_tells_the_keys_and_the_cursor_of_the_transcript() {
    let mut g = Agent::default();
    assert!(!g.transcript_on());
    g.update(Msg::View(ViewMsg::Focus(true)), times::now());
    assert!(g.transcript_on(), "the transcript has the keys");
    assert_eq!(g.transcript_cursor(), (0, 0));
    assert!(!g.transcript_selecting());
    assert!(!g.transcript_selects());
    g.update(Msg::View(ViewMsg::Focus(false)), times::now());
    assert!(!g.transcript_on(), "the keys went back");
}

/// The group with the rows `rows` after the items of a thread with no items.
fn with_rows(rows: &[&str]) -> Agent {
    use crate::text::ink::{Ink, Row, piece};
    let mut g = Agent::default();
    let rows = rows
        .iter()
        .map(|r| Row::of(vec![piece(r.to_string(), Ink::default())]))
        .collect();
    let names = Vec::new();
    g.update(Msg::View(ViewMsg::After { rows, names }), times::now());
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
