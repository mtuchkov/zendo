//! The document of the read view in the model (DOC-2, DOC-7).
use super::{Change, Document};
use crate::core::shared::theme;
use crate::text::markdown;
use std::rc::Rc;

fn change(path: &str, text: &str, width: usize) -> Change {
    Change {
        key: 0,
        path: path.into(),
        src: markdown::plain(text),
        body: None,
        width,
        head: vec!["A".into(), String::new()],
        limit: None,
        live: None,
    }
}

const DOC: &str = "# A\n\nThe first paragraph.\n\nThe second paragraph.\n\nThe last paragraph.\n";

// DOC-7: a new text of the same document renders again only the block that changed; another
// document starts with no blocks.
#[test]
fn the_document_keeps_its_blocks_across_changes() {
    let path = "/r/docs/notes/2026-11-20-a.md";
    let first = Document::update(None, change(path, DOC, 40));
    let before = first.renders();
    let edited = Document::update(
        Some(first),
        change(path, &DOC.replace("second", "other"), 40),
    );
    assert_eq!(edited.renders() - before, 1, "only the changed block");
    assert!(
        edited
            .geometry()
            .text
            .iter()
            .any(|row| row.contains("other paragraph"))
    );
    assert_eq!(
        &edited.geometry().text.to_vec()[..2],
        ["A", ""],
        "the head rows come first"
    );
    let other = Document::update(
        Some(edited),
        change("/r/docs/notes/2026-11-20-b.md", DOC, 40),
    );
    assert_eq!(
        other.renders(),
        markdown::blocks(&markdown::plain(DOC)).len(),
        "another document renders each block"
    );
}

// DOC-2, DOC-7: a change of read mode keeps the blocks and the key, and makes the geometry, which
// each reader takes: the rows of the head and of the blocks.
#[test]
fn the_geometry_is_made_by_a_change() {
    let path = "/r/docs/notes/2026-11-20-a.md";
    let first = Document::update(
        None,
        Change {
            key: 7,
            ..change(path, DOC, 40)
        },
    );
    assert_eq!(
        (first.key(), first.geometries()),
        (7, 1),
        "the key and the geometry"
    );
    let edited = Document::update(
        Some(first),
        Change {
            key: 8,
            ..change(path, &DOC.replace("second", "other"), 40)
        },
    );
    assert_eq!(
        (edited.key(), edited.geometries()),
        (8, 2),
        "a second change makes one more"
    );
    let g = Rc::clone(edited.geometry());
    assert!(
        Rc::ptr_eq(&g, edited.geometry()),
        "each reader takes the same"
    );
    let kept = edited.kept();
    let text: Vec<String> = ["A".to_string(), String::new()]
        .into_iter()
        .chain(kept.text())
        .collect();
    let rows: Vec<usize> = kept.rows().iter().map(|r| r + 2).collect();
    assert_eq!(
        (g.key, g.head, &g.text.to_vec(), &g.rows),
        (8, 2, &text, &rows)
    );
    assert_eq!(g.code.len(), text.len());
}

// DOC-2, DOC-10: the document gives the number of its head rows with no geometry made, so a view
// that reads the blocks puts their body rows under the head; it is the head of the geometry.
#[test]
fn the_head_rows_come_with_no_geometry() {
    let path = "/r/docs/notes/2026-11-20-a.md";
    let three = vec!["A".into(), "a date".into(), String::new()];
    let doc = Document::update(
        None,
        Change {
            head: three,
            ..change(path, DOC, 40)
        },
    );
    assert_eq!(doc.head_rows(), 3, "the head");
    assert_eq!(doc.geometry().head, doc.head_rows());
    let opened = Document::of(path.into(), markdown::Kept::new(true));
    assert_eq!(
        opened.head_rows(),
        opened.geometry().head,
        "the document of an open"
    );
}

// NOTE-31, DOC-2: the blocks of the document have the start of each row in the source: the
// starts of write mode with no source line.
#[test]
fn the_blocks_have_the_start_of_each_row() {
    let text = "# A\n\n- an item that wraps at the width\n\n> a quote\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
    let doc = Document::update(None, change("/r/docs/notes/2026-11-20-a.md", text, 20));
    let starts = doc.kept().starts();
    assert_eq!(starts.len() + doc.head_rows(), doc.geometry().text.len());
    let live = markdown::render_live(&markdown::plain(text), 20, &theme::THEMES[0], None);
    assert_eq!(starts, live.starts);
}

// DOC-25, BUDGET-1 (D22-3): a render of a window far down under the same key takes the rows that
// stay the same from the geometry of before, at its start and at its end, with no copy of them
// when no reader holds it; the rows are the ones of the blocks.
#[test]
fn a_window_render_keeps_the_rows_of_the_geometry_before() {
    let path = "/r/docs/notes/2026-11-20-a.md";
    let text: String = (0..400)
        .map(|i| format!("paragraph {i} with words that wrap over the rows of a column\n\n"))
        .collect();
    let fenced = text.replacen("paragraph 3 ", "```\n\nparagraph 3 ", 1);
    let first = Document::update(None, change(path, &text, 30));
    let fenced = Document::update(
        Some(first),
        Change {
            limit: Some(0..60),
            ..change(path, &fenced, 30)
        },
    );
    let rows = fenced.geometry().text.len();
    let ptr = |d: &Document, row: usize| d.geometry().text[row].as_ptr();
    let (top, last) = (ptr(&fenced, 5), ptr(&fenced, rows - 1));
    let far = Document::update(
        Some(fenced),
        Change {
            limit: Some(400..460),
            src: Vec::new(),
            ..change(path, "", 30)
        },
    );
    let g = far.geometry();
    assert_eq!(
        g.text,
        ["A".to_string(), String::new()]
            .into_iter()
            .chain(far.kept().text())
            .collect::<Vec<_>>(),
        "the rows of the blocks"
    );
    assert_eq!(
        (g.text[5].as_ptr(), g.text[g.text.len() - 1].as_ptr()),
        (top, last),
        "the rows of before that stay, with no copy"
    );
}
