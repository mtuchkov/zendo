//! The view of the chat pane without an app (ADR 0008).
use super::*;

// ADR 0008: the view shows the end of the thread, scrolls away from it, and stays in the thread.
#[test]
fn the_view_scrolls_from_the_end_of_the_thread() {
    let mut t = ChatView::default();
    assert_eq!(t.fit(100, 20, false), 80, "the end of the thread");
    t.scroll_by(true, 30);
    assert_eq!(t.fit(100, 20, false), 50);
    t.scroll_by(true, 1000);
    assert_eq!(t.fit(100, 20, false), 0, "the start of the thread is the limit");
    t.scroll_by(false, 10);
    assert_eq!(t.fit(100, 20, false), 10);
    t.update(Msg::ToEnd);
    assert_eq!(t.fit(100, 20, false), 80);
    assert_eq!(t.fit(5, 20, false), 0, "a short thread does not scroll");
}

// ADR 0008, CLAUDE-36: while the transcript has the keys, the view follows its cursor.
#[test]
fn the_view_follows_the_cursor_of_the_transcript() {
    let mut t = ChatView::default();
    t.transcript_mut().place(10, 0);
    assert_eq!(t.fit(100, 20, true), 10, "the cursor row is the first row");
    t.transcript_mut().place(95, 0);
    assert_eq!(t.fit(100, 20, true), 76, "the cursor row is the last row");
    assert_eq!(t.fit(100, 20, false), 76, "the view stays when the input takes the keys");
}

// PANES-46: a click in the transcript puts its cursor under the pointer, and the view stays.
#[test]
fn a_click_puts_the_cursor_of_the_transcript_under_the_pointer() {
    let mut t = ChatView::default();
    t.transcript_mut().show_rows((0..100).map(|i| format!("row {i}")).collect());
    t.scroll_by(true, 30);
    assert_eq!(t.fit(100, 20, false), 50);
    t.click(3, 20, 2);
    assert!(t.transcript().on(), "the transcript has the keys");
    assert_eq!(t.transcript().cursor(), (53, 2));
    assert_eq!(t.fit(100, 20, true), 50, "the view stays");
    t.click(19, 20, 50);
    assert_eq!(t.transcript().cursor(), (69, 5), "the cursor stays in the row");
    t.transcript_mut().show_rows(["one", "two"].map(String::from).into_iter().collect());
    t.click(10, 20, 0);
    assert_eq!(t.transcript().cursor(), (1, 0), "a click below a short thread goes to its last row");
}

// ADR 0008: a thread stays pinned until the unpin.
#[test]
fn a_thread_stays_pinned_until_the_unpin() {
    let mut t = ChatView::default();
    t.update(Msg::Pin("(all notes)".into()));
    assert_eq!(t.pinned(), Some("(all notes)"));
    t.update(Msg::Unpin);
    assert_eq!(t.pinned(), None);
    assert!(!t.shown());
    t.update(Msg::Show);
    assert!(t.shown());
    t.update(Msg::Hide);
    assert!(!t.shown());
}

// PANES-58: a view that the user scrolled up keeps its rows when rows come or go below them; a
// view at the end follows the new rows.
#[test]
fn a_scrolled_view_keeps_its_rows_when_rows_come_below() {
    let mut t = ChatView::default();
    assert_eq!(t.fit(100, 20, false), 80);
    assert_eq!(t.fit(105, 20, false), 85, "the end follows the new rows");
    t.scroll_by(true, 30);
    assert_eq!(t.fit(105, 20, false), 55);
    assert_eq!(t.fit(110, 20, false), 55, "new rows below do not move the view");
    assert_eq!(t.fit(109, 20, false), 55, "nor do rows that go");
    t.scroll_by(false, 1000);
    assert_eq!(t.fit(120, 20, false), 100, "back at the end, the view follows again");
}

// COMP-4, PANES-46, PANES-50: the view changes by its messages: a click gives the transcript the
// keys; a key that the transcript does not know goes back to the parent.
#[test]
fn the_view_changes_by_its_messages() {
    let mut t = ChatView::default();
    t.transcript_mut().show_rows((0..10).map(|i| format!("row {i}")).collect());
    t.update(Msg::Click { y: 2, h: 10, x: 1 });
    assert!(t.transcript().on() && t.transcript().cursor() == (2, 1));
    t.update(Msg::Drag { y: 4, h: 10, x: 3, free: true });
    assert_eq!(t.transcript().cursor(), (4, 3), "a free drag goes to the char under the pointer");
    t.update(Msg::Focus(false));
    assert!(!t.transcript().on());
    let now = std::time::Instant::now();
    assert_eq!(t.update(Msg::Key { act: "copy", page: 5, now }), [Out::Unused]);
    t.update(Msg::Place { row: 4, col: 0 });
    assert_eq!(t.transcript().cursor(), (4, 0));
}

// PANES-34, PANES-50: a drag in a table with box borders selects its cells; a free drag selects
// chars.
#[test]
fn a_free_drag_in_a_table_selects_chars() {
    for free in [false, true] {
        let mut t = ChatView::default();
        t.transcript_mut().show_rows(["┌────┬────┐", "│ a  │ b  │", "└────┴────┘"].map(String::from).into_iter().collect());
        t.update(Msg::Click { y: 1, h: 3, x: 2 });
        t.update(Msg::Drag { y: 1, h: 3, x: 7, free });
        assert_eq!(t.transcript().table().is_some(), !free, "free: {free}");
    }
}

// PANES-55, PANES-58 (plan W4.5): the place of the first row of a view away from the end is of one
// thread at one width: at another width the view keeps the number of its first row, as before the
// counts of the rows came in parts.
#[test]
fn a_new_width_keeps_the_number_of_the_first_row() {
    use crate::core::app::shown::{ItemRows, Part};
    use std::rc::Rc;
    let item = |rows: usize| Rc::new(Part::later(rows, move || ItemRows { lines: vec![ratatui::text::Line::raw("row"); rows], ..Default::default() }));
    let rows = |n: usize| Shown::new(Rc::new(std::cell::RefCell::new((0..50).map(|_| item(n)).collect())), Vec::new());
    let mut t = ChatView::default();
    t.view_rows("a", 80, false, rows(4));
    assert_eq!(t.fit_rows(10, false), 240);
    t.update(Msg::Scroll { up: true, n: 30 });
    t.view_rows("a", 80, false, rows(4));
    assert_eq!(t.fit_rows(10, false), 210);
    t.view_rows("a", 60, false, rows(7));
    assert_eq!(t.fit_rows(10, false), 210, "the same first row of the 400 rows of the other width");
    // At one width, the view follows its first row: here an item that grew above it.
    let grown = Shown::new(Rc::new(std::cell::RefCell::new((0..50).map(|i| item(if i == 3 { 12 } else { 7 })).collect())), Vec::new());
    t.view_rows("a", 60, false, grown);
    assert_eq!(t.fit_rows(10, false), 215, "five rows came above the view");
}
