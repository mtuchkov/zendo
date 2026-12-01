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
