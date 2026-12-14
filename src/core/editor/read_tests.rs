//! The read view without an app (COMP-4).
use super::{Msg, Out, Writer, update};

/// A writer whose model has the rows of `lines` (DOC-2).
fn writer_of(lines: &[&str]) -> Writer {
    let mut w = Writer::default();
    let src = lines.iter().map(|l| (l.to_string(), crate::text::markdown::Mark::None)).collect();
    let change = crate::core::editor::DocumentChange { key: 1, path: "/r/a.md".into(), src, body: None, width: 40, head: vec![], limit: None, live: None };
    crate::core::editor::update(&mut w, crate::core::editor::Msg::Document(Box::new(change)));
    w
}

// COMP-4, NOTE-17: the read cursor moves by rows, chars and words in the rows of the model; a move by
// words tells how far it went; a selection starts at the cursor and goes.
#[test]
fn the_read_view_moves_by_its_messages() {
    let mut w = writer_of(&["one two", "", "three"]);
    update(&mut w, Msg::MoveRows { by: 1 });
    assert_eq!(w.view().cursor().0, 1);
    update(&mut w, Msg::Place { row: 0, col: 0 });
    update(&mut w, Msg::Select);
    update(&mut w, Msg::MoveCol { right: true });
    assert_eq!((w.view().cursor(), w.view().anchor()), ((0, 1), Some((0, 0))));
    let out = update(&mut w, Msg::MoveWord { right: true });
    assert!(matches!(out[..], [Out::Steps(n)] if n == 3), "the chars to the next word count: {out:?}");
    update(&mut w, Msg::Unselect);
    assert_eq!(w.view().anchor(), None);
}

// DOC-4: a selection that starts at the cursor starts at the place of the cursor in the text too.
#[test]
fn a_selection_starts_at_the_place_of_the_cursor() {
    let mut w = Writer::default();
    update(&mut w, Msg::Place { row: 2, col: 3 });
    let at = crate::core::editor::TextPlace::at("/r/a.md".into(), 1, (5, 7));
    update(&mut w, Msg::Remember(at));
    update(&mut w, Msg::ToggleSelect);
    assert_eq!(w.view().at().and_then(|at| at.anchor), Some((5, 7)), "the other end at the place of the cursor");
    update(&mut w, Msg::ToggleSelect);
    assert_eq!(w.view().at().and_then(|at| at.anchor), None, "no other end");
}

/// A writer on the code file `/r/a.rs` of three lines, with the author row of the annotation of
/// line 1 from a source and an empty place of one row reserved above line 2 (DOC-19, DOC-20).
fn annotated() -> Writer {
    use crate::core::editor::{Annotated, Annotation, News};
    let mut w = Writer::default();
    let src = ["fn one() {}", "fn two() {}", "fn three() {}"].iter().map(|l| (l.to_string(), crate::text::markdown::Mark::None)).collect();
    let change = crate::core::editor::DocumentChange { key: 1, path: "/r/a.rs".into(), src, body: None, width: 40, head: vec![], limit: None, live: None };
    crate::core::editor::update(&mut w, crate::core::editor::Msg::Document(Box::new(change)));
    crate::core::editor::update(&mut w, crate::core::editor::Msg::AskAnnotations(vec![(2, 1)]));
    let (ticket, version) = w.annotations_asked().expect("the ask");
    let row = vec![crate::text::ink::Row::whole("Ann", crate::text::ink::Ink::default())];
    let answer = Annotated { path: "/r/a.rs".into(), ticket, version, annotations: vec![Annotation::new(1, row, 7)] };
    crate::core::editor::update(&mut w, crate::core::editor::Msg::News(News::Annotated(Box::new(answer))));
    w
}

// DOC-22, DOC-23, COMP-6: a click on an annotation asks its source to take the message of the
// annotation, and tells that it was on an annotation, so that the cursor does not go into it; a
// reserved place with no content yet gives no message, and a click on text tells nothing.
#[test]
fn a_click_on_an_annotation_asks_for_its_message() {
    let mut w = annotated();
    let rows = w.document().expect("a document").geometry().rows.clone();
    let annotation = Out::Do(crate::core::editor::Cmd::Annotation { path: "/r/a.rs".into(), click: 7 });
    assert_eq!(update(&mut w, Msg::Click(rows[1] - 1)), [annotation, Out::OnAnnotation], "the author row of line 1");
    assert_eq!(update(&mut w, Msg::Click(rows[2] - 1)), [Out::OnAnnotation], "the reserved place");
    assert_eq!(update(&mut w, Msg::Click(rows[1])), [], "the text of line 1");
    assert_eq!(update(&mut Writer::default(), Msg::Click(0)), [], "no document");
}
