//! A comment of documentation in read mode (FILES-119, FILES-121, FILES-125).
use super::{Hue, Ink, Inked, Mark, Opener, Parse, Row, labeled, render, strip};
use crate::text::highlight::Kind;
use crate::text::rejoin::{Part, joined};

fn src(lines: &[&str]) -> Vec<(String, Mark)> {
    lines.iter().map(|l| (l.to_string(), Mark::None)).collect()
}

/// The render of the lines `lines` of one comment at `width`, as one block of a code file renders
/// them, from the state of its first line.
fn comment_at(lines: &[&str], width: usize) -> (Inked, Parse) {
    render(&src(lines), width, Parse::doc_start(lines[0], "rs"))
}

fn comment(lines: &[&str]) -> Inked {
    comment_at(lines, 60).0
}

fn texts(r: &Inked) -> Vec<String> {
    r.lines
        .iter()
        .map(|l| l.text.trim_end().to_string())
        .collect()
}

/// The ink of the char `at` of the row `row`.
fn ink_at(row: &Row, at: usize) -> Ink {
    row.inks
        .iter()
        .find(|(a, b, _)| (*a..*b).contains(&at))
        .map(|(_, _, ink)| *ink)
        .expect("a piece")
}

// FILES-119: each form of a comment of documentation loses its marks and the space after them; in
// a block comment a lone `*` at the start of a line is a mark, and `**bold**` is text.
#[test]
fn each_comment_form_loses_its_marks() {
    let cases = [
        ("/// The store.", false, "The store."),
        ("    //! The crate.", false, "The crate."),
        ("/** One line. */", true, "One line."),
        ("/*! The module.", true, "The module."),
        (" * A line in the block.", true, "A line in the block."),
        (" */", true, ""),
        ("/**", true, ""),
        ("///", false, ""),
        (" *", true, ""),
        ("**bold** text", true, "**bold** text"),
        ("* not a mark here", false, "* not a mark here"),
        ("/// * an item", false, "* an item"),
        ("///     four spaces", false, "    four spaces"),
        ("// a note", false, "a note"),
    ];
    for (line, block, text) in cases {
        assert_eq!(strip(line, block), text, "{line}");
    }
}

// FILES-119, DOC-16: a comment is a block of its own: the state after it is the state of code, as
// its render and the skim of its lines give it, whatever its example leaves open.
#[test]
fn the_state_after_a_comment_is_the_state_of_code() {
    let lines = ["/// ```", "/// let x = 1;"];
    let at = Parse::doc_start(lines[0], "rs");
    assert_eq!(comment_at(&lines, 60).1, Parse::code_file());
    assert_eq!(
        super::super::split::skim_from(&src(&lines), 60, &at, None),
        (0, Parse::code_file())
    );
}

// FILES-119: a line renders as a line of a note: no `///`, bold in bold, at the indent of the
// comment with a bar in the dim color.
#[test]
fn a_line_renders_as_markdown_at_the_indent_with_a_bar() {
    let r = comment(&["    /// Each note is a **file**."]);
    let row = &r.lines[0];
    assert_eq!(row.text.trim_end(), "    │ Each note is a file.");
    let file = row
        .text
        .find("file")
        .map(|b| row.text[..b].chars().count())
        .expect("the word");
    assert!(ink_at(row, file).bold, "{row:?}");
    assert_eq!(ink_at(row, 4).fg, Hue::Dim, "the bar is dim");
    assert!(!ink_at(row, 7).bold, "the text before the bold word");
}

// FILES-125, FILES-121: the lines of a paragraph join and wrap at the width of the pane less the
// indent and the bar; the paragraph starts its first line, and a row that goes on with it starts
// no line.
#[test]
fn the_lines_of_a_paragraph_join_and_wrap() {
    let r = comment_at(
        &[
            "  /// The store",
            "  /// of the notes.",
            "  ///",
            "  /// Each note",
        ],
        60,
    )
    .0;
    assert_eq!(
        texts(&r),
        ["  │ The store of the notes.", "  │", "  │ Each note"]
    );
    assert_eq!(r.rows, [0, 0, 1, 2]);
    let long: Vec<String> = (0..6)
        .map(|i| format!("/// word{i} word word word word"))
        .collect();
    let refs: Vec<&str> = long.iter().map(String::as_str).collect();
    let r = comment_at(&refs, 24).0;
    assert!(
        r.lines.len() > 6
            && r.lines
                .iter()
                .all(|row| row.text.starts_with("│ ") && row.width() <= 24),
        "{:#?}",
        texts(&r)
    );
    assert!(r.rows.iter().all(|row| *row == 0), "one paragraph");
    assert_eq!(
        r.starts[0],
        Some((0, 4)),
        "the first row starts at the text of its line"
    );
    assert!(
        r.starts[1..]
            .iter()
            .all(|s| s.is_some_and(|(l, c)| c > 4 || l > 0)),
        "{:?}",
        r.starts
    );
    assert!(r.words.iter().all(|w| *w == 0), "a code file has no words");
}

