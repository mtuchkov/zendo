//! The read cursor as a place in the text, from the editor alone (COMP-2, COMP-4, DOC-4, D22-2).
use crate::core::editor::read::tests::writer_of;
use crate::core::editor::read::{Msg, update};
use crate::core::editor::{Pass, TextPlace, Writer};
use crate::testing;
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
    let now = testing::now().instant;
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
    let now = testing::now().instant;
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
    let now = testing::now().instant;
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
