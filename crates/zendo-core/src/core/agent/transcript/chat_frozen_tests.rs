//! The frozen rows of the transcript (PANES-51, PANES-54 to PANES-57, ADR 0026).
use super::super::settle::parent::send;
use crate::core::agent::transcript::Msg;
use crate::core::agent::transcript::Threads;
use crate::core::agent::transcript::chat_view::{ChatView, Msg as ViewMsg};
use crate::core::agent::transcript::update;
use crate::core::shared::Item;
use crate::core::times;
use crate::text::ink::{Ink, Row, piece};
use zendo_test_support::testing;

fn lines(texts: &[&str]) -> Vec<Row> {
    texts
        .iter()
        .map(|t| Row::of(vec![piece(*t, Ink::default())]))
        .collect()
}

fn numbered(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("row {i}")).collect()
}

/// The fit of the thread `key` at `width` with the rows `after` after its items, while `hold`;
/// then the rows that a draw shows, as text, and the number of the rows that wait below them.
fn view(
    t: &mut ChatView,
    threads: &mut Threads,
    (key, width): (&str, usize),
    hold: bool,
    after: &[&str],
) -> (Vec<String>, usize) {
    let now = times::now();
    send(
        t,
        ViewMsg::After {
            rows: lines(after),
            names: Vec::new(),
        },
        threads,
    );
    send(
        t,
        ViewMsg::Fit {
            key: key.into(),
            width,
            height: 100,
            hold,
            now,
        },
        threads,
    );
    let (rows, new) = t.drawn((key, width), hold, threads, now);
    (rows.texts(), new)
}

/// The transcript has the keys, with the cursor on its last row.
fn on(t: &mut ChatView, threads: &mut Threads) {
    send(t, ViewMsg::Focus(true), threads);
}

fn select(t: &mut ChatView, threads: &mut Threads, (row, col): (usize, usize)) {
    send(t, ViewMsg::Place { row, col }, threads);
    send(
        t,
        ViewMsg::Key {
            act: "select",
            page: 1,
            now: testing::now(),
        },
        threads,
    );
}

fn text(t: &ChatView, threads: &Threads) -> String {
    t.transcript().text(&t.rows(threads))
}

// PANES-51: while the transcript has the keys, its rows stay, and new output waits below them.
#[test]
fn the_rows_stay_while_the_transcript_has_the_keys() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    let ten = numbered(10);
    let ten: Vec<&str> = ten.iter().map(String::as_str).collect();
    let (shown, new) = view(&mut t, &mut th, ("a", 80), false, &ten);
    assert_eq!((shown.len(), new), (10, 0), "live rows without the keys");
    on(&mut t, &mut th);
    view(&mut t, &mut th, ("a", 80), true, &ten);
    let mut more = ten.clone();
    more.extend(["row 10", "row 11", "row 12"]);
    let (shown, new) = view(&mut t, &mut th, ("a", 80), true, &more);
    assert_eq!(
        (shown, new),
        (numbered(10), 3),
        "the frozen rows, and the count of new ones"
    );
    assert_eq!(t.rows(&th).len(), 10, "the cursor works in the frozen rows");
    let (shown, new) = view(&mut t, &mut th, ("a", 80), false, &more);
    assert_eq!(
        (shown.len(), new),
        (13, 0),
        "without the keys the rows are live again"
    );
}

// PANES-57: a message that grows after the freeze keeps its frozen rows; the rest is new rows.
#[test]
fn a_message_that_grows_keeps_its_frozen_rows() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    let now = times::now();
    update(
        &mut th,
        Msg::User {
            key: "a".into(),
            text: "question".into(),
        },
        now,
    );
    update(
        &mut th,
        Msg::Text {
            key: "a".into(),
            text: "the answer starts".into(),
        },
        now,
    );
    update(
        &mut th,
        Msg::Fit {
            key: "a".into(),
            width: 80,
        },
        now,
    );
    on(&mut t, &mut th);
    let (frozen, _) = view(&mut t, &mut th, ("a", 80), true, &[]);
    update(
        &mut th,
        Msg::Text {
            key: "a".into(),
            text: " here and\n\ngoes on".into(),
        },
        now,
    );
    update(
        &mut th,
        Msg::Fit {
            key: "a".into(),
            width: 80,
        },
        now,
    );
    let (shown, new) = view(&mut t, &mut th, ("a", 80), true, &[]);
    assert_eq!(
        (shown, new),
        (frozen, 2),
        "the frozen rows of the message, and its rows that wait"
    );
}

