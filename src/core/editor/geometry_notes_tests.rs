//! The annotations of the document of the read view (DOC-20, DOC-24).
use super::super::{Change, Document};
use super::*;
use crate::text::ink::Ink;

fn read(text: &str, key: u64) -> Change {
    let src = text.lines().map(|l| (l.to_string(), crate::text::markdown::Mark::None)).collect();
    Change { key, path: "/r/src/a.rs".into(), src, width: 40, head: vec![], limit: None, live: None }
}

fn answer(d: &Document, of: &[(usize, &[&str])]) -> Annotated {
    let (ticket, version) = d.annotations_asked().expect("an ask");
    let annotations = of.iter().map(|(line, texts)| Annotation { line: *line, rows: texts.iter().map(|t| Row::whole(t, Ink::default())).collect(), click: 0 }).collect();
    Annotated { path: d.path().to_path_buf(), ticket, version, annotations }
}

// DOC-20: the structure gives the size of a reserved annotation: the answer fills its rows, as
// many as it has, and an annotation of a place with no reserved rows comes with its rows.
#[test]
fn a_reserved_annotation_keeps_its_size() {
    let mut d = Document::update(None, read("a\nb\nc\nd\n", 1));
    d.ask_annotations(&[(1, 1), (2, 2)]);
    let rows = d.geometry().rows.clone();
    assert_eq!(rows, [0, 2, 5, 6], "the reserved rows are there at once");
    let moved = d.annotated(answer(&d, &[(1, &["one", "two"]), (2, &["three"]), (3, &["four", "five"])])).expect("the answer of the ask");
    assert_eq!(moved.shifts, [(6, 2)], "only the place with no reserved rows moves the rows");
    let g = d.geometry();
    assert_eq!(&g.rows[..3], &rows[..3], "the reserved places keep their rows");
    assert_eq!(&g.text[1..6], ["one", "b", "three", "", "c"], "the answer fills them, as many rows as they have");
    assert_eq!(&g.text[6..8], ["four", "five"]);
}

// DOC-24: an answer applies once, to the latest ask, for the text of its version.
#[test]
fn an_answer_applies_once() {
    let mut d = Document::update(None, read("a\nb\n", 1));
    d.ask_annotations(&[]);
    let first = answer(&d, &[(1, &["one"])]);
    assert!(d.annotated(first.clone()).is_some(), "the answer of the latest ask");
    assert!(d.annotated(first).is_none(), "the same answer again");
    assert!(d.annotations_asked().is_none(), "no ask waits");
}
