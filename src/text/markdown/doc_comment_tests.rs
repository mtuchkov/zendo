//! The lines of a comment of documentation in read mode (FILES-111, FILES-113).
use super::*;
use crate::text::highlight::Kind;

fn src(lines: &[&str]) -> Vec<(String, Mark)> {
    lines.iter().map(|l| (l.to_string(), Mark::None)).collect()
}

/// The rows of the lines `lines` of one comment with the indent `indent`, each line from the state
/// after the one before, as the blocks of a code file render them.
fn comment(lines: &[&str], indent: usize) -> Vec<Inked> {
    let mut at = Parse::doc_start(&format!("{}{}", " ".repeat(indent), lines[0].trim_start()), "rs");
    lines
        .iter()
        .map(|l| {
            let (r, end) = render(&src(&[l]), 60, at.clone());
            at = end;
            r
        })
        .collect()
}

/// The ink of the char `at` of the row `row`.
fn ink_at(row: &Row, at: usize) -> Ink {
    row.inks.iter().find(|(a, b, _)| (*a..*b).contains(&at)).map(|(_, _, ink)| *ink).expect("a piece")
}

// FILES-111: each form of a comment of documentation loses its marks and the space after them; in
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

// FILES-111, D16-8: a skim of the lines of a comment, with no render, opens and closes its fence as
// the render does.
#[test]
fn a_skim_opens_and_closes_the_fence() {
    let at = Parse::doc_start("/// ```", "rs");
    let open = skimmed(&src(&["/// ```", "/// let x = 1;"]), &at);
    assert!(open.fence.is_some() && open.goes_on());
    assert_eq!(open.fence, render(&src(&["/// ```", "/// let x = 1;"]), 60, at.clone()).1.fence, "the highlight goes on as in the render");
    assert!(skimmed(&src(&["/// ```"]), &open).fence.is_none());
    assert_eq!(skimmed(&src(&["let x = 1;"]), &Parse::code_file()), Parse::code_file());
}

// FILES-111: a line renders as a line of a note: no `///`, bold in bold, at the indent of the
// comment with a bar in the dim color.
#[test]
fn a_line_renders_as_markdown_at_the_indent_with_a_bar() {
    let rows = comment(&["    /// Each note is a **file**."], 4);
    let row = &rows[0].lines[0];
    assert_eq!(row.text.trim_end(), "    │ Each note is a file.");
    let file = row.text.find("file").map(|b| row.text[..b].chars().count()).expect("the word");
    assert!(ink_at(row, file).bold, "{row:?}");
    assert_eq!(ink_at(row, 4).fg, Hue::Dim, "the bar is dim");
    assert!(!ink_at(row, 7).bold, "the text before the bold word");
}

// FILES-113: each source line of a comment starts a row of its own; a long line wraps under the
// bar.
#[test]
fn each_line_starts_a_row_and_a_long_line_wraps_under_the_bar() {
    let long = format!("/// {}", "word ".repeat(30));
    let r = &comment(&[&long], 0)[0];
    assert!(r.lines.len() > 1);
    assert_eq!(r.rows, [0]);
    assert!(r.lines.iter().all(|row| row.text.starts_with("│ ")), "{:?}", r.lines);
    assert_eq!(r.starts[0], Some((0, 0)));
    let two = render(&src(&["/// one", "/// two"]), 60, Parse::doc_start("", "rs")).0;
    assert_eq!(two.rows, [0, 1]);
    assert!(two.words.iter().all(|w| *w == 0), "a code file has no words");
}

// FILES-111: a fence that names no language holds code in the colors of the language of the file;
// the fence carries from line to line, and ends at its closing line.
#[test]
fn a_fence_takes_the_colors_of_the_language_of_the_file() {
    let rows = comment(&["/// ```", "/// let s = Store::open();", "/// ```", "/// After."], 0);
    let code = &rows[1];
    assert!(code.code[0], "a row of code");
    assert!(code.lines[0].kinds.iter().any(|(_, _, k)| *k == Kind::Keyword), "{:?}", code.lines[0]);
    assert!(rows[3].code.iter().all(|c| !c), "the fence ended");
    let (_, end) = render(&src(&["/// ```", "/// let x = 1;", "/// ```"]), 60, Parse::doc_start("", "rs"));
    assert!(end.fence.is_none() && end.goes_on());
}

// FILES-111: a fence of rustdoc with attributes holds code of the file; one that names a language
// keeps it.
#[test]
fn a_fence_of_rustdoc_attributes_is_in_the_language_of_the_file() {
    assert_eq!(labeled("```", "rs"), "```rs file");
    assert_eq!(labeled("```no_run", "rs"), "```rs file");
    assert_eq!(labeled("```rust,ignore", "rs"), "```rs file");
    assert_eq!(labeled("```toml", "rs"), "```toml file");
}

// FILES-111: a run of lines that starts inside a block comment, cut by a line with no token, keeps
// reading its `*` as a mark.
#[test]
fn a_run_inside_a_block_comment_reads_its_stars_as_marks() {
    let rows = comment(&[" * b", " * - item", " */"], 1);
    assert_eq!(rows[0].lines[0].text.trim_end(), " │ b");
    assert!(rows[1].lines[0].text.starts_with(" │ • item"), "{:?}", rows[1].lines[0]);
}
