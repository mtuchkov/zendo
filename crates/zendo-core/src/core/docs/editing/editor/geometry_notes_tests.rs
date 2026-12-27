//! The annotations of the document of the read view (DOC-19, DOC-20).
use super::super::{Change, Document};
use super::Annotation;
use crate::text::ink::{Ink, Row};
use crate::text::markdown;

fn read(text: &str, key: u64) -> Change {
    let src = text
        .lines()
        .map(|l| (l.to_string(), markdown::Mark::None))
        .collect();
    Change {
        key,
        path: "/r/src/a.rs".into(),
        src,
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    }
}

fn annotations(of: &[(usize, &[&str])]) -> Vec<Annotation> {
    of.iter()
        .map(|(line, texts)| {
            Annotation::new(
                *line,
                texts
                    .iter()
                    .map(|t| Row::whole(t, Ink::default()))
                    .collect(),
                0,
            )
        })
        .collect()
}

// DOC-20: the structure gives the size of a reserved annotation: the answer fills its rows, as
// many as it has, and an annotation of a place with no reserved rows comes with its rows.
#[test]
fn a_reserved_annotation_keeps_its_size() {
    let mut d = Document::update(None, read("a\nb\nc\nd\n", 1));
    d.reserve(&[(1, 1), (2, 2)]);
    let rows = d.geometry().rows.clone();
    assert_eq!(rows, [0, 2, 5, 6], "the reserved rows are there at once");
    let moved = d.annotate(annotations(&[
        (1, &["one", "two"]),
        (2, &["three"]),
        (3, &["four", "five"]),
    ]));
    assert_eq!(
        moved.shifts,
        [(6, 2)],
        "only the place with no reserved rows moves the rows"
    );
    let g = d.geometry();
    assert_eq!(
        &g.rows[..3],
        &rows[..3],
        "the reserved places keep their rows"
    );
    assert_eq!(
        &g.text.to_vec()[1..6],
        ["one", "b", "three", "", "c"],
        "the answer fills them, as many rows as they have"
    );
    assert_eq!(&g.text.to_vec()[6..8], ["four", "five"]);
}

// DOC-19: an answer that changes nothing makes no new rows.
#[test]
fn an_answer_that_changes_nothing_makes_no_rows() {
    let mut d = Document::update(None, read("a\nb\n", 1));
    let made = d.geometries();
    let moved = d.reserve(&[]);
    assert!(moved.shifts.is_empty() && moved.keys.is_none());
    assert_eq!(d.geometries(), made);
}
