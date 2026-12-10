//! The read view without an app (COMP-4).
use super::*;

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
