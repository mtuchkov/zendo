//! The comments of documentation in the blocks of a code file (FILES-119, FILES-120, FILES-121,
//! FILES-23).
use super::{Kept, Mark, Range};
use crate::text::ink::Row;
use crate::text::markdown::kept::view::BlockState;
use proptest::prelude::{ProptestConfig, Strategy};
use proptest::{collection, option, sample};
use std::{iter, ops};

const STORE: [&str; 10] = [
    "/// The store of the notes.",
    "///",
    "/// Each note is a **file**; see [`Note`] and `docs/notes.md`.",
    "///",
    "/// ```",
    "/// let s = Store::open(\"~/notes\")?;",
    "/// ```",
    "pub struct Store {",
    "    // a * b * c",
    "}",
];

/// The places of one comment of documentation, its lines `lines`.
fn one(lines: ops::Range<usize>) -> Vec<ops::Range<usize>> {
    iter::once(lines).collect()
}

fn src(lines: &[&str]) -> Vec<(String, Mark)> {
    lines.iter().map(|l| (l.to_string(), Mark::None)).collect()
}

/// A rust file of the lines `lines` at the width 100, with no limit.
fn kept(lines: &[&str]) -> Kept {
    let mut k = Kept::code("rs");
    k.update(&src(lines), 100, None);
    k
}

/// The comments of documentation of the lines `lines`, of the version 1, with no limit.
fn commented(lines: &[&str], comments: Vec<Range<usize>>) -> Kept {
    let mut k = kept(lines);
    k.comment(comments, Some(1), None);
    k
}

// FILES-119, FILES-121: the lines that the server marks render with no marks and a bar, each line
// on a row of its own; the code around stays as it is.
#[test]
fn the_marked_lines_render_and_the_code_stays() {
    let k = commented(&STORE, one(0..7));
    let text = k.text();
    assert!(text.iter().all(|r| !r.contains("///")), "{text:#?}");
    assert_eq!(text[0].trim_end(), "│ The store of the notes.");
    assert!(text[2].starts_with("│ Each note is a file;"), "{text:#?}");
    assert_eq!(
        &text[text.len() - 3..],
        ["pub struct Store {", "    // a * b * c", "}"]
    );
    assert_eq!(
        k.rows(),
        (0..STORE.len()).collect::<Vec<_>>(),
        "each line starts a row"
    );
    assert!(k.code_rows()[5], "the code of the example");
    assert!(k.shows_comment(3) && !k.shows_comment(7));
}

// FILES-120: with no places from the server, every comment stays as it is.
#[test]
fn with_no_places_every_comment_stays() {
    let k = kept(&STORE);
    assert_eq!(k.text(), STORE);
    assert!(!k.shows_comment(0));
}

// FILES-23: write mode shows the source: the comments hide, and come back with read mode.
#[test]
fn write_mode_shows_the_source() {
    let mut k = commented(&STORE, one(0..7));
    let read = k.text();
    k.show_comments(false, None);
    assert_eq!(k.text(), STORE);
    k.show_comments(true, None);
    assert_eq!(k.text(), read);
}

// FILES-119, DOC-16: a change of the places renders the lines as a whole render with the new
// places does, also where a comment grows, shrinks or goes.
#[test]
fn new_places_render_as_a_render_with_them() {
    let mut k = commented(&STORE, one(0..3));
    for places in [one(0..7), one(2..7), vec![0..1, 4..7], vec![]] {
        k.comment(places.clone(), Some(2), None);
        let fresh = commented(&STORE, places.clone());
        assert_eq!(k.text(), fresh.text(), "{places:?}");
        assert_eq!(k.rows(), fresh.rows(), "{places:?}");
    }
}

