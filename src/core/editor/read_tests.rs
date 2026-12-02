//! The read view without an app (COMP-4).
use super::*;

fn rows(lines: &[&str]) -> Rc<Geometry> {
    Rc::new(crate::core::editor::Geometry { text: lines.iter().map(|l| l.to_string()).collect(), ..Default::default() })
}

// COMP-4, NOTE-17: the read cursor moves by rows, chars and words in the rows of the view; a move by
// words tells how far it went; a selection starts at the cursor and goes.
#[test]
fn the_read_view_moves_by_its_messages() {
    let (mut w, r) = (Writer::default(), rows(&["one two", "three"]));
    update(&mut w, Msg::MoveRows { rows: r.clone(), by: 1 });
    assert_eq!(w.view().cursor().0, 1);
    update(&mut w, Msg::Place { row: 0, col: 0 });
    update(&mut w, Msg::Select);
    update(&mut w, Msg::MoveCol { rows: r.clone(), right: true });
    assert_eq!((w.view().cursor(), w.view().anchor()), ((0, 1), Some((0, 0))));
    let out = update(&mut w, Msg::MoveWord { rows: r, right: true });
    assert!(matches!(out[..], [Out::Steps(n)] if n == 3), "the chars to the next word count: {out:?}");
    update(&mut w, Msg::Unselect);
    assert_eq!(w.view().anchor(), None);
}
