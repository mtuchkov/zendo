//! The chat input without an app (COMP-4).
use super::{Composer, Msg, Out};

// COMP-4, HANDOFF-11: a chip gets its label; the context goes with the next
// question, once; the queue goes back before the text; the text leaves the input.
#[test]
fn the_chat_input_changes_by_its_messages() {
    let mut c = Composer::default();
    let label = c.update(Msg::AddChip {
        base: "a.md".into(),
        context: Some("ctx".into()),
        attach: None,
        at_end: true,
    });
    assert!(
        matches!(&label[..], [Out::Label(l)] if l.contains("a.md")),
        "{label:?}"
    );
    c.update(Msg::Context("about this".into()));
    assert!(
        matches!(&c.update(Msg::TakeContext)[..], [Out::Context(Some(t))] if t == "about this")
    );
    assert!(
        matches!(&c.update(Msg::TakeContext)[..], [Out::Context(None)]),
        "once"
    );
    c.update(Msg::TypeStr("now".into()));
    c.update(Msg::PutBack("first".into()));
    assert!(
        c.input().text().starts_with("first"),
        "{}",
        c.input().text()
    );
    c.update(Msg::Clear);
    assert!(c.input().is_empty() && c.chips().is_empty());
}