// FILES-120: a change of the text moves the comments with their lines; a comment loses the lines
// that the change took; the version of the places stays the one that the server gave.
#[test]
fn a_change_of_the_text_moves_the_comments() {
    let mut k = commented(&STORE, one(0..7));
    let mut lines: Vec<&str> = STORE.to_vec();
    lines.insert(0, "use std::io;");
    k.update(&src(&lines), 100, None);
    assert_eq!(k.comments(), (&one(1..8)[..], Some(1)));
    assert_eq!(k.text()[0], "use std::io;");
    assert!(k.text()[1].starts_with("│ The store"));
    lines[3] = "/// Each note is a changed **file**.";
    k.update(&src(&lines), 100, None);
    assert_eq!(k.comments().0, [1..3, 4..8]);
    // The last line of the first part, `///`, holds only marks: it has no row (FILES-119).
    assert_eq!(k.text()[2], lines[3], "the changed line shows as it is");
}

// FILES-119, FILES-125: a comment is cut where the mark of its lines changes kind: the
// documentation of a module, of an item and of a block comment are comments of their own, also
// when a change takes out the line between two of them.
#[test]
fn a_change_of_mark_cuts_a_comment() {
    let lines = [
        "//! The module.",
        "/// The item.",
        "/** Block",
        " * - item",
        " */",
        "fn a() {}",
    ];
    let k = commented(&lines, one(0..5));
    assert_eq!(k.comments().0, [0..1, 1..2, 2..5]);
    let text: Vec<String> = k.text().iter().map(|r| r.trim_end().to_string()).collect();
    assert_eq!(
        text,
        [
            "│ The module.",
            "│ The item.",
            "│ Block",
            "│ • item",
            "fn a() {}"
        ]
    );
    let mut k = commented(
        &["//! The module.", "let x = 1;", "/// The item."],
        vec![0..1, 2..3],
    );
    k.update(&src(&["//! The module.", "/// The item."]), 100, None);
    assert_eq!(k.comments().0, [0..1, 1..2]);
    // Places that differ from the ones before only where two comments touch render too.
    let lines = ["/// The item.", "//! The module.", "/// The item."];
    let mut k = commented(&lines, vec![0..1, 2..3]);
    k.comment(one(0..3), Some(2), None);
    assert_eq!(
        (k.comments().0, k.text()),
        (&[0..1, 1..2, 2..3][..], commented(&lines, one(0..3)).text())
    );
}

// DOC-10, FILES-119: with a limit of rows, the places render the lines up to the limit, and a
// window renders the rest as an edit does.
#[test]
fn the_places_render_up_to_the_limit() {
    let lines: Vec<String> = (0..400)
        .map(|i| {
            if i % 4 == 0 {
                format!("/// Doc {i} with **bold**.")
            } else {
                format!("let x{i} = {i};")
            }
        })
        .collect();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let mut k = Kept::code("rs");
    k.update(&src(&refs), 100, Some(40));
    let renders = k.renders();
    let places: Vec<Range<usize>> = (0..400).step_by(4).map(|i| i..i + 1).collect();
    k.comment(places.clone(), Some(1), Some(0..40));
    assert!(
        k.renders() - renders <= 50,
        "the lines up to the limit: {}",
        k.renders() - renders
    );
    assert!(k.text()[0].starts_with("│ Doc 0"));
    k.update(&src(&refs), 100, None);
    assert_eq!(k.text(), commented(&refs, places).text());
    k.show_comments(false, Some(0..40));
    assert!(
        k.text()[0].starts_with("/// Doc 0"),
        "write mode shows the source"
    );
    k.update(&src(&refs), 100, None);
    assert_eq!(
        k.text(),
        lines,
        "each line of the source, after a render of all of them"
    );
}

/// A rust file of 600 lines with the comment `comment` from the line `at`, and the lines.
fn long_file(at: usize, comment: &[&str]) -> Vec<String> {
    let mut lines: Vec<String> = (0..600).map(|i| format!("let x{i} = {i};")).collect();
    lines.splice(
        at..at + comment.len(),
        comment.iter().map(|l| l.to_string()),
    );
    lines
}

