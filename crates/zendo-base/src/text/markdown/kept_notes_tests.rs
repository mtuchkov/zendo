//! The annotations of a document are rows of its blocks (DOC-19, DOC-21).
use super::{Annotation, Kept, Mark, Row};
use crate::text::ink::Ink;
use crate::text::markdown;
use proptest::prelude::ProptestConfig;
use proptest::test_runner::RngSeed;
use proptest::{collection, prelude, sample, strategy};
use std::collections::BTreeSet;
use std::iter;
use zendo_test_support::testing;

/// A code file of `n` lines, each a block (DOC-8), at a width where no line wraps.
fn code(n: usize) -> Kept {
    let mut k = Kept::code("rs");
    k.update(&lines(n, ""), 40, None);
    k
}

fn lines(n: usize, first: &str) -> Vec<(String, Mark)> {
    iter::once(first.to_string())
        .filter(|l| !l.is_empty())
        .chain((0..n).map(|i| format!("line {i}")))
        .map(|l| (l, Mark::None))
        .collect()
}

fn note(line: usize, texts: &[&str], click: u64) -> Annotation {
    Annotation::new(
        line,
        texts
            .iter()
            .map(|t| Row::whole(t, Ink::default()))
            .collect(),
        click,
    )
}

/// A new document of the text `src` at `width`, of the kind of `k`, with the annotations of `k`
/// put in at once: the oracle of the rows of `k` (D28-1, D28-2).
fn fresh(k: &Kept, src: &[(String, Mark)], width: usize) -> Kept {
    let mut f = if k.is_code() {
        Kept::code("rs")
    } else {
        Kept::new(true)
    };
    f.update(src, width, None);
    f.annotate(k.annotations().to_vec());
    f
}

/// The rows, the text, the totals and the row of each line of `k` are the ones of `fresh`.
fn same_as_fresh(k: &Kept, src: &[(String, Mark)], width: usize) -> Result<(), String> {
    let f = fresh(k, src, width);
    let (a, b) = (
        (k.rows(), k.text(), k.totals()),
        (f.rows(), f.text(), f.totals()),
    );
    if a == b {
        Ok(())
    } else {
        Err(format!("{a:?}\n!= {b:?}"))
    }
}

// DOC-19: the rows of an annotation are the first rows of the block of its line: the totals, the
// rows as text, the row of each source line and the views count them, and a click finds the
// annotation of its row.
#[test]
fn an_annotation_has_rows_of_its_block() {
    let mut k = code(10);
    let shifts = k.annotate(vec![
        note(4, &["by Ann", "2 days ago"], 7),
        note(1, &["by Bob"], 8),
    ]);
    assert_eq!(
        shifts,
        [(1, 1), (4, 2)],
        "the rows of before after which the rows move, and by how many"
    );
    assert_eq!(k.totals().0, 13);
    let text = k.text();
    assert_eq!(
        &text[..7],
        [
            "line 0",
            "by Bob",
            "line 1",
            "line 2",
            "line 3",
            "by Ann",
            "2 days ago"
        ]
    );
    assert_eq!(
        k.rows(),
        [0, 2, 3, 4, 7, 8, 9, 10, 11, 12],
        "the row of each source line goes over the annotations"
    );
    let marks: Vec<bool> = k.note_rows_in(0..k.block_count()).collect();
    assert_eq!(marks.iter().filter(|m| **m).count(), 3);
    assert!(marks[1] && marks[5] && marks[6] && !marks[7]);
    let v = k.view(4).expect("the block of line 4");
    assert_eq!((v.row, v.above, v.rows), (5, 2, 3));
    assert_eq!(
        v.row_texts(1..3).collect::<Vec<_>>(),
        ["2 days ago", "line 4"]
    );
    assert_eq!(k.annotation_at(6).map(|a| a.click), Some(Some(7)));
    assert_eq!(k.annotation_at(7), None, "a row of text");
    assert_eq!(k.place_of_row(7), Some((4, 0)));
    assert_eq!(k.row_of_place((4, 0)), Some(7));
    assert_eq!(
        k.row_of_place((4, -2)),
        Some(5),
        "a place above the line, on its annotation"
    );
    assert_eq!(
        k.row_of_line(4),
        7,
        "the row of a line is under its annotation (D28-10)"
    );
}

