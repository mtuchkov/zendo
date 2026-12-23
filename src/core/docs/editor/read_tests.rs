//! The read view without an app (COMP-4).
use super::{Msg, Out, Writer, update};
use crate::core::docs::editor;
use crate::core::docs::editor::{DocumentChange, TextPlace};
use crate::testing;
use crate::text::ink::Ink;
use crate::text::{ink, markdown};
use std::time::{Duration, Instant};

/// A writer whose model has the rows of `lines` (DOC-2); the tests of the view use it too.
pub(in crate::core::docs::editor) fn writer_of(lines: &[&str]) -> Writer {
    let mut w = Writer::default();
    let src = lines
        .iter()
        .map(|l| (l.to_string(), markdown::Mark::None))
        .collect();
    let change = DocumentChange {
        key: 1,
        path: "/r/a.md".into(),
        src,
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    };
    editor::update(
        &mut w,
        editor::Msg::Document(Box::new(change)),
        testing::now(),
    );
    w
}

// COMP-4, NOTE-17: the read cursor moves by rows, chars and words in the rows of the model; a move by
// words tells how far it went; a selection starts at the cursor and goes.
#[test]
fn the_read_view_moves_by_its_messages() {
    let mut w = writer_of(&["one two", "", "three"]);
    update(&mut w, Msg::MoveRows { by: 1 }, testing::now().instant);
    assert_eq!(w.reader().cursor().0, 1);
    update(
        &mut w,
        Msg::Place { row: 0, col: 0 },
        testing::now().instant,
    );
    update(&mut w, Msg::Select, testing::now().instant);
    update(&mut w, Msg::MoveCol { right: true }, testing::now().instant);
    assert_eq!(
        (w.reader().cursor(), w.reader().anchor()),
        ((0, 1), Some((0, 0)))
    );
    let out = update(
        &mut w,
        Msg::MoveWord { right: true },
        testing::now().instant,
    );
    assert!(
        matches!(out[..], [Out::Steps(n)] if n == 3),
        "the chars to the next word count: {out:?}"
    );
    update(&mut w, Msg::Unselect, testing::now().instant);
    assert_eq!(w.reader().anchor(), None);
}

// DOC-4: a selection that starts at the cursor starts at the place of the cursor in the text too.
#[test]
fn a_selection_starts_at_the_place_of_the_cursor() {
    let mut w = Writer::default();
    update(
        &mut w,
        Msg::Place { row: 2, col: 3 },
        testing::now().instant,
    );
    let at = TextPlace::at("/r/a.md".into(), 1, (5, 7));
    update(&mut w, Msg::Remember(at), testing::now().instant);
    update(&mut w, Msg::ToggleSelect, testing::now().instant);
    assert_eq!(
        w.reader().at().and_then(|at| at.anchor),
        Some((5, 7)),
        "the other end at the place of the cursor"
    );
    update(&mut w, Msg::ToggleSelect, testing::now().instant);
    assert_eq!(
        w.reader().at().and_then(|at| at.anchor),
        None,
        "no other end"
    );
}

/// A writer on the code file `/r/a.rs` of three lines, with the author row of the annotation of
/// line 1 from a source and an empty place of one row reserved above line 2 (DOC-19, DOC-20).
fn annotated() -> Writer {
    use crate::core::docs::editor::{Annotated, Annotation, News};
    let mut w = Writer::default();
    let src = ["fn one() {}", "fn two() {}", "fn three() {}"]
        .iter()
        .map(|l| (l.to_string(), markdown::Mark::None))
        .collect();
    let change = DocumentChange {
        key: 1,
        path: "/r/a.rs".into(),
        src,
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    };
    editor::update(
        &mut w,
        editor::Msg::Document(Box::new(change)),
        testing::now(),
    );
    editor::update(
        &mut w,
        editor::Msg::AskAnnotations(vec![(2, 1)]),
        testing::now(),
    );
    let (ticket, version) = w.annotations_asked().expect("the ask");
    let row = vec![ink::Row::whole("Ann", Ink::default())];
    let answer = Annotated {
        path: "/r/a.rs".into(),
        ticket,
        version,
        annotations: vec![Annotation::new(1, row, 7)],
    };
    editor::update(
        &mut w,
        editor::Msg::News(News::Annotated(Box::new(answer))),
        testing::now(),
    );
    w
}

