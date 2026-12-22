use std::borrow::Cow;

use proptest::prelude::{ProptestConfig, prop, prop_assert, prop_assert_eq, proptest};

use super::{Edits, Line, Range, Windows};
use crate::text::windows::{Kind, LineIndex, Read, Shape};
use proptest::test_runner::RngSeed;
use std::env;

/// The windows of `text` with the whole text in the head.
fn held(text: &str) -> Windows {
    let mut index = LineIndex::new(16);
    index.push(text.as_bytes());
    let mut windows = Windows::new(
        index,
        Shape {
            budget: 1 << 20,
            margin: 4,
        },
    );
    if !text.is_empty() {
        windows
            .take(
                &Read {
                    kind: Kind::Head,
                    bytes: 0..text.len() as u64,
                },
                text.as_bytes().to_vec(),
            )
            .unwrap();
    }
    windows
}

/// The text of `lines` as the file holds it: each line with its newline, the last one only when
/// `newline_at_end`.
fn joined(lines: &[String], newline_at_end: bool) -> String {
    match lines.is_empty() {
        true => String::new(),
        false => lines.join("\n") + if newline_at_end { "\n" } else { "" },
    }
}

fn strings(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| (*line).to_string()).collect()
}

fn applied(text: &str, edits: &Edits) -> String {
    String::from_utf8(
        edits
            .apply(text.as_bytes())
            .expect("the edits are over the lines of the text"),
    )
    .unwrap()
}

// A6b (user, 2026-12-09): a large document is editable; the edits are a piece list over the lines
// of the file, and the save applies them to the whole file: a replace, an insert and a delete.
#[test]
fn a_replace_an_insert_and_a_delete_apply_to_the_file() {
    let text = "zero\none\ntwo\nthree\n";
    let mut edits = Edits::new(4);
    assert!(!edits.edited());
    assert!(edits.replace(1..2, strings(&["ONE", "one and a half"])));
    assert!(edits.replace(0..0, strings(&["top"])));
    assert!(edits.replace(4..5, Vec::new()), "the delete of two");
    assert!(edits.edited());
    assert_eq!(edits.lines(), 5);
    assert_eq!(
        applied(text, &edits),
        "top\nzero\nONE\none and a half\nthree\n"
    );
}

// A6b (user, 2026-12-09): an edit past the end of the edited document changes nothing.
#[test]
fn an_edit_past_the_end_is_refused() {
    let mut edits = Edits::new(2);
    assert!(!edits.replace(1..3, Vec::new()));
    assert!(!edits.replace(3..3, strings(&["x"])));
    #[allow(clippy::reversed_empty_ranges)]
    let backwards = 2..1;
    assert!(!edits.replace(backwards, Vec::new()));
    assert_eq!((edits.lines(), edits.edited()), (2, false));
    assert!(
        edits.replace(2..2, strings(&["after"])),
        "an insert at the end"
    );
}

// A6b (user, 2026-12-09): the save keeps the line ends of the file: the lines that no edit touched
// keep their bytes, an added line takes the line end of the first line, and the end of the file
// keeps or lacks its newline as it did.
#[test]
fn the_save_keeps_the_line_ends_of_the_file() {
    let mut edits = Edits::new(3);
    edits.replace(1..2, strings(&["B"]));
    assert_eq!(applied("a\r\nb\r\nc\r\n", &edits), "a\r\nB\r\nc\r\n");
    let mut open = Edits::new(2);
    open.replace(2..2, strings(&["c"]));
    assert_eq!(
        applied("a\nb", &open),
        "a\nb\nc",
        "the last line had no newline, and the new last line has none"
    );
    let mut cut = Edits::new(2);
    cut.replace(1..2, Vec::new());
    assert_eq!(applied("a\nb", &cut), "a");
    assert_eq!(applied("a\nb\n", &cut), "a\n");
    let mut all = Edits::new(2);
    all.replace(0..2, Vec::new());
    assert_eq!(applied("a\nb\n", &all), "");
}

// A6b (user, 2026-12-09): the edits are over the lines that the index counted; a file with other
// lines is not theirs, and the save makes nothing of it.
#[test]
fn edits_over_other_lines_make_no_text() {
    let edits = Edits::new(3);
    assert_eq!(edits.apply(b"a\nb\n"), None);
    assert_eq!(edits.apply(b"a\nb\nc"), Some(b"a\nb\nc".to_vec()));
}

