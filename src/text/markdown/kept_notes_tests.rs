//! The annotations of a document are rows of its blocks (DOC-19, DOC-21).
use super::*;
use crate::text::ink::Ink;

/// A code file of `n` lines, each a block (DOC-8), at a width where no line wraps.
fn code(n: usize) -> Kept {
    let mut k = Kept::code("rs");
    k.update(&lines(n, ""), 40, None);
    k
}

fn lines(n: usize, first: &str) -> Vec<(String, Mark)> {
    std::iter::once(first.to_string()).filter(|l| !l.is_empty()).chain((0..n).map(|i| format!("line {i}"))).map(|l| (l, Mark::None)).collect()
}

fn note(line: usize, texts: &[&str], click: u64) -> Annotation {
    Annotation { line, rows: texts.iter().map(|t| Row::whole(t, Ink::default())).collect(), click }
}

// DOC-19: the rows of an annotation are the first rows of the block of its line: the totals, the
// rows as text, the row of each source line and the views count them, and a click finds the
// annotation of its row.
#[test]
fn an_annotation_has_rows_of_its_block() {
    let mut k = code(10);
    let shifts = k.annotate(vec![note(4, &["by Ann", "2 days ago"], 7), note(1, &["by Bob"], 8)]);
    assert_eq!(shifts, [(1, 1), (4, 2)], "the rows of before after which the rows move, and by how many");
    assert_eq!(k.totals().0, 13);
    let text = k.text();
    assert_eq!(&text[..7], ["line 0", "by Bob", "line 1", "line 2", "line 3", "by Ann", "2 days ago"]);
    assert_eq!(k.rows(), [0, 2, 3, 4, 7, 8, 9, 10, 11, 12], "the row of each source line goes over the annotations");
    let marks: Vec<bool> = k.note_rows_in(0..k.block_count()).collect();
    assert_eq!(marks.iter().filter(|m| **m).count(), 3);
    assert!(marks[1] && marks[5] && marks[6] && !marks[7]);
    let v = k.view(4).expect("the block of line 4");
    assert_eq!((v.row, v.above, v.rows), (5, 2, 3));
    assert_eq!(v.row_texts(1..3).collect::<Vec<_>>(), ["2 days ago", "line 4"]);
    assert_eq!(k.annotation_at(6).map(|a| a.click), Some(7));
    assert_eq!(k.annotation_at(7), None, "a row of text");
    assert_eq!(k.place_of_row(7), Some((4, 0)));
    assert_eq!(k.row_of_place((4, 0)), Some(7));
    assert_eq!(k.row_of_place((4, -2)), Some(5), "a place above the line, on its annotation");
}

// DOC-19: an edit moves the annotations with their lines, and counts as a new version of the text;
// a text with the same lines is no new version.
#[test]
fn an_annotation_moves_with_its_line() {
    let mut k = code(10);
    k.annotate(vec![note(4, &["by Ann"], 7)]);
    let version = k.edits();
    k.update(&lines(10, "// a new first line"), 40, None);
    assert_eq!(k.annotations()[0].line, 5, "the line moved down");
    assert_eq!(k.text()[5], "by Ann", "the annotation over its line");
    assert_eq!(k.edits(), version + 1);
    k.update(&lines(10, "// a new first line"), 30, None);
    assert_eq!(k.edits(), version + 1, "a new width is the same text");
}

// DOC-19: a document of write mode hides its annotations, and read mode shows them again.
#[test]
fn write_mode_hides_the_annotations() {
    let mut k = code(10);
    k.annotate(vec![note(4, &["by Ann"], 7)]);
    k.show_annotations(false);
    assert_eq!((k.totals().0, k.text()[4].as_str()), (10, "line 4"));
    k.show_annotations(true);
    assert_eq!((k.totals().0, k.text()[4].as_str()), (11, "by Ann"));
}

// DOC-19, DOC-21: an annotation in a note is above the block of its line, and new content of the
// same size moves no row.
#[test]
fn an_annotation_of_a_note_is_above_its_block() {
    let mut k = Kept::new(true);
    k.update(&crate::text::markdown::plain("# A\n\nfirst line\nsecond line\n\nnext\n"), 40, None);
    let before = k.rows();
    k.annotate(vec![note(3, &[""], 0)]);
    let reserved = k.rows();
    assert_eq!(reserved[2], before[2] + 1, "the paragraph moves under the annotation of its second line");
    let shifts = k.annotate(vec![note(3, &["by Ann"], 1)]);
    assert!(shifts.is_empty(), "the same size moves no row");
    assert_eq!(k.rows(), reserved);
    assert!(k.text().contains(&"by Ann".to_string()));
    k.annotate(vec![note(2, &["by Bob"], 2), note(3, &["by Ann"], 1)]);
    let first = k.rows()[2] - 2;
    let clicks: Vec<Option<u64>> = (first..first + 3).map(|row| k.annotation_at(row).map(|a| a.click)).collect();
    assert_eq!(clicks, [Some(2), Some(1), None], "two annotations of one block, in the order of their lines");
}

// DOC-10, DOC-19: the walk of an edit counts the rows of the annotations up to its limit: it
// renders the blocks of the screen and the margin, not as many blocks as they have rows.
#[test]
fn an_edit_renders_up_to_the_rows_with_the_annotations() {
    let text: String = (0..200).map(|i| format!("paragraph {i}\n\n")).collect();
    let mut k = Kept::new(false);
    k.update(&crate::text::markdown::plain(&text), 40, None);
    k.annotate((0..200).map(|i| note(2 * i, &["a"; 8], 0)).collect());
    let before = k.renders();
    // A fence that opens on the first line changes the state of each block after it.
    k.update(&crate::text::markdown::plain(&format!("```\n{text}")), 40, Some(40));
    let rendered = k.renders() - before;
    assert!(rendered <= 8, "the blocks of 40 rows, ten rows each with their blank line: {rendered}");
}
