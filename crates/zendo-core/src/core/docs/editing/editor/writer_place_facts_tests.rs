//! The read cursor as a place in the text, from the editor alone (COMP-2, COMP-4, DOC-4, D22-2).
use crate::core::docs::editing::editor::read::tests::writer_of;
use crate::core::docs::editing::editor::read::{Msg, update};
use crate::core::docs::editing::editor::{self, DocumentChange, Pass, TextPlace, Writer};
use crate::core::times;
use crate::text::markdown::Mark;
use std::ops::Range;
use std::path::Path;

/// The source lines of `lines`.
fn src(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|l| l.to_string()).collect()
}

const LINES: [&str; 3] = ["one two", "", "three four"];

// DOC-4: with no place yet, the place of the cursor in the text is remembered from the rows; once
// it is, the same rows tell nothing.
#[test]
fn the_place_of_the_cursor_is_remembered_from_the_rows() {
    let mut w = writer_of(&LINES);
    let now = times::now().instant;
    update(&mut w, Msg::Place { row: 2, col: 6 }, now);
    let doc = Path::new("/r/a.md");
    let msgs = w.text_place_in(Pass::Front, doc, &src(&LINES));
    let [Msg::Remember(at)] = &msgs[..] else {
        panic!("one place to remember: {msgs:?}");
    };
    assert_eq!(*at, TextPlace::at(doc.into(), 1, (2, 6)));
    update(&mut w, msgs[0].clone(), now);
    assert!(w.text_place_in(Pass::Front, doc, &src(&LINES)).is_empty());
    assert!(w.text_place_in(Pass::Screen, doc, &src(&LINES)).is_empty());
}

// DOC-4: a place on rows of another key puts the cursor back on its place in the text, and the
// place takes the key of the new rows; a place of another document is made anew.
#[test]
fn new_rows_put_the_cursor_back_on_its_place() {
    let mut w = writer_of(&LINES);
    let now = times::now().instant;
    let doc = Path::new("/r/a.md");
    let old = TextPlace::at(doc.into(), 9, (2, 3));
    update(&mut w, Msg::Remember(old.clone()), now);
    let msgs = w.text_place_in(Pass::Front, doc, &src(&LINES));
    assert!(
        matches!(
            &msgs[..],
            [Msg::PutBack { cursor: (2, 3), anchor: None }, Msg::Remember(at)]
                if *at == TextPlace { key: 1, ..old.clone() }
        ),
        "{msgs:?}"
    );
    let other = TextPlace::at("/r/b.md".into(), 9, (2, 3));
    update(&mut w, Msg::Remember(other), now);
    let msgs = w.text_place_in(Pass::Front, doc, &src(&LINES));
    assert!(
        matches!(&msgs[..], [Msg::Remember(at)] if *at == TextPlace::at(doc.into(), 1, (0, 0))),
        "the place of the cursor on the rows: {msgs:?}"
    );
}

// COMP-2, FAIL-1: no document, no message.
#[test]
fn no_document_tells_no_place() {
    let w = Writer::default();
    let src = src(&LINES);
    assert!(
        w.text_place_in(Pass::Front, Path::new("/r/a.md"), &src)
            .is_empty()
    );
    assert_eq!(w.read_places_in(Pass::Front, 0), None);
    assert!(
        w.read_places_moved_in(Pass::Front, (0, (0, 0), None), 0)
            .is_empty()
    );
}

// D22-2: the places of the cursor and of the other end on rows of current blocks; after a render
// the cursor goes to the row of its place, keeps its row on the screen, and a place of other rows
// takes the key of the new rows.
#[test]
fn a_render_moves_the_cursor_to_the_row_of_its_place() {
    let mut w = writer_of(&LINES);
    let now = times::now().instant;
    update(&mut w, Msg::Place { row: 2, col: 1 }, now);
    let places = w.read_places_in(Pass::Front, 0).expect("current rows");
    assert_eq!(places.0, 2, "the row of the cursor");
    assert_eq!(places.2, None, "no other end");
    let msgs = w.read_places_moved_in(Pass::Front, places, 0);
    assert!(
        matches!(
            &msgs[..],
            [Msg::RowsMoved {
                scroll: 0,
                row: 2,
                anchor: None
            }]
        ),
        "the same rows, no place: {msgs:?}"
    );
    let old = TextPlace::at("/r/a.md".into(), 9, (2, 1));
    update(&mut w, Msg::Remember(old.clone()), now);
    let msgs = w.read_places_moved_in(Pass::Front, places, 1);
    assert!(
        matches!(
            &msgs[..],
            [Msg::RowsMoved { row: 3, .. }, Msg::Remember(at)] if *at == TextPlace { key: 1, ..old }
        ),
        "one row of a head more: {msgs:?}"
    );
}

/// A writer with the document of the key `key` at `/r/a.md` of the lines `src`, the head rows
/// `head` and the rows `limit` current.
fn document(
    w: &mut Writer,
    key: u64,
    (src, head): (&[String], &[&str]),
    limit: Option<Range<usize>>,
) {
    let change = DocumentChange {
        key,
        path: "/r/a.md".into(),
        src: src.iter().map(|l| (l.clone(), Mark::None)).collect(),
        body: None,
        width: 40,
        head: head.iter().map(|h| h.to_string()).collect(),
        limit,
        live: None,
    };
    editor::update(w, editor::Msg::Document(Box::new(change)), times::now());
}

