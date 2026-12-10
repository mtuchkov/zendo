//! The delta and the visit without an app (COMP-4).
use super::*;

// COMP-4, ADR 0008, TICKET-4: the pane opens; the text in git HEAD is asked once for a document;
// a visit that ends gives what it counted.
#[test]
fn the_delta_and_the_visit_change_by_their_messages() {
    let mut w = Work::default();
    assert!(matches!(&w.update(Msg::Toggle)[..], [Out::Open(true)]));
    assert!(matches!(&w.update(Msg::AskHead("a.md".into()))[..], [Out::Head { rel, .. }] if rel == "a.md"));
    assert!(w.update(Msg::AskHead("a.md".into())).is_empty(), "asked once");
    w.update(Msg::StartVisit(Some("a.md".into())));
    w.update(Msg::Edited);
    assert!(matches!(&w.update(Msg::EndVisit)[..], [Out::Ended(v)] if v.edited));
    assert!(w.update(Msg::EndVisit).is_empty());
    w.update(Msg::Close);
    assert!(!w.delta_open());
}

// VIEW-4 (S81-121): the model lays the rows of a recap once for its text and width, and keeps the
// last ones: the head of a note takes them, and the view renders none.
#[test]
fn the_model_lays_the_rows_of_a_recap() {
    let mut w = Work::default();
    assert!(w.recap_rows("- one", 40).is_none());
    w.update(Msg::LayRecap { text: "- one".into(), width: 40 });
    let rows = w.recap_rows("- one", 40).expect("the rows are laid").len();
    assert!(rows > 0 && w.recap_rows("- one", 30).is_none(), "another width has its own rows");
    (0..super::super::RECAPS).for_each(|i| drop(w.update(Msg::LayRecap { text: format!("- {i}"), width: 40 })));
    assert!(w.recap_rows("- one", 40).is_none(), "the oldest goes");
    assert!(w.recap_rows(&format!("- {}", super::super::RECAPS - 1), 40).is_some());
}

// ASYNC-4, VIEW-4 (B4C-13): the lay of a recap in `update` highlights no line of its fences: its code
// shows plain.
#[test]
fn the_lay_of_a_recap_highlights_no_line() {
    let mut w = Work::default();
    let code: String = (0..200).map(|i| format!("let x{i} = \"s\"; // n\n")).collect();
    let text = format!("- the recap\n\n```rust\n{code}```\n");
    let parsed = crate::text::highlight::parsed();
    w.update(Msg::LayRecap { text: text.clone(), width: 60 });
    assert_eq!(crate::text::highlight::parsed(), parsed, "the lay highlights no line");
    assert!(w.recap_rows(&text, 60).is_some_and(|rows| rows.len() > 200), "the rows are laid");
}
