//! The document of the read view in the model (DOC-2, DOC-7).
use super::*;

fn change(path: &str, text: &str, width: usize) -> Change {
    Change { key: 0, path: path.into(), src: crate::text::markdown::plain(text), width, head: vec!["A".into(), String::new()], limit: None }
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

// NOTE-31, DOC-2: the geometry has the start of each row in the source: none on the head, then
// the starts of write mode with no source line.
#[test]
fn the_geometry_has_the_start_of_each_row() {
    let text = "# A\n\n- an item that wraps at the width\n\n> a quote\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
    let doc = Document::update(None, change("/r/docs/notes/2026-11-20-a.md", text, 20));
    let g = doc.geometry();
    assert_eq!(g.starts.len(), g.text.len());
    assert!(g.starts[..g.head].iter().all(Option::is_none), "the head has no source");
    let live = crate::text::markdown::render_live(&crate::text::markdown::plain(text), 20, &crate::core::ui::theme::THEMES[0], None);
    assert_eq!(&g.starts[g.head..], &live.starts[..]);
}