// DOC-22, DOC-23: a click on an annotation tells the parent that it was on an annotation, so that
// the cursor does not go into it, with the message of the annotation; a reserved place with no
// content yet gives no message, and a click on text tells nothing.
#[test]
fn a_click_on_an_annotation_tells_its_message() {
    let mut w = annotated();
    let rows = w.document().expect("a document").geometry().rows.clone();
    assert_eq!(
        update(&mut w, Msg::Click(rows[1] - 1), testing::now().instant),
        [Out::OnAnnotation { click: Some(7) }],
        "the author row of line 1"
    );
    assert_eq!(
        update(&mut w, Msg::Click(rows[2] - 1), testing::now().instant),
        [Out::OnAnnotation { click: None }],
        "the reserved place"
    );
    assert_eq!(
        update(&mut w, Msg::Click(rows[1]), testing::now().instant),
        [],
        "the text of line 1"
    );
    assert_eq!(
        update(
            &mut Writer::default(),
            Msg::Click(0),
            testing::now().instant
        ),
        [],
        "no document"
    );
}

const TABLE: [&str; 8] = [
    "```",
    "┌──────┬──────────┐",
    "│ Name │ Value    │",
    "├──────┼──────────┤",
    "│ a    │ first    │",
    "│ b    │ second   │",
    "└──────┴──────────┘",
    "```",
];

// MSG-3, COMP-4, PANES-42 (#302): the read view takes the time of the message of the root as a
// parameter of its update: in a table of a code block, a second press at the edge of a cell soon
// after the stop goes on to the next cell, a slow one stops again; the message of the stop holds no
// time.
#[test]
fn the_read_view_takes_the_time_of_its_update() {
    let t0 = testing::now().instant;
    let press = |w: &mut Writer, at: Instant| {
        update(w, Msg::MoveCol { right: true }, at);
        update(
            w,
            Msg::SoftStop {
                act: "select_right",
                before: (4, 8),
            },
            at,
        );
        w.reader().cursor()
    };
    let start = |w: &mut Writer| {
        update(w, Msg::Place { row: 4, col: 4 }, t0);
        update(w, Msg::Select, t0);
        update(w, Msg::Place { row: 4, col: 8 }, t0);
    };
    let mut w = writer_of(&TABLE);
    start(&mut w);
    assert_eq!(press(&mut w, t0), (4, 8), "the edge of the cell: a stop");
    assert_eq!(
        press(&mut w, t0 + Duration::from_millis(150)),
        (4, 10),
        "a quick press goes on"
    );
    let mut w = writer_of(&TABLE);
    start(&mut w);
    press(&mut w, t0);
    assert_eq!(
        press(&mut w, t0 + Duration::from_millis(900)),
        (4, 8),
        "a slow press stops again"
    );
}

// CORE-3 (#188): a message of the read view that a test sends crosses the threads of the runtime
// in plain data, since the root `Msg` is `Send`, and comes back as the message that it names; a
// fit, a correction of the view that comes from the core alone, has no plain form.
#[test]
fn a_plain_message_of_the_read_view_names_its_message() {
    fn sent<T: Send>(_: &T) {}
    let plain = super::PlainMsg::try_from(Msg::SetPlace {
        scroll: 2,
        row: 5,
        col: 1,
    })
    .expect("a test sends it");
    sent(&plain);
    assert!(matches!(
        Msg::from(plain),
        Msg::SetPlace {
            scroll: 2,
            row: 5,
            col: 1
        }
    ));
    let fit = Msg::Fit { height: 9 };
    assert!(
        matches!(
            super::PlainMsg::try_from(fit),
            Err(Msg::Fit { height: 9, .. })
        ),
        "a fit stays in the core"
    );
}

// LAYOUT-3, COMP-4: a fit keeps the cursor in the rows of the document of the model, which the
// message does not carry.
#[test]
fn a_fit_keeps_the_cursor_in_the_rows_of_the_document() {
    let mut w = writer_of(&["one two", "", "three"]);
    let now = testing::now().instant;
    let moved = Msg::RowsMoved {
        scroll: 0,
        row: 10,
        anchor: None,
    };
    update(&mut w, moved, now);
    update(&mut w, Msg::Fit { height: 5 }, now);
    assert_eq!(w.reader().cursor(), (2, 0), "on the last row");
    update(&mut w, Msg::Screen(Box::new(Msg::Fit { height: 5 })), now);
    assert_eq!(w.reader().cursor(), (2, 0));
}