/// The file `lines` as the runtime opens it at the line `line` (DOC-9), at the width 100.
fn opened(lines: &[String], line: usize) -> Kept {
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let mut k = Kept::code("rs");
    k.open(&src(&refs), 100, line, (40, 40));
    k
}

/// The rows of the lines `lines` of `k`, each from its first row to the next line.
fn rows_of(k: &Kept, lines: Range<usize>) -> Vec<String> {
    let text = k.text();
    text[k.row_of_line(lines.start)..k.row_of_line(lines.end)].to_vec()
}

const EXAMPLE: [&str; 7] = [
    "/// The **store**.",
    "///",
    "/// ```",
    "/// let s = \"a",
    "/// b\";",
    "/// ```",
    "/// After the *example*.",
];

// FILES-119, DOC-16, DOC-25: places far below the window, given with the limit of the window,
// render when a window reaches them, as a render with the places does.
#[test]
fn places_below_the_window_render_when_the_window_reaches_them() {
    let lines = long_file(500, &EXAMPLE);
    let mut k = opened(&lines, 0);
    let places = one(500..507);
    k.comment(places.clone(), Some(1), Some(0..60));
    let row = k.row_of_line(500);
    k.extend(row.saturating_sub(20)..row + 40);
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    assert_eq!(
        rows_of(&k, 495..512),
        rows_of(&commented(&refs, places), 495..512)
    );
}

// FILES-23, DOC-25: comments rendered below the window go back to the source in write mode when a
// window reaches them.
#[test]
fn write_mode_shows_the_source_below_the_window() {
    let lines = long_file(500, &EXAMPLE);
    let mut k = opened(&lines, 0);
    k.comment(one(500..507), Some(1), None);
    assert!(rows_of(&k, 500..501)[0].starts_with("│ "));
    k.show_comments(false, Some(0..60));
    let row = k.row_of_line(500);
    k.extend(row.saturating_sub(20)..row + 40);
    assert_eq!(rows_of(&k, 495..512), lines[495..512]);
}

// FILES-119, DOC-16 (D16-8): a comment whose example is open above the window, skimmed there,
// renders as a render with the places does when a window reaches it: the closing fence closes it.
#[test]
fn a_skimmed_example_renders_as_the_whole_file() {
    let lines = long_file(100, &EXAMPLE);
    let mut k = opened(&lines, 550);
    let row = k.row_of_line(550);
    let places = one(100..107);
    k.comment(
        places.clone(),
        Some(1),
        Some(row.saturating_sub(40)..row + 50),
    );
    k.extend(0..k.row_of_line(120));
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let fresh = commented(&refs, places);
    assert_eq!(rows_of(&k, 95..112), rows_of(&fresh, 95..112));
    let codes = |k: &Kept| k.code_rows()[k.row_of_line(100)..k.row_of_line(107)].to_vec();
    assert_eq!(
        codes(&k),
        codes(&fresh),
        "the rows of the example are code, and only they"
    );
}

/// The rows of the lines `lines` of `k` with their inks and kinds, as the blocks keep them.
fn inked_rows(k: &Kept, lines: Range<usize>) -> Vec<Row> {
    lines
        .filter_map(|l| k.view(k.block_of_line(l)?))
        .flat_map(|v| v.text.to_vec())
        .collect()
}

// D16-8, DOC-25: a window that starts inside an example that opened above it, in the skimmed
// rows, renders its code as a render with the places does, in the colors that the highlight
// carries from the lines before (a string over two lines).
#[test]
fn a_window_inside_a_skimmed_example_renders_as_the_whole_file() {
    let mut comment = vec!["/// Before.", "/// ```", "/// let s = \"a"];
    comment.extend(iter::repeat_n("/// b", 20));
    comment.extend(["/// \";", "/// let t = 1;", "/// ```", "/// After."]);
    let lines = long_file(100, &comment);
    let mut k = opened(&lines, 550);
    let row = k.row_of_line(550);
    let places = one(100..100 + comment.len());
    k.comment(
        places.clone(),
        Some(1),
        Some(row.saturating_sub(40)..row + 50),
    );
    k.extend(k.row_of_line(115)..k.row_of_line(140));
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let fresh = commented(&refs, places);
    assert_eq!(
        inked_rows(&k, 118..129),
        inked_rows(&fresh, 118..129),
        "the rows and their colors"
    );
}