// DOC-4, DOC-25: a render of a window under the same text that left the rows of the cursor as they
// were keeps its place: the place takes the key of the new rows, and the cursor is not put back.
#[test]
fn a_window_render_above_the_cursor_keeps_its_place() {
    let lines: Vec<String> = (0..200)
        .map(|i| {
            if i % 2 == 0 {
                format!("line {i}")
            } else {
                String::new()
            }
        })
        .collect();
    let mut w = Writer::default();
    document(&mut w, 1, (&lines, &[]), Some(0..10));
    let now = times::now().instant;
    update(&mut w, Msg::Place { row: 2, col: 1 }, now);
    let doc = Path::new("/r/a.md");
    let msgs = w.text_place_in(Pass::Front, doc, &lines);
    for m in msgs {
        update(&mut w, m, now);
    }
    let before = w.reader().at().cloned().expect("a place");
    document(&mut w, 1, (&lines, &[]), Some(0..60));
    let rows = w.document().map(|d| d.geometry().as_ref().clone()).unwrap();
    assert!(
        rows.kept
            .is_some_and(|(key, from)| key == before.key && from > 2),
        "the window kept the rows above it: {:?}",
        rows.kept
    );
    let msgs = w.text_place_in(Pass::Front, doc, &lines);
    assert!(
        matches!(&msgs[..], [Msg::Remember(at)] if *at == TextPlace { key: rows.key, ..before.clone() }),
        "no put back: {msgs:?}"
    );
}

// DOC-4: a cursor on a row of the head has no place in the text: new rows leave it on its row.
#[test]
fn a_cursor_in_the_head_keeps_its_row() {
    let lines = src(&LINES);
    let mut w = Writer::default();
    document(&mut w, 1, (&lines, &["Title", ""]), None);
    let now = times::now().instant;
    update(&mut w, Msg::Place { row: 0, col: 4 }, now);
    let doc = Path::new("/r/a.md");
    let head = TextPlace {
        in_head: (true, false),
        ..TextPlace::at(doc.into(), 9, (2, 3))
    };
    update(&mut w, Msg::Remember(head), now);
    let msgs = w.text_place_in(Pass::Front, doc, &lines);
    assert!(
        matches!(
            &msgs[..],
            [
                Msg::PutBack {
                    cursor: (0, 4),
                    anchor: None
                },
                Msg::Remember(_)
            ]
        ),
        "the row of the head: {msgs:?}"
    );
    let text = TextPlace::at(doc.into(), 9, (2, 3));
    update(&mut w, Msg::Remember(text), now);
    let msgs = w.text_place_in(Pass::Front, doc, &lines);
    assert!(
        matches!(
            &msgs[..],
            [
                Msg::PutBack {
                    cursor: (4, 3),
                    anchor: None
                },
                Msg::Remember(_)
            ]
        ),
        "a place in the text goes under the two rows of the head: {msgs:?}"
    );
}

// DOC-4: a place that stood on the decoration of its row, a bullet, goes back over that decoration
// on the new rows.
#[test]
fn a_place_on_a_bullet_goes_back_over_the_bullet() {
    let lines = src(&["- one two"]);
    let mut w = Writer::default();
    document(&mut w, 1, (&lines, &[]), None);
    let doc = Path::new("/r/a.md");
    let row = w.read_row_text(Some(1), 0).unwrap_or_default().to_string();
    let col = row
        .chars()
        .position(|c| c == 'o')
        .expect("the text of the item");
    assert!(col > 0, "a bullet before the text: {row:?}");
    let now = times::now().instant;
    for (lead, want) in [(0, col), (col, 0)] {
        let at = TextPlace {
            lead: (lead, 0),
            ..TextPlace::at(doc.into(), 9, (0, 2))
        };
        update(&mut w, Msg::Remember(at), now);
        let msgs = w.text_place_in(Pass::Front, doc, &lines);
        assert!(
            matches!(&msgs[..], [Msg::PutBack { cursor, .. }, _] if *cursor == (0, want)),
            "lead {lead}: {msgs:?}"
        );
    }
}

// D22-2: after a render, the other end of the selection goes to the row of its place too.
#[test]
fn a_render_moves_the_other_end_to_the_row_of_its_place() {
    let mut w = writer_of(&LINES);
    let now = times::now().instant;
    update(&mut w, Msg::Place { row: 0, col: 1 }, now);
    update(&mut w, Msg::Select, now);
    update(&mut w, Msg::MoveRows { by: 2 }, now);
    let places = w.read_places_in(Pass::Front, 0).expect("current rows");
    assert!(places.2.is_some(), "the place of the other end");
    let msgs = w.read_places_moved_in(Pass::Front, places, 1);
    assert!(
        matches!(
            &msgs[..],
            [Msg::RowsMoved {
                row: 3,
                anchor: Some(1),
                ..
            }]
        ),
        "one row of a head more for both ends: {msgs:?}"
    );
}