// DOC-19 (D28-14): the rows of one block with one search of its annotations are its rows as each
// column gives them.
#[test]
fn the_rows_of_a_block_are_the_rows_of_its_columns() {
    let mut k = Kept::new(true);
    k.update(&paragraphs(6), 8, None);
    k.annotate(vec![
        note(2, &["by Ann", "2 days ago"], 7),
        note(6, &["by Bob"], 8),
    ]);
    for i in 0..k.block_count() {
        let (text, code, note, rows, conts) = k.block_rows(i);
        let one = i..i + 1;
        assert_eq!(
            text.collect::<Vec<_>>(),
            k.text_rows_in(one.clone()).collect::<Vec<_>>(),
            "the text of block {i}"
        );
        assert_eq!(
            code.collect::<Vec<_>>(),
            k.code_rows_in(one.clone()).collect::<Vec<_>>(),
            "the code rows of block {i}"
        );
        assert_eq!(
            note.collect::<Vec<_>>(),
            k.note_rows_in(one.clone()).collect::<Vec<_>>(),
            "the annotation rows of block {i}"
        );
        assert_eq!(
            conts.collect::<Vec<_>>(),
            k.cont_rows_in(one.clone()).collect::<Vec<_>>(),
            "the continued rows of block {i} (PANES-70)"
        );
        assert_eq!(
            rows.collect::<Vec<_>>(),
            k.rows_in(one).collect::<Vec<_>>(),
            "the rows of the lines of block {i}"
        );
    }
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

// DOC-19, DOC-21 (D28-13): an answer while the annotations are hidden moves no row of write
// mode, and its rows come with read mode.
#[test]
fn an_answer_in_write_mode_moves_no_row() {
    let mut k = code(10);
    k.show_annotations(false);
    assert!(
        k.annotate(vec![note(4, &["by Ann", "2 days ago"], 7)])
            .is_empty(),
        "no row moves"
    );
    assert_eq!(
        (k.totals().0, k.rows()[5]),
        (10, 5),
        "the rows of the text only"
    );
    k.show_annotations(true);
    assert_eq!((k.totals().0, k.rows()[5]), (12, 7));
    assert_eq!(k.text()[4], "by Ann");
}

// DOC-20 (D28-13): a second ask with the places that an answer filled keeps their text, and an
// ask over an annotation that no place reserved keeps it as it is.
#[test]
fn an_ask_keeps_a_filled_place() {
    let mut k = code(10);
    k.reserve(&[(4, 2)]);
    k.annotate(vec![
        note(4, &["by Ann", "2 days ago"], 7),
        note(6, &["by Bob"], 8),
    ]);
    assert!(k.reserve(&[(4, 2), (6, 3)]).is_empty(), "no row moves");
    assert_eq!(
        &k.text()[4..10],
        [
            "by Ann",
            "2 days ago",
            "line 4",
            "line 5",
            "by Bob",
            "line 6"
        ]
    );
    assert_eq!(
        k.annotation_at(8).map(|a| a.click),
        Some(Some(8)),
        "the annotation keeps its message"
    );
}

// DOC-19, DOC-21: an annotation in a note is above the block of its line, and new content of the
// same size moves no row.
#[test]
fn an_annotation_of_a_note_is_above_its_block() {
    let mut k = Kept::new(true);
    k.update(
        &markdown::plain("# A\n\nfirst line\nsecond line\n\nnext\n"),
        40,
        None,
    );
    let before = k.rows();
    k.annotate(vec![note(3, &[""], 0)]);
    let reserved = k.rows();
    assert_eq!(
        reserved[2],
        before[2] + 1,
        "the paragraph moves under the annotation of its second line"
    );
    let shifts = k.annotate(vec![note(3, &["by Ann"], 1)]);
    assert!(shifts.is_empty(), "the same size moves no row");
    assert_eq!(k.rows(), reserved);
    assert!(k.text().contains(&"by Ann".to_string()));
    k.annotate(vec![note(2, &["by Bob"], 2), note(3, &["by Ann"], 1)]);
    let first = k.rows()[2] - 2;
    let clicks: Vec<Option<u64>> = (first..first + 3)
        .map(|row| k.annotation_at(row).and_then(|a| a.click))
        .collect();
    assert_eq!(
        clicks,
        [Some(2), Some(1), None],
        "two annotations of one block, in the order of their lines"
    );
}

// DOC-10, DOC-19: the walk of an edit counts the rows of the annotations up to its limit: it
// renders the blocks of the screen and the margin, not as many blocks as they have rows.
#[test]
fn an_edit_renders_up_to_the_rows_with_the_annotations() {
    let text: String = (0..200).map(|i| format!("paragraph {i}\n\n")).collect();
    let mut k = Kept::new(false);
    k.update(&markdown::plain(&text), 40, None);
    k.annotate((0..200).map(|i| note(2 * i, &["a"; 8], 0)).collect());
    let before = k.renders();
    // A fence that opens on the first line changes the state of each block after it.
    k.update(&markdown::plain(&format!("```\n{text}")), 40, Some(40));
    let rendered = k.renders() - before;
    assert!(
        rendered <= 8,
        "the blocks of 40 rows, ten rows each with their blank line: {rendered}"
    );
}

// DOC-2, DOC-19 (D28-1, D28-6): a delete of the line of an annotation takes the annotation away
// with the line: the rows of the lines after it are the rows of a new document of the text, in a
// code file and in a note; an annotation of the last line goes with it too.
#[test]
fn a_delete_of_an_annotated_line_takes_its_annotation_away() {
    let mut k = code(10);
    k.annotate(vec![note(4, &["by Ann"], 7), note(9, &["by Bob"], 8)]);
    let mut src = lines(10, "");
    src.remove(4);
    k.update(&src, 40, None);
    assert_eq!(
        k.rows(),
        [0, 1, 2, 3, 4, 5, 6, 7, 9],
        "only the annotation of the last line stays"
    );
    assert_eq!(same_as_fresh(&k, &src, 40), Ok(()));
    src.pop();
    k.update(&src, 40, None);
    assert!(
        k.annotations().is_empty(),
        "the annotation of the last line went with it"
    );
    let mut k = Kept::new(true);
    let note_src = |text: &str| markdown::plain(text);
    k.update(&note_src("a\n\nb\n\nc\n\nd\n"), 40, None);
    k.annotate(vec![note(2, &["by Ann"], 1)]);
    let src = note_src("a\n\nc\n\nd\n");
    k.update(&src, 40, None);
    assert_eq!(same_as_fresh(&k, &src, 40), Ok(()));
}

// DOC-19 (D28-1): an edit of the line of an annotation keeps the annotation on the line, and the
// rows after it are the rows of a new document.
#[test]
fn an_edit_of_an_annotated_line_keeps_its_annotation() {
    let mut k = code(10);
    k.annotate(vec![note(4, &["by Ann", "today"], 7)]);
    let mut src = lines(10, "");
    src[4].0 = "an edited line".into();
    k.update(&src, 40, None);
    assert_eq!(
        k.annotations().iter().map(|a| a.line).collect::<Vec<_>>(),
        [4]
    );
    assert_eq!(same_as_fresh(&k, &src, 40), Ok(()));
}

// DOC-19, DOC-21 (D28-6): an annotation that no place reserved takes the size of its latest
// content, and an answer with no rows for it takes it away.
#[test]
fn an_annotation_that_was_not_reserved_takes_the_size_of_its_content() {
    let mut k = code(10);
    k.annotate(vec![note(4, &["by Ann"], 7)]);
    let shifts = k.annotate(vec![note(4, &["by Ann", "and Bob"], 7)]);
    assert_eq!(
        shifts,
        [(5, 1)],
        "the old first text row of the block, under the old annotation, and the row it gained (D28-8)"
    );
    assert_eq!(&k.text()[4..7], ["by Ann", "and Bob", "line 4"]);
    let shifts = k.annotate(vec![note(4, &[], 7)]);
    assert_eq!(shifts, [(6, -2)]);
    assert!(
        k.annotations().is_empty(),
        "an answer with no rows takes it away"
    );
    assert_eq!(k.totals().0, 10);
}

// DOC-20, DOC-23 (D28-6, A2): a place that the structure reserved keeps its size: an answer fills
// as many rows as it has, also an answer with no rows; until an answer comes it gives no message.
#[test]
fn a_reserved_place_keeps_its_size() {
    let mut k = code(10);
    assert_eq!(
        k.reserve(&[(4, 2), (6, 0)]),
        [(4, 2)],
        "a place of no rows reserves nothing"
    );
    assert_eq!(
        k.annotation_at(4).map(|a| a.click),
        Some(None),
        "no message before the answer"
    );
    assert!(
        k.reserve(&[(4, 3)]).is_empty(),
        "a place that is there keeps its size"
    );
    assert!(
        k.annotate(vec![note(4, &["a", "b", "c"], 1)]).is_empty(),
        "the answer moves no row"
    );
    assert_eq!(&k.text()[4..7], ["a", "b", "line 4"]);
    assert_eq!(k.annotation_at(4).map(|a| a.click), Some(Some(1)));
    assert!(k.annotate(vec![note(4, &[], 2)]).is_empty());
    assert_eq!(
        (k.totals().0, k.text()[4].as_str()),
        (12, ""),
        "the place stays, empty"
    );
}

// DOC-19: an answer with two annotations of one line keeps the last one.
#[test]
fn an_answer_keeps_the_last_annotation_of_a_line() {
    let mut k = code(10);
    k.annotate(vec![
        note(4, &["one"], 1),
        note(4, &["two", "rows"], 2),
        note(40, &["after the end"], 3),
    ]);
    assert_eq!(
        k.annotations().len(),
        1,
        "one annotation for each line, none after the end"
    );
    assert_eq!(&k.text()[4..6], ["two", "rows"]);
}

/// The lines of `texts`, each a line of a code file.
fn text_lines(texts: &[&str]) -> Vec<(String, Mark)> {
    texts.iter().map(|t| (t.to_string(), Mark::None)).collect()
}

/// The text of the line under each annotation of `k` in the lines `src`, with its click.
fn noted_lines(k: &Kept, src: &[(String, Mark)]) -> Vec<(String, Option<u64>)> {
    k.annotations()
        .iter()
        .map(|n| (src[n.line].0.clone(), n.click))
        .collect()
}

// DOC-19 (D28-15): one update that changes two places, a line deleted at the top and a line
// inserted lower, moves each annotation between them with its line.
#[test]
fn an_update_with_two_changes_moves_the_annotations_between_them() {
    let mut k = Kept::code("rs");
    k.update(
        &text_lines(&["a", "b", "c", "d", "e", "f", "g", "h"]),
        40,
        None,
    );
    k.annotate(vec![note(2, &["on c"], 3), note(6, &["on g"], 7)]);
    let src = text_lines(&["b", "c", "d", "e", "X", "f", "g", "h"]);
    k.update(&src, 40, None);
    assert_eq!(
        noted_lines(&k, &src),
        [("c".to_string(), Some(3)), ("g".to_string(), Some(7))]
    );
    assert_eq!(same_as_fresh(&k, &src, 40), Ok(()));
}

// DOC-19 (D28-15): in the lines between two changes, a line that the old and the new lines have
// once takes its annotation along; a line that is there twice, as an empty line, and a changed
// line stay at their place among the lines between two such lines; one whose line went goes.
#[test]
fn only_a_line_that_is_there_once_takes_its_annotation_along() {
    let mut k = Kept::code("rs");
    k.update(&text_lines(&["a", "", "c", "", "e", "f", "g"]), 40, None);
    k.annotate(vec![
        note(1, &["on the first empty line"], 1),
        note(2, &["on c"], 2),
        note(4, &["on e"], 4),
        note(5, &["on f"], 5),
    ]);
    let src = text_lines(&["X", "a", "", "c", "", "Y", "g"]);
    k.update(&src, 40, None);
    let at: Vec<(usize, Option<u64>)> = k.annotations().iter().map(|n| (n.line, n.click)).collect();
    assert_eq!(
        at,
        [(2, Some(1)), (3, Some(2)), (5, Some(4))],
        "f went with its line; e is the changed line Y"
    );
    assert_eq!(same_as_fresh(&k, &src, 40), Ok(()));
}

// DOC-19 (D28-16): a line that moved over others takes its annotation along, out of the run of
// lines in order too, and the annotations stay sorted by their lines.
#[test]
fn the_lines_that_move_take_their_annotations() {
    let mut k = Kept::code("rs");
    k.update(&text_lines(&["a", "b", "c", "d", "e", "f"]), 40, None);
    k.annotate(vec![note(1, &["on b"], 1), note(3, &["on d"], 3)]);
    let src = text_lines(&["Z", "c", "d", "b", "e", "Y"]);
    k.update(&src, 40, None);
    assert_eq!(
        noted_lines(&k, &src),
        [("d".to_string(), Some(3)), ("b".to_string(), Some(1))]
    );
    assert_eq!(same_as_fresh(&k, &src, 40), Ok(()));
}

// DOC-19 (D28-16): a swap of two methods keeps each author row over its method.
#[test]
fn a_swap_keeps_each_annotation_over_its_line() {
    let mut k = Kept::code("rs");
    k.update(
        &text_lines(&["a", "fn b() {", "c", "d", "e", "fn f() {", "g"]),
        40,
        None,
    );
    k.annotate(vec![note(1, &["Ann"], 1), note(5, &["Bob"], 5)]);
    let src = text_lines(&["a", "fn f() {", "c", "d", "e", "fn b() {", "g"]);
    k.update(&src, 40, None);
    assert_eq!(
        noted_lines(&k, &src),
        [
            ("fn f() {".to_string(), Some(5)),
            ("fn b() {".to_string(), Some(1))
        ]
    );
}

// DOC-19 (D28-18): an editor names a change wider than the lines that changed: the new lines of
// the narrowed change are read from its start, also with two changed places.
#[test]
fn a_named_change_reads_its_new_lines_at_the_narrowed_start() {
    let mut k = Kept::code("rs");
    let old: Vec<String> = ["a", "b", "c", "d", "e", "f", "g", "h"]
        .map(String::from)
        .to_vec();
    k.update_lines(&old, None, 40, None);
    k.annotate(vec![note(3, &["on d"], 3), note(5, &["on f"], 5)]);
    let new: Vec<String> = ["a", "b", "c", "X", "d", "e", "f", "Y", "g", "h"]
        .map(String::from)
        .to_vec();
    k.update_lines(&new, Some((0, 0)), 40, None);
    let src: Vec<(String, Mark)> = new.iter().map(|l| (l.clone(), Mark::None)).collect();
    assert_eq!(
        noted_lines(&k, &src),
        [("d".to_string(), Some(3)), ("f".to_string(), Some(5))]
    );
}

/// A step of the property test of the rows of `Kept`.
#[derive(Clone, Debug)]
enum Edit {
    Delete(usize, usize),
    Insert(usize, usize, usize),
    Change(usize, usize),
    Annotate(usize, usize),
    Reserve(usize, usize),
}

/// A few kinds of lines, so that blocks of equal lines come often (D27-7).
const KINDS: [&str; 6] = ["", "", "a", "b", "fn main() {}", "- an item"];

fn edit() -> impl strategy::Strategy<Value = Edit> {
    use proptest::prelude::{Strategy, any, prop_oneof};
    prop_oneof![
        (any::<usize>(), 1usize..4).prop_map(|(i, n)| Edit::Delete(i, n)),
        (any::<usize>(), 1usize..4, 0..KINDS.len()).prop_map(|(i, n, l)| Edit::Insert(i, n, l)),
        (any::<usize>(), 0..KINDS.len()).prop_map(|(i, l)| Edit::Change(i, l)),
        (any::<usize>(), 0usize..4).prop_map(|(i, n)| Edit::Annotate(i, n)),
        (any::<usize>(), 0usize..3).prop_map(|(i, n)| Edit::Reserve(i, n)),
    ]
}

/// The text `src` and the annotations of `k` after the step `e`; true for a change of the text.
fn step(k: &mut Kept, src: &mut Vec<(String, Mark)>, e: &Edit) -> bool {
    let at = |i: usize, n: usize| i % n.max(1);
    let line = |l: usize| (KINDS[l].to_string(), Mark::None);
    match *e {
        Edit::Delete(i, n) => {
            let i = at(i, src.len());
            src.drain(i..(i + n).min(src.len()));
        }
        Edit::Insert(i, n, l) => {
            let i = at(i, src.len() + 1);
            src.splice(i..i, iter::repeat_n(line(l), n));
        }
        Edit::Change(i, l) if !src.is_empty() => {
            let i = at(i, src.len());
            src[i] = line(l);
        }
        Edit::Annotate(i, n) => {
            let texts: Vec<String> = (0..n).map(|r| format!("note {r}")).collect();
            k.annotate(vec![note(
                at(i, src.len()),
                &texts.iter().map(String::as_str).collect::<Vec<_>>(),
                1,
            )]);
            return false;
        }
        Edit::Reserve(i, n) => {
            k.reserve(&[(at(i, src.len()), n)]);
            return false;
        }
        Edit::Change(..) => {}
    }
    true
}

proptest::proptest! {
    #![proptest_config(ProptestConfig {
        cases: 400,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(testing::proptest_seed()),
        ..ProptestConfig::default()
    })]

    // DOC-2, DOC-19, DOC-20 (D28-1, D28-2): after each delete, insert and edit of lines and each
    // annotation, the rows of a document are the rows of a new document of its text with its
    // annotations, in a note and in a code file.
    #[test]
    fn the_rows_with_annotations_are_the_rows_of_a_new_document(
        first in collection::vec(0..KINDS.len(), 0..40),
        edits in collection::vec(edit(), 1..10),
        is_code in prelude::any::<bool>(),
        width in 8usize..40,
    ) {
        let mut src: Vec<(String, Mark)> = first.iter().map(|&l| (KINDS[l].to_string(), Mark::None)).collect();
        let mut k = if is_code { Kept::code("rs") } else { Kept::new(true) };
        k.update(&src, width, None);
        for e in &edits {
            if step(&mut k, &mut src, e) {
                k.update(&src, width, None);
            }
            proptest::prop_assert_eq!(same_as_fresh(&k, &src, width), Ok(()), "after {:?}", e);
        }
    }
}

