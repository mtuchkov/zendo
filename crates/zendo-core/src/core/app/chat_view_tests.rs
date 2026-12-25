//! The view of the chat pane without an app (ADR 0008).
use super::settle::parent::send;
use super::{ChatView, Msg, Out, Threads};
use crate::core::app;
use crate::core::times;
use crate::text::ink::{Ink, Row, piece};
use zendo_test_support::testing;

/// The fit of the rows `rows` of a thread with no items, in a view of `h` rows.
fn fit_rows(t: &mut ChatView, threads: &mut Threads, rows: Vec<String>, h: usize) {
    send(
        t,
        Msg::After {
            rows: rows
                .into_iter()
                .map(|r| Row::of(vec![piece(r, Ink::default())]))
                .collect(),
            names: Vec::new(),
        },
        threads,
    );
    send(
        t,
        Msg::Fit {
            key: "a".into(),
            width: 80,
            height: h,
            hold: false,
            now: times::now(),
        },
        threads,
    );
}

// ADR 0008: the view shows the end of the thread, scrolls away from it, and stays in the thread.
#[test]
fn the_view_scrolls_from_the_end_of_the_thread() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    assert_eq!(t.fit(100, 20, false), 80, "the end of the thread");
    t.scroll_by(true, 30);
    assert_eq!(t.fit(100, 20, false), 50);
    t.scroll_by(true, 1000);
    assert_eq!(
        t.fit(100, 20, false),
        0,
        "the start of the thread is the limit"
    );
    t.scroll_by(false, 10);
    assert_eq!(t.fit(100, 20, false), 10);
    send(&mut t, Msg::ToEnd, &mut th);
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
    assert_eq!(
        t.fit(100, 20, false),
        76,
        "the view stays when the input takes the keys"
    );
}

// PANES-46: a click in the transcript puts its cursor under the pointer, and the view stays.
#[test]
fn a_click_puts_the_cursor_of_the_transcript_under_the_pointer() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    fit_rows(
        &mut t,
        &mut th,
        (0..100).map(|i| format!("row {i}")).collect(),
        20,
    );
    t.scroll_by(true, 30);
    assert_eq!(t.fit(100, 20, false), 50);
    send(&mut t, Msg::Click { y: 3, h: 20, x: 2 }, &mut th);
    assert!(t.transcript().on(), "the transcript has the keys");
    assert_eq!(t.transcript().cursor(), (53, 2));
    assert_eq!(t.fit(100, 20, true), 50, "the view stays");
    send(
        &mut t,
        Msg::Click {
            y: 19,
            h: 20,
            x: 50,
        },
        &mut th,
    );
    assert_eq!(
        t.transcript().cursor(),
        (69, 5),
        "the cursor stays in the row"
    );
    fit_rows(&mut t, &mut th, vec!["one".into(), "two".into()], 20);
    send(&mut t, Msg::Click { y: 10, h: 20, x: 0 }, &mut th);
    assert_eq!(
        t.transcript().cursor(),
        (1, 0),
        "a click below a short thread goes to its last row"
    );
}

// PANES-14, PANES-59: while the transcript has the keys, the wheel moves the view and the cursor by
// its rows, as in read mode: the view does not stop where the cursor reaches its last row, and goes
// up to the first row of the thread and back to its end.
#[test]
fn the_wheel_moves_the_view_and_the_cursor_of_the_transcript() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    fit_rows(
        &mut t,
        &mut th,
        (0..100).map(|i| format!("row {i}")).collect(),
        20,
    );
    send(&mut t, Msg::Click { y: 19, h: 20, x: 2 }, &mut th);
    assert_eq!(
        (t.transcript().cursor(), t.fit(100, 20, true)),
        ((99, 2), 80)
    );
    send(&mut t, Msg::Wheel { up: true, n: 3 }, &mut th);
    assert_eq!(
        (t.transcript().cursor(), t.fit(100, 20, true)),
        ((96, 2), 77),
        "the cursor keeps its row on the screen"
    );
    (0..40).for_each(|_| drop(send(&mut t, Msg::Wheel { up: true, n: 3 }, &mut th)));
    assert_eq!(
        (t.transcript().cursor().0, t.fit(100, 20, true)),
        (0, 0),
        "the first row of the thread"
    );
    (0..40).for_each(|_| drop(send(&mut t, Msg::Wheel { up: false, n: 3 }, &mut th)));
    assert_eq!(
        (t.transcript().cursor().0, t.fit(100, 20, true)),
        (99, 80),
        "the end of the thread"
    );
}

// PANES-59: while the transcript has the keys, a selection made with the keys grows with the
// cursor that the wheel moves, and keeps its start.
#[test]
fn a_selection_made_with_the_keys_grows_with_the_wheel() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    fit_rows(
        &mut t,
        &mut th,
        (0..100).map(|i| format!("row {i}")).collect(),
        20,
    );
    send(&mut t, Msg::Click { y: 19, h: 20, x: 2 }, &mut th);
    let now = testing::now();
    send(
        &mut t,
        Msg::Key {
            act: "select_left",
            page: 5,
            now,
        },
        &mut th,
    );
    assert_eq!(
        t.transcript().selection(),
        Some(((99, 1), (99, 2))),
        "the keys start a selection"
    );
    send(&mut t, Msg::Wheel { up: true, n: 3 }, &mut th);
    assert_eq!(
        t.transcript().selection(),
        Some(((96, 1), (99, 2))),
        "the selection grows with the cursor"
    );
    send(&mut t, Msg::Wheel { up: false, n: 3 }, &mut th);
    assert_eq!(
        t.transcript().selection(),
        Some(((99, 1), (99, 2))),
        "and shrinks back with it"
    );
}

