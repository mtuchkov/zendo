//! The chat input without an app (COMP-4).
use super::{Composer, Msg, Out};
use crate::core::shared::agent::Attachment;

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

// CLAUDE-38, CLAUDE-47, COMP-8: the name of a pasted image labels the chip of that image in the
// input: the input finds its chip itself; the name of another image changes nothing.
#[test]
fn the_name_of_an_image_labels_its_chip() {
    let mut c = Composer::default();
    c.update(Msg::AddChip {
        base: "Image".into(),
        context: None,
        attach: Some(Attachment::Image("/a.png".into())),
        at_end: true,
    });
    c.update(Msg::LabelImage {
        path: "/b.png".into(),
        name: "dog".into(),
    });
    assert!(!c.input().text().contains("dog"), "another image");
    c.update(Msg::LabelImage {
        path: "/a.png".into(),
        name: "car".into(),
    });
    let labels: Vec<String> = c.chips().iter().map(|ch| ch.label.clone()).collect();
    assert!(
        labels.iter().any(|l| l.contains("Image: car")),
        "{labels:?}"
    );
    assert!(c.input().text().contains("Image: car"));
}