/// A note of `n` paragraphs of one line, each a block with the blank line after it.
fn paragraphs(n: usize) -> Vec<(String, Mark)> {
    markdown::plain(
        &(0..n)
            .map(|i| format!("paragraph {i}\n\n"))
            .collect::<String>(),
    )
}

// DOC-19, DOC-25 (D28-2): the render of a window after a new width counts the rows of the
// annotations: it wraps again the blocks of the window, not as many blocks as they have rows.
#[test]
fn a_window_renders_up_to_the_rows_with_the_annotations() {
    let src = paragraphs(200);
    let mut k = Kept::new(false);
    k.update(&src, 40, None);
    k.annotate((0..200).map(|i| note(2 * i, &["a"; 8], 0)).collect());
    k.update(&src, 30, Some(0));
    let before = k.renders();
    k.extend(0..40);
    let rendered = k.renders() - before;
    assert!(k.current_in(0..40), "the window is current");
    assert!(
        rendered <= 6,
        "the blocks of 40 rows, ten rows each with their blank line: {rendered}"
    );
}

// DOC-19, DOC-25, D16-8 (D28-2): the skim of the blocks above a window counts the rows of their
// annotations: the whole window is current after it, also under an annotation of many rows just
// above it.
#[test]
fn a_skim_above_a_window_counts_the_rows_of_the_annotations() {
    let src = paragraphs(400);
    let mut k = Kept::new(false);
    k.update(&src, 40, Some(0));
    k.annotate(vec![note(398, &["a"; 30], 0)]);
    let top = k
        .start_of(k.block_of_line(400).expect("the block of line 400"))
        .1;
    k.extend(top..top + 40);
    let top = k
        .start_of(k.block_of_line(400).expect("the block of line 400"))
        .1;
    assert!(k.current_in(top..top + 40), "the whole window is current");
}