// FILES-23, BUDGET-1: a switch of mode in a large file turns back no line of code past the window:
// only the lines whose state changed wait for a render.
#[test]
fn a_switch_of_mode_keeps_the_code_past_the_window() {
    let lines: Vec<String> = (0..3000)
        .map(|i| {
            if i % 10 == 0 {
                format!("/// Doc {i}.")
            } else {
                format!("let x{i} = {i};")
            }
        })
        .collect();
    let mut k = opened(&lines, 0);
    k.comment(
        (0..3000).step_by(10).map(|i| i..i + 1).collect(),
        Some(1),
        None,
    );
    let past = k.block_of_line(200).expect("a block");
    let raw = |k: &Kept, i: usize| k.view(i).is_some_and(|v| v.state == BlockState::Raw);
    let (code, docs): (Vec<usize>, Vec<usize>) = (past..k.block_count())
        .filter(|i| !raw(&k, *i))
        .partition(|i| k.view(*i).is_some_and(|v| v.line % 10 != 0));
    k.show_comments(false, Some(0..60));
    assert!(
        code.len() > 2000 && code.iter().all(|i| !raw(&k, *i)),
        "the code keeps its rows"
    );
    assert!(
        docs.iter().all(|i| raw(&k, *i)),
        "the comments wait for a render"
    );
}

// FILES-125, FILES-121: the lines of a paragraph of a comment join on the rows of the paragraph:
// its first line starts its first row, and the row of each source line is the row of its paragraph.
#[test]
fn a_paragraph_of_a_comment_joins_its_lines() {
    let lines = [
        "/// The store",
        "/// of the notes.",
        "///",
        "/// More.",
        "fn a() {}",
    ];
    let k = commented(&lines, one(0..4));
    let text: Vec<String> = k.text().iter().map(|r| r.trim_end().to_string()).collect();
    assert_eq!(
        text,
        ["│ The store of the notes.", "│", "│ More.", "fn a() {}"]
    );
    assert_eq!(k.rows(), [0, 0, 1, 2, 3]);
    assert_eq!(
        (k.row_of_line(3), k.row_of_line(4)),
        (2, 3),
        "the row of a line in a comment"
    );
}

// DOC-16, FILES-125: an edit inside a comment renders the whole comment again, as a render of the
// new text with the places of the comments after the edit does.
#[test]
fn an_edit_inside_a_comment_renders_as_the_whole() {
    let mut lines = vec![
        "fn a() {}",
        "/// The store",
        "/// of the notes.",
        "/// More",
        "/// words.",
        "fn b() {}",
    ];
    let mut k = commented(&lines, one(1..5));
    lines[4] = "/// lines.";
    k.update(&src(&lines), 100, None);
    let fresh = commented(&lines, k.comments().0.to_vec());
    assert_eq!((k.text(), k.rows()), (fresh.text(), fresh.rows()));
    k.comment(one(1..5), Some(2), None);
    assert_eq!(
        k.text()[1].trim_end(),
        "│ The store of the notes. More lines."
    );
    assert_eq!(k.text(), commented(&lines, one(1..5)).text());
}