// A6b (user, 2026-12-09): a line of the edited document comes from the windows when it is a line of
// the file, from memory when an edit added it; a line of the file that no window holds is not read.
#[test]
fn a_line_comes_from_the_windows_or_from_the_edits() {
    let windows = held("zero\none\ntwo\n");
    let mut edits = Edits::new(3);
    edits.replace(1..1, strings(&["new"]));
    let line = |n| edits.line(&windows, n);
    assert_eq!(line(0), Line::Held(Cow::Borrowed("zero")));
    assert_eq!(line(1), Line::Held(Cow::Borrowed("new")));
    assert_eq!(line(3), Line::Held(Cow::Borrowed("two")));
    assert_eq!(line(4), Line::Past);
    let none = Windows::new(
        windows.index().clone(),
        Shape {
            budget: 1 << 20,
            margin: 4,
        },
    );
    assert_eq!(edits.line(&none, 0), Line::NotRead);
    assert_eq!(edits.line(&none, 1), Line::Held(Cow::Borrowed("new")));
    let rows: Vec<_> = edits.lines_of(&windows, 0..6).collect();
    assert_eq!(
        rows,
        ["zero", "new", "one", "two"]
            .map(|s| Line::Held(Cow::Borrowed(s)))
            .into_iter()
            .chain([Line::Past, Line::Past])
            .collect::<Vec<_>>()
    );
}

// A6b (user, 2026-12-09): the edits hold the text of the added lines and little more: the typing in
// one line keeps one piece of added lines, and the memory follows the added text.
#[test]
fn the_edits_hold_the_added_text_only() {
    let mut edits = Edits::new(1000);
    let empty = edits.memory();
    assert!(empty < 1024, "{empty} bytes for no edit");
    for n in 0..100 {
        edits.replace(500..501, vec!["x".repeat(n)]);
    }
    assert_eq!(edits.pieces().len(), 3, "{:?}", edits.pieces());
    edits.replace(10..10, vec!["y".repeat(100_000)]);
    assert!(edits.memory() >= 100_000 + empty);
    assert!(edits.memory() < 100_000 + 4096, "{} bytes", edits.memory());
}

// A6W-133, DOC-32: in a file with no newline at its end, an empty last line is saved with its
// newline, so that the saved file has the lines of the document, and the scan of it counts them.
#[test]
fn an_empty_last_line_keeps_the_lines_of_the_document() {
    let mut edits = Edits::new(2);
    assert!(edits.replace(2..2, vec![String::new()]));
    assert_eq!(applied("a\nb", &edits), "a\nb\n\n");
    let mut edits = Edits::new(2);
    assert!(edits.replace(1..2, vec![String::new()]));
    assert_eq!(applied("a\r\nb", &edits), "a\r\n\r\n");
    let mut edits = Edits::new(0);
    assert!(edits.replace(0..0, vec![String::new()]));
    assert_eq!(applied("", &edits), "\n");
}

/// An edit of a document of `n` lines: a range in it and the lines that take its place.
fn edit_in(
    n: usize,
    (at, length, with): &(usize, usize, Vec<String>),
) -> (Range<usize>, Vec<String>) {
    let start = at % (n + 1);
    (start..(start + length).min(n), with.clone())
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries others.
    #![proptest_config(ProptestConfig {
        cases: 2000,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // A6b (user, 2026-12-09): any edits over the lines of a text give the text that the same edits
    // give over a list of its lines; the line count and each line agree with that list.
    #[test]
    fn edits_agree_with_a_list_of_lines(text in "[ab\n]{0,24}", steps in prop::collection::vec((0usize..64, 0usize..4, prop::collection::vec("[xy]{0,2}", 0..3)), 0..12)) {
        let mut list: Vec<String> = text.lines().map(str::to_string).collect();
        let mut edits = Edits::new(list.len());
        for step in &steps {
            let (range, with) = edit_in(list.len(), step);
            prop_assert!(edits.replace(range.clone(), with.clone()));
            list.splice(range, with);
        }
        prop_assert_eq!(edits.lines(), list.len());
        // An empty last line keeps its newline: else the file would have one line less (A6W-133).
        let saved = applied(&text, &edits);
        prop_assert_eq!(&saved, &joined(&list, text.ends_with('\n') || list.last().is_some_and(String::is_empty)));
        prop_assert_eq!(saved.matches('\n').count() + usize::from(!saved.is_empty() && !saved.ends_with('\n')), list.len());
        let windows = held(&text);
        for (n, line) in list.iter().enumerate() {
            prop_assert_eq!(edits.line(&windows, n), Line::Held(Cow::Borrowed(line.as_str())));
        }
        prop_assert_eq!(edits.line(&windows, list.len()), Line::Past);
        let rows: Vec<_> = edits.lines_of(&windows, 0..list.len()).collect();
        prop_assert_eq!(rows, list.iter().map(|line| Line::Held(Cow::Borrowed(line.as_str()))).collect::<Vec<_>>());
    }
}