// PANES-54: `bottom` takes the new rows and moves the cursor to the last row with text; the
// selection keeps its start.
#[test]
fn bottom_takes_the_new_rows_and_keeps_the_selection() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    on(&mut t, &mut th);
    view(&mut t, &mut th, ("a", 80), true, &["one", "two", "three"]);
    select(&mut t, &mut th, (1, 0));
    let (shown, new) = view(
        &mut t,
        &mut th,
        ("a", 80),
        true,
        &["one", "two", "three", "four", "five", ""],
    );
    assert_eq!((shown.len(), new), (3, 3));
    send(&mut t, ViewMsg::Refreeze(super::Refreeze::End), &mut th);
    let (shown, new) = view(
        &mut t,
        &mut th,
        ("a", 80),
        true,
        &["one", "two", "three", "four", "five", ""],
    );
    assert_eq!(
        (shown.len(), new),
        (6, 0),
        "the new rows are in the transcript"
    );
    assert_eq!(t.transcript().cursor(), (4, 0), "the last row with text");
    assert_eq!(
        text(&t, &th),
        "two\nthree\nfour\nf",
        "the selection grows from its start"
    );
}

// PANES-55: another thread in the chat pane drops the frozen rows and the selection, and the
// cursor goes to the last row with text. The cursor on row 16 of a thread of 6 rows stopped zendo.
#[test]
fn a_shorter_thread_starts_the_transcript_over() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    on(&mut t, &mut th);
    let long = numbered(17);
    view(
        &mut t,
        &mut th,
        ("a", 80),
        true,
        &long.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    select(&mut t, &mut th, (12, 0));
    send(&mut t, ViewMsg::Place { row: 16, col: 3 }, &mut th);
    let (shown, new) = view(
        &mut t,
        &mut th,
        ("b", 80),
        true,
        &["one", "two", "three", "", "five", ""],
    );
    assert_eq!((shown.len(), new), (6, 0), "the rows of the other thread");
    assert_eq!(t.transcript().cursor(), (4, 0), "the last row with text");
    assert!(!t.transcript().selecting(), "no text is selected");
    assert_eq!(t.fit(6, 20, true), 0);
}

// PANES-56: a new width freezes the new rows, drops the selection and puts the cursor on the last
// row with text; `o` on a step freezes the new rows, keeps the cursor and drops the selection.
#[test]
fn a_new_width_or_a_step_freezes_the_new_rows() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    on(&mut t, &mut th);
    view(&mut t, &mut th, ("a", 80), true, &["one", "two", "three"]);
    select(&mut t, &mut th, (0, 0));
    let (shown, _) = view(
        &mut t,
        &mut th,
        ("a", 60),
        true,
        &["one", "two", "thr", "ee", ""],
    );
    assert_eq!(shown.len(), 5, "the rows of the new width");
    assert_eq!(t.transcript().cursor(), (3, 0));
    assert!(!t.transcript().selecting());
    select(&mut t, &mut th, (1, 1));
    send(&mut t, ViewMsg::Refreeze(super::Refreeze::Step), &mut th);
    let (shown, _) = view(
        &mut t,
        &mut th,
        ("a", 60),
        true,
        &["one", "two", "  step", "thr", "ee", ""],
    );
    assert_eq!(shown.len(), 6, "the step is open");
    assert_eq!(
        t.transcript().cursor(),
        (1, 1),
        "the cursor stays on the step"
    );
    assert!(!t.transcript().selecting());
}

// PANES-51, PANES-57, VIEW-6, BUDGET-1: a freeze shares the rows of the items with the model: it
// lays no item, also of a thread of 5,000 items, and the frozen rows stay those of the items when
// they froze while the thread changes.
#[test]
fn a_freeze_lays_no_rows() {
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    let now = times::now();
    (0..5000).for_each(|i| {
        th.entry_in_test("a")
            .push(Item::Info(format!("message {i}")), now.instant)
    });
    update(
        &mut th,
        Msg::Fit {
            key: "a".into(),
            width: 80,
        },
        now,
    );
    view(&mut t, &mut th, ("a", 80), false, &[]);
    on(&mut t, &mut th);
    let before = th["a"].laid().work();
    view(&mut t, &mut th, ("a", 80), true, &[]);
    assert_eq!(
        th["a"].laid().work().laid,
        before.laid,
        "the freeze lays no item"
    );
    update(
        &mut th,
        Msg::Item {
            key: "a".into(),
            item: Item::Info("the last one".into()),
        },
        now,
    );
    update(
        &mut th,
        Msg::Fit {
            key: "a".into(),
            width: 80,
        },
        now,
    );
    let (shown, new) = view(&mut t, &mut th, ("a", 80), true, &[]);
    assert_eq!(
        (shown.len(), new),
        (10_000, 2),
        "the frozen rows and the rows that wait"
    );
    assert_eq!(
        shown[9998], "message 4999",
        "the frozen rows of the last message"
    );
    assert_eq!(
        t.transcript().row_text(9998, &t.rows(&th)),
        "message 4999",
        "the cursor reads the frozen rows"
    );
}