// BUDGET-1, FILES-119: an edit of a file with many comments reads the marks of no comment but the
// ones that the edit can join, as a key in write mode, where the comments do not show.
#[test]
fn an_edit_reads_the_marks_of_the_comments_it_can_join() {
    let mut lines: Vec<String> = (0..3000)
        .map(|i| {
            if i % 10 < 3 {
                format!("/// Doc {i}.")
            } else {
                format!("let x{i} = {i};")
            }
        })
        .collect();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let mut k = commented(&refs, runs(&lines));
    k.show_comments(false, Some(0..60));
    lines.remove(1503);
    let before = super::marks_read();
    k.update(
        &src(&lines.iter().map(String::as_str).collect::<Vec<_>>()),
        100,
        Some(60),
    );
    assert!(
        super::marks_read() - before <= 10,
        "the marks read: {}",
        super::marks_read() - before
    );
    lines.remove(1501);
    let before = super::marks_read();
    k.update(
        &src(&lines.iter().map(String::as_str).collect::<Vec<_>>()),
        100,
        Some(60),
    );
    assert!(
        super::marks_read() - before <= 10,
        "the marks read: {}",
        super::marks_read() - before
    );
    assert_eq!(
        k.comments().0[150],
        1500..1502,
        "the parts of a comment that the edit took a line out of"
    );
}

/// The comments of documentation of `lines` as the server marks them: each run of lines that
/// start with `///` or `//!`.
fn runs(lines: &[String]) -> Vec<Range<usize>> {
    let doc = |i: &usize| {
        lines[*i].trim_start().starts_with("///") || lines[*i].trim_start().starts_with("//!")
    };
    let starts = (0..lines.len()).filter(|i| doc(i) && (*i == 0 || !doc(&(i - 1))));
    starts
        .map(|s| s..(s..lines.len()).find(|i| !doc(i)).unwrap_or(lines.len()))
        .collect()
}

fn doc_line() -> impl Strategy<Value = String> {
    let pieces = [
        "/// The store of",
        "/// the notes, each a **file**.",
        "///",
        "/// ```",
        "/// let x = 1;",
        "/// - an item",
        "///     let y = 2;",
        "/// | a | b |",
        "/// |---|---|",
        "    /// Indented.",
        "//! The module.",
        "///     ```",
        "/// ~~~~",
        "/// ````",
        "/// ~~~ x",
        "fn a() {}",
        "let x = 1;",
        "",
    ];
    sample::select(pieces.to_vec()).prop_map(str::to_string)
}

proptest::proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    // DOC-7, DOC-16, FILES-119, FILES-125: an edit of a code file with comments, and the places
    // that the server gives after it, render as the whole new text with the same places.
    #[test]
    fn any_edit_of_comments_renders_as_the_whole(old in collection::vec(doc_line(), 0..14), new in collection::vec(doc_line(), 0..6), at in 0usize..14, cut in 0usize..4, width in 10usize..50, limit in option::of(0usize..6)) {
        let at = at.min(old.len());
        let mut text = old.clone();
        text.splice(at..(at + cut).min(old.len()), new);
        let (before, after): (Vec<&str>, Vec<&str>) = (old.iter().map(String::as_str).collect(), text.iter().map(String::as_str).collect());
        let mut k = Kept::code("rs");
        k.update(&src(&before), width, None);
        k.comment(runs(&old), Some(1), None);
        k.update(&src(&after), width, limit);
        let fresh = |places: Vec<Range<usize>>| {
            let mut f = Kept::code("rs");
            f.update(&src(&after), width, None);
            f.comment(places, Some(1), None);
            f
        };
        let shifted = fresh(k.comments().0.to_vec());
        let current = k.stale().unwrap_or(k.text().len()).min(shifted.text().len());
        proptest::prop_assert_eq!(&k.text()[..current], &shifted.text()[..current]);
        k.update(&src(&after), width, None);
        proptest::prop_assert_eq!((k.text(), k.rows()), (shifted.text(), shifted.rows()));
        k.comment(runs(&text), Some(2), limit.map(|l| 0..l));
        k.update(&src(&after), width, None);
        let given = fresh(runs(&text));
        proptest::prop_assert_eq!((k.text(), k.rows(), k.code_rows()), (given.text(), given.rows(), given.code_rows()));
    }
}