/// A change of one place of the text in the property test of the lines of the annotations: the
/// lines `at..at + gone` go, and `new` new lines come there; or lines move (D28-16).
#[derive(Clone, Debug)]
enum Place {
    Splice {
        at: usize,
        gone: usize,
        new: usize,
    },
    /// The lines `at..at + len` move to the place `to` of the lines without them.
    Move {
        at: usize,
        len: usize,
        to: usize,
    },
    Swap(usize, usize),
    Reverse {
        at: usize,
        len: usize,
    },
}

fn place() -> impl strategy::Strategy<Value = Place> {
    use proptest::prelude::{Strategy, any, prop_oneof};
    prop_oneof![
        (any::<usize>(), 0usize..3, 0usize..3).prop_map(|(at, gone, new)| Place::Splice {
            at,
            gone,
            new
        }),
        (any::<usize>(), 1usize..4, any::<usize>()).prop_map(|(at, len, to)| Place::Move {
            at,
            len,
            to
        }),
        (any::<usize>(), any::<usize>()).prop_map(|(a, b)| Place::Swap(a, b)),
        (any::<usize>(), 2usize..5).prop_map(|(at, len)| Place::Reverse { at, len }),
    ]
}

/// The lines `src` after the change `p`; `fresh` counts the new lines.
fn change_at(src: &mut Vec<(String, Mark)>, p: &Place, fresh: &mut usize) {
    let n = src.len();
    match *p {
        Place::Splice { at, gone, new } => {
            let at = at % (n + 1);
            src.splice(
                at..(at + gone).min(n),
                (0..new).map(|_| {
                    *fresh += 1;
                    (format!("new {fresh}"), Mark::None)
                }),
            );
        }
        Place::Move { at, len, to } if n > 0 => {
            let at = at % n;
            let moved: Vec<_> = src.drain(at..(at + len).min(n)).collect();
            let to = to % (src.len() + 1);
            src.splice(to..to, moved);
        }
        Place::Swap(a, b) if n > 0 => src.swap(a % n, b % n),
        Place::Reverse { at, len } if n > 0 => {
            let at = at % n;
            src[at..(at + len).min(n)].reverse();
        }
        _ => {}
    }
}