// ADR 0008: a thread stays pinned until the unpin.
#[test]
fn a_thread_stays_pinned_until_the_unpin() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    send(&mut t, Msg::Pin("(all notes)".into()), &mut th);
    assert_eq!(t.pinned(), Some("(all notes)"));
    send(&mut t, Msg::Unpin, &mut th);
    assert_eq!(t.pinned(), None);
    assert!(!t.shown());
    send(&mut t, Msg::Show, &mut th);
    assert!(t.shown());
    send(&mut t, Msg::Hide, &mut th);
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
    assert_eq!(
        t.fit(110, 20, false),
        55,
        "new rows below do not move the view"
    );
    assert_eq!(t.fit(109, 20, false), 55, "nor do rows that go");
    t.scroll_by(false, 1000);
    assert_eq!(
        t.fit(120, 20, false),
        100,
        "back at the end, the view follows again"
    );
}

// COMP-4, PANES-46, PANES-50: the view changes by its messages: a click gives the transcript the
// keys; a key that the transcript does not know goes back to the parent.
#[test]
fn the_view_changes_by_its_messages() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    fit_rows(
        &mut t,
        &mut th,
        (0..10).map(|i| format!("row {i}")).collect(),
        10,
    );
    send(&mut t, Msg::Click { y: 2, h: 10, x: 1 }, &mut th);
    assert!(t.transcript().on() && t.transcript().cursor() == (2, 1));
    send(
        &mut t,
        Msg::Drag {
            y: 4,
            h: 10,
            x: 3,
            free: true,
        },
        &mut th,
    );
    assert_eq!(
        t.transcript().cursor(),
        (4, 3),
        "a free drag goes to the char under the pointer"
    );
    send(&mut t, Msg::Focus(false), &mut th);
    assert!(!t.transcript().on());
    let now = testing::now();
    assert_eq!(
        send(
            &mut t,
            Msg::Key {
                act: "copy",
                page: 5,
                now
            },
            &mut th
        ),
        [Out::Unused]
    );
    send(&mut t, Msg::Place { row: 4, col: 0 }, &mut th);
    assert_eq!(t.transcript().cursor(), (4, 0));
}

// PANES-34, PANES-50: a drag in a table with box borders selects its cells; a free drag selects
// chars.
#[test]
fn a_free_drag_in_a_table_selects_chars() {
    for free in [false, true] {
        let (mut t, mut th) = (ChatView::default(), Threads::default());
        fit_rows(
            &mut t,
            &mut th,
            ["┌────┬────┐", "│ a  │ b  │", "└────┴────┘"]
                .map(String::from)
                .to_vec(),
            3,
        );
        send(&mut t, Msg::Click { y: 1, h: 3, x: 2 }, &mut th);
        send(
            &mut t,
            Msg::Drag {
                y: 1,
                h: 3,
                x: 7,
                free,
            },
            &mut th,
        );
        assert_eq!(
            t.transcript().table(&t.rows(&th)).is_some(),
            !free,
            "free: {free}"
        );
    }
}

// PANES-55, PANES-58 (plan W4.5): the place of the first row of a view away from the end is of one
// thread at one width: at another width the view keeps the number of its first row, as before the
// counts of the rows came in parts.
#[test]
fn a_new_width_keeps_the_number_of_the_first_row() {
    use crate::core::agent::TranscriptMsg as T;
    use crate::core::agent::transcript_update as update;
    let mut th = Threads::default();
    let now = testing::now();
    // Fifty items of four rows at the width 10, of eight at the width 6.
    (0..50).for_each(|i| {
        th.entry_in_test("a").push(
            app::Item::Error(format!("item{i:0>6} rows{i:0>6} of_{i:0>7} it{i:0>8}")),
            now,
        )
    });
    let fit = |t: &mut ChatView, th: &mut Threads, width: usize| {
        update(
            th,
            T::Fit {
                key: "a".into(),
                width,
            },
            times::now(),
        );
        send(
            t,
            Msg::Fit {
                key: "a".into(),
                width,
                height: 10,
                hold: false,
                now: times::now(),
            },
            th,
        );
        t.view_start(t.rows(th).len(), 10)
    };
    let mut t = ChatView::default();
    assert_eq!(fit(&mut t, &mut th, 10), 240);
    send(&mut t, Msg::Scroll { up: true, n: 30 }, &mut th);
    assert_eq!(fit(&mut t, &mut th, 10), 210);
    assert_eq!(
        fit(&mut t, &mut th, 6),
        210,
        "the same first row of the 450 rows of the other width"
    );
    // At one width, the view follows its first row: here an item that went before the first one.
    update(
        &mut th,
        T::Session {
            key: "a".into(),
            id: "s".into(),
            resumed: true,
        },
        times::now(),
    );
    assert_eq!(fit(&mut t, &mut th, 6), 212, "two rows came above the view");
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime opens the chat panel as a key of the chat
// does; the view tells its parent, which starts the agent and shows the view, and does not show
// itself.
#[test]
fn the_open_of_the_chat_panel_goes_to_the_parent() {
    let (mut t, th) = (ChatView::default(), Threads::default());
    assert_eq!(t.update(Msg::Open, &th), [Out::Open]);
    assert!(!t.shown, "the parent shows the view");
}