// FILES-125, FILES-119: a fence keeps its lines, which take the colors of the language of the file
// when it names none; the paragraph after it is prose again.
#[test]
fn a_fence_keeps_its_lines_in_the_colors_of_the_file() {
    let r = comment(&[
        "/// ```",
        "/// let s = Store::open();",
        "/// let t = 2;",
        "/// ```",
        "/// After.",
    ]);
    assert_eq!(r.rows, [0, 1, 2, 3, 4]);
    assert!(r.code[1] && r.code[2] && !r.code[4], "{:?}", r.code);
    assert!(
        r.lines[1].kinds.iter().any(|(_, _, k)| *k == Kind::Keyword),
        "{:?}",
        r.lines[1]
    );
    assert!(
        r.lines[1].text.starts_with("│   let s"),
        "{:?}",
        r.lines[1].text
    );
    assert_eq!(
        r.starts[1],
        Some((1, 4)),
        "a row of code starts at its line"
    );
}

// FILES-125: a block of code indented by four spaces keeps its lines, as code in the colors of the
// file; an indented line in a paragraph or after an item of a list is text.
#[test]
fn an_indented_block_of_code_keeps_its_lines() {
    let r = comment(&[
        "/// Before:",
        "///",
        "///     let a = 1;",
        "///     let b = 2;",
        "///",
        "/// After.",
    ]);
    assert_eq!(
        texts(&r),
        [
            "│ Before:",
            "│",
            "│   let a = 1;",
            "│   let b = 2;",
            "│",
            "│ After."
        ]
    );
    assert_eq!(r.rows, [0, 1, 2, 3, 4, 5]);
    assert!(r.code[2] && r.code[3] && !r.code[5], "{:?}", r.code);
    assert!(
        r.lines[2].kinds.iter().any(|(_, _, k)| *k == Kind::Keyword),
        "{:?}",
        r.lines[2]
    );
    assert_eq!(
        r.starts[2],
        Some((2, 8)),
        "the row starts at the code, after the marks and the indent"
    );
    let text = comment(&[
        "/// One",
        "///     two",
        "///",
        "/// - item",
        "///",
        "///     more",
    ]);
    assert!(text.code.iter().all(|c| !c), "{:?}", texts(&text));
    assert_eq!(text.lines[0].text.trim_end(), "│ One two");
}

// FILES-125: a list renders as in a note: an item a row of its own, with its bullet.
#[test]
fn a_list_renders_as_in_a_note() {
    let r = comment(&["/// The parts:", "/// - one", "///   more", "/// - two"]);
    assert_eq!(texts(&r), ["│ The parts:", "│ • one more", "│ • two"]);
    assert_eq!(r.rows, [0, 1, 1, 2]);
}

// NOTE-46, FILES-125: a table in a comment renders with solid borders under the bar; each line of
// the table has a row.
#[test]
fn a_table_in_a_comment_renders_with_borders() {
    let r = comment(&[
        "/// | Key | Pane |",
        "/// |-----|------|",
        "/// | g d | code |",
    ]);
    let text = texts(&r);
    assert!(text.iter().all(|t| t.starts_with("│ ")), "{text:#?}");
    assert!(
        text[0].starts_with("│ ┌─────┬──────┐")
            && text.iter().any(|t| t.contains("│ g d │ code │"))
            && text.last().is_some_and(|t| t.starts_with("│ └")),
        "{text:#?}"
    );
    assert_eq!(r.rows.len(), 3);
}

// FILES-119: a fence of rustdoc with attributes holds code of the file; one that names a language
// keeps it.
#[test]
fn a_fence_of_rustdoc_attributes_is_in_the_language_of_the_file() {
    let ticks = Opener::of("```").expect("a fence");
    assert_eq!(labeled(ticks, "```", "rs"), "```rs file");
    assert_eq!(labeled(ticks, "```no_run", "rs"), "```rs file");
    assert_eq!(labeled(ticks, "```rust,ignore", "rs"), "```rs file");
    assert_eq!(labeled(ticks, "```toml", "rs"), "```toml file");
}

// FILES-119, FILES-121: a block comment reads its lone `*` as a mark; a first or a last line of
// only marks shows no row, and is on the row of the line next to it; an empty comment has a row
// with its bar.
#[test]
fn a_block_comment_reads_its_stars_as_marks() {
    let r = comment(&[" /**", " * b", " * - item", " */"]);
    assert_eq!(texts(&r), [" │ b", " │ • item"]);
    assert_eq!(r.rows, [0, 0, 1, 1]);
    let one = comment(&["/**", " * Doc.", " */"]);
    assert_eq!(
        (texts(&one), one.rows),
        (vec!["│ Doc.".to_string()], vec![0, 0, 0])
    );
    let empty = comment(&["///"]);
    assert_eq!(
        (texts(&empty), empty.rows),
        (vec!["│".to_string()], vec![0])
    );
}

// FILES-125: a blank line between two lines of an indented block of code is a line of the block, as
// CommonMark reads it; the blank lines after the block are not.
#[test]
fn an_indented_block_keeps_its_blank_lines() {
    let r = comment(&[
        "/// Before:",
        "///",
        "///     a();",
        "///",
        "///     b();",
        "///",
        "/// After.",
    ]);
    assert_eq!(r.rows, [0, 1, 2, 3, 4, 5, 6]);
    assert_eq!(
        r.code,
        [false, false, true, true, true, false, false],
        "{:#?}",
        texts(&r)
    );
}