proptest::proptest! {
    #![proptest_config(ProptestConfig {
        cases: 400,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(testing::proptest_seed()),
        ..ProptestConfig::default()
    })]

    // DOC-19 (D28-15, D28-16): one update that changes the text in several places, with moves,
    // swaps and reversed blocks, keeps each annotation of a line that stays on that line, and puts
    // no annotation over a line that stays from another line; the rows are the rows of a new
    // document.
    #[test]
    fn the_annotations_stay_with_their_lines_through_changes_in_several_places(
        count in 4usize..40,
        noted in collection::vec(prelude::any::<sample::Index>(), 1..8),
        places in collection::vec(place(), 2..6),
    ) {
        let mut src: Vec<(String, Mark)> = (0..count).map(|i| (format!("line {i}"), Mark::None)).collect();
        let mut k = Kept::code("rs");
        k.update(&src, 40, None);
        k.annotate(noted.iter().map(|i| i.index(count)).collect::<BTreeSet<_>>().into_iter().map(|l| note(l, &["by"], l as u64)).collect());
        let mut fresh_line = 0;
        places.iter().for_each(|p| change_at(&mut src, p, &mut fresh_line));
        k.update(&src, 40, None);
        let old_line = |text: &str| text.strip_prefix("line ").and_then(|n| n.parse::<u64>().ok());
        for (text, click) in noted_lines(&k, &src) {
            if let Some(line) = old_line(&text) {
                proptest::prop_assert_eq!(Some(line), click, "an annotation over the line {}", text);
            }
        }
        for (i, (text, _)) in src.iter().enumerate() {
            let was = old_line(text).filter(|l| noted.iter().any(|n| n.index(count) as u64 == *l));
            let has = k.annotations().iter().find(|n| n.line == i).and_then(|n| n.click);
            proptest::prop_assert!(was.is_none() || has == was, "the annotation of {} went", text);
        }
        proptest::prop_assert_eq!(same_as_fresh(&k, &src, 40), Ok(()));
    }
}
