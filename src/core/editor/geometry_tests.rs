//! The document of the read view in the model (DOC-2, DOC-7).
use super::*;

fn change(path: &str, text: &str, width: usize) -> Change {
    Change { key: 0, path: path.into(), src: crate::text::markdown::plain(text), width, head: vec!["A".into(), String::new()] }
}

const DOC: &str = "# A\n\nThe first paragraph.\n\nThe second paragraph.\n\nThe last paragraph.\n";

// DOC-7: a new text of the same document renders again only the block that changed; another
// document starts with no blocks.
#[test]
fn the_document_keeps_its_blocks_across_changes() {
    let path = "/r/docs/notes/2026-11-20-a.md";
    let first = Document::update(None, change(path, DOC, 40));
    let before = first.renders();
    let edited = Document::update(Some(first), change(path, &DOC.replace("second", "other"), 40));
    assert_eq!(edited.renders() - before, 1, "only the changed block");
    assert!(edited.geometry().text.iter().any(|row| row.contains("other paragraph")));
    assert_eq!(&edited.geometry().text[..2], ["A", ""], "the head rows come first");
    let other = Document::update(Some(edited), change("/r/docs/notes/2026-11-20-b.md", DOC, 40));
    assert_eq!(other.renders(), crate::text::markdown::blocks(&crate::text::markdown::plain(DOC)).len(), "another document renders each block");
}