// FILES-125: a fence line in an indented block of code is a line of its code: it opens no fence,
// and the text after the block is prose.
#[test]
fn a_fence_line_in_an_indented_block_is_code() {
    let r = comment(&["///     ```", "///     a();", "///", "/// After *it*."]);
    assert_eq!(r.code, [true, true, false, false], "{:#?}", texts(&r));
    assert_eq!(texts(&r)[0], "│   ```");
    assert_eq!(texts(&r)[3], "│ After it.");
}

// FILES-125: in a block comment with no `*` marks, the code of a fence keeps its indent from the
// indent that all the lines of the comment have.
#[test]
fn a_block_comment_with_no_stars_keeps_the_indent_of_its_code() {
    let r = comment(&[
        "/**",
        "    Doc.",
        "    ```",
        "    if a {",
        "        b();",
        "    }",
        "    ```",
        "*/",
    ]);
    assert_eq!(
        texts(&r)[..5],
        ["│ Doc.", "│", "│   if a {", "│       b();", "│   }"]
    );
}

// FILES-125: in an item of a list, code is indented by four spaces more than the text of the item,
// as CommonMark reads it: it keeps its lines as code with the rest of their indent, and its `*` is
// no emphasis.
#[test]
fn code_in_an_item_of_a_list_is_code() {
    let r = comment(&[
        "/// - item",
        "///",
        "///         let a = *b * c;",
        "///",
        "///     more of the item",
    ]);
    assert_eq!(
        r.code,
        [false, false, true, false, false],
        "{:#?}",
        texts(&r)
    );
    assert_eq!(
        texts(&r)[2],
        "│     let a = *b * c;",
        "two columns past the four of the item"
    );
    assert_eq!(
        r.starts[2],
        Some((2, 10)),
        "the row starts after the indent of the item and of the code"
    );
}

// NOTE-46, FILES-125: a multiline table whose row has an empty first cell, a deep line after the
// blank line between rows, stays one table: no line of it is code.
#[test]
fn a_multiline_table_with_an_empty_first_cell_stays_a_table() {
    let lines = [
        "/// -------------------------",
        "/// Key      What it does",
        "/// -------- ----------------",
        "/// `g d`    Go to the",
        "///          definition.",
        "///",
        "///          The uses.",
        "/// -------------------------",
    ];
    let r = comment(&lines);
    assert!(r.code.iter().all(|c| !c), "{:#?}", texts(&r));
    let text = texts(&r);
    assert_eq!(
        text.iter().filter(|t| t.starts_with("│ ┌")).count(),
        1,
        "{text:#?}"
    );
    assert!(
        text.iter().any(|t| t.contains("The uses."))
            && text.last().is_some_and(|t| t.starts_with("│ └")),
        "{text:#?}"
    );
}

// FILES-125: the indent of the text of an item counts a tab as four columns, as the indent of code
// does: a line indented less than four columns past the text of the item is no code, and one
// indented four columns past it is.
#[test]
fn the_indent_of_an_item_counts_its_tabs_as_columns() {
    let r = comment(&[
        "/// - item",
        "///\t- inner",
        "///",
        "///\t\tmore of *the* item",
    ]);
    assert!(
        r.code.iter().all(|c| !c),
        "eight columns, the inner item needs ten: {:#?}",
        texts(&r)
    );
    let r = comment(&["/// - item", "///\t- inner", "///", "///\t\t\tlet a = 1;"]);
    assert_eq!(r.code.last(), Some(&true), "{:#?}", texts(&r));
}

// PANES-70: the rows of a paragraph of a comment join with no bar of the frame inside the text: the
// marks of the wrap move past the frame.
#[test]
fn the_rows_of_a_framed_paragraph_join_with_no_bar() {
    let words = "/// one two three four five six seven eight nine ten eleven twelve";
    let r = comment_at(&[words], 20).0;
    assert!(r.lines.len() > 2, "{:#?}", texts(&r));
    let parts: Vec<Part> = r
        .lines
        .iter()
        .map(|row| Part::whole(&row.text, row.cont))
        .collect();
    assert_eq!(
        joined(&parts),
        "│ one two three four five six seven eight nine ten eleven twelve"
    );
}

// NOTE-54, FILES-125: a comment reads its fences as a note does: a fence of four tildes holds a
// fence of three backticks as code in the colors of the file, up to a fence of four tildes.
#[test]
fn a_fence_of_tildes_in_a_comment_holds_a_fence_of_backticks() {
    let r = comment(&[
        "/// ~~~~",
        "/// ```",
        "/// let s = 1;",
        "/// ```",
        "/// ~~~~",
        "/// After.",
    ]);
    assert_eq!(
        r.code,
        [false, true, true, true, false, false],
        "{:?}",
        texts(&r)
    );
    assert!(
        r.lines[2].kinds.iter().any(|(_, _, k)| *k == Kind::Keyword),
        "{:?}",
        r.lines[2]
    );
}
