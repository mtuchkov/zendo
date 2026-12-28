//! The line ends of write mode: what `write.newline` and `write.line_end` write in each block
//! (TEXT-8, TEXT-9, TEXT-12, TEXT-19 to TEXT-27). `‸` marks the cursor.
use super::Editor;

const CURSOR: char = '‸';

/// An editor of the text `marked`, with the cursor at its `‸`.
fn editor(marked: &str) -> Editor {
    let (row, line) = marked
        .split('\n')
        .enumerate()
        .find(|(_, l)| l.contains(CURSOR))
        .expect("a cursor");
    let col = line.chars().position(|c| c == CURSOR).expect("a cursor");
    let mut e = Editor::new(&marked.replace(CURSOR, ""));
    (e.row, e.col) = (row, col);
    e
}

/// The text of `e` with `‸` at its cursor.
fn shown(e: &Editor) -> String {
    let mut lines = e.lines.clone();
    let at = lines[e.row]
        .char_indices()
        .nth(e.col)
        .map_or(lines[e.row].len(), |(b, _)| b);
    lines[e.row].insert(at, CURSOR);
    lines.join("\n")
}

fn newline(marked: &str) -> String {
    let mut e = editor(marked);
    e.newline();
    shown(&e)
}

fn line_end(marked: &str) -> String {
    let mut e = editor(marked);
    e.line_end();
    shown(&e)
}

fn check(f: fn(&str) -> String, cases: &[(&str, &str)]) {
    for (before, after) in cases {
        assert_eq!(f(before), *after, "{before:?}");
    }
}

// TEXT-19: the paragraph ends at the cursor with an empty line; the rest starts a new paragraph,
// or an empty line does at its end, with the cursor at its start.
#[test]
fn a_new_line_in_a_paragraph_starts_a_paragraph() {
    check(
        newline,
        &[
            ("one ‸two", "one \n\n‸two"),
            ("one two‸", "one two\n\n‸"),
            ("one‸\n\ntwo", "one\n\n‸\n\ntwo"),
            ("one‸\n# Head", "one\n\n‸\n\n# Head"),
            ("aa bb\ncc‸ dd", "aa bb\ncc\n\n‸ dd"),
            ("aa bb‸\ncc dd", "aa bb\n\n‸cc dd"),
            ("aa bb\n‸cc dd", "aa bb\n\n‸cc dd"),
            ("x\n\naa bb‸\ncc", "x\n\naa bb\n\n‸cc"),
        ],
    );
}

// TEXT-20: at the start of a paragraph or a heading, the cursor goes to a new empty line above
// it, with one empty line between.
#[test]
fn the_start_of_a_paragraph_or_a_heading_opens_a_line_above() {
    check(
        newline,
        &[
            ("‸one two", "‸\n\none two"),
            ("x\n\n‸one", "x\n\n‸\n\none"),
            ("# Head\n‸one", "# Head\n\n‸\n\none"),
            ("‸# Head", "‸\n\n# Head"),
            ("## ‸Head", "‸\n\n## Head"),
            ("x\n\n‸# Head", "x\n\n‸\n\n# Head"),
        ],
    );
}

// TEXT-21: on an empty line, one empty line stays between the cursor line and the text above and
// below, and no other line comes.
#[test]
fn an_empty_line_keeps_one_empty_line_on_each_side() {
    check(
        newline,
        &[
            ("a\n‸\nb", "a\n\n‸\n\nb"),
            ("a\n\n‸\n\nb", "a\n\n‸\n\nb"),
            ("a\n‸", "a\n\n‸"),
            ("a\n\n‸", "a\n\n‸"),
            ("‸\nb", "‸\n\nb"),
            ("‸", "‸"),
            ("- a\n‸\n- b", "- a\n\n‸\n\n- b"),
        ],
    );
}

// TEXT-22: the line end goes on with the paragraph, the item or the quote: with the indent of
// the text of the item, or with the `>` of the quote; read mode joins the line.
#[test]
fn the_line_end_goes_on_with_the_block() {
    check(
        line_end,
        &[
            ("one ‸two", "one \n‸two"),
            ("one two‸", "one two\n‸"),
            ("- a b‸", "- a b\n  ‸"),
            ("12. a‸", "12. a\n    ‸"),
            ("- [ ] a‸", "- [ ] a\n      ‸"),
            ("- a\n  b‸", "- a\n  b\n  ‸"),
            ("> a‸", "> a\n> ‸"),
            ("> > a ‸b", "> > a \n> > ‸b"),
            ("- a\n\n  para‸", "- a\n\n  para\n  ‸"),
        ],
    );
}

// TEXT-22: where read mode does not join a line end, and at the start of a block, the line end
// writes what `write.newline` writes.
#[test]
fn the_line_end_is_a_new_line_where_read_mode_keeps_lines() {
    for marked in [
        "# Head‸",
        "```\nls‸\n```",
        "---\ntitle: a‸\n---",
        "| a | b |\n| - | - |\n| 1 | 2 |‸",
        "‸one",
        "a\n‸\nb",
    ] {
        assert_eq!(line_end(marked), newline(marked), "{marked:?}");
    }
}

// TEXT-23: in a heading, the part after the cursor starts a paragraph under it after one empty
// line.
#[test]
fn a_heading_goes_on_as_a_paragraph_under_it() {
    check(
        newline,
        &[
            ("# Title‸", "# Title\n\n‸"),
            ("# Ti‸tle", "# Ti\n\n‸tle"),
            ("## Title‸\nnext", "## Title\n\n‸\n\nnext"),
        ],
    );
}

// TEXT-24: at the end of the last row of a table, the cursor goes under the table after one
// empty line.
#[test]
fn the_end_of_a_table_leaves_the_table() {
    check(
        newline,
        &[
            (
                "| a | b |\n| - | - |\n| 1 | 2 |‸",
                "| a | b |\n| - | - |\n| 1 | 2 |\n\n‸",
            ),
            (
                "| a | b |\n| - | - |\n| 1 | 2 |‸\n\nnext",
                "| a | b |\n| - | - |\n| 1 | 2 |\n\n‸\n\nnext",
            ),
        ],
    );
}

// TEXT-25: in a later paragraph of an item, the next item comes after one empty line at the end
// of the paragraph; at any other place the paragraph splits inside the item.
#[test]
fn a_later_paragraph_of_an_item_splits_inside_the_item() {
    check(
        newline,
        &[
            ("- a\n\n  para‸", "- a\n\n  para\n\n- ‸"),
            ("1. a\n\n   para‸", "1. a\n\n   para\n\n2. ‸"),
            ("- a\n\n  pa‸ra", "- a\n\n  pa\n\n  ‸ra"),
            ("- a\n\n  one‸\n  two", "- a\n\n  one\n\n  ‸two"),
        ],
    );
}

// TEXT-26: in a code block, the front matter, HTML and a table row but the end of the last,
// both line ends start one new line.
#[test]
fn code_front_matter_html_and_table_rows_get_one_line_end() {
    for (before, after) in [
        ("```\nls‸\n```", "```\nls\n‸\n```"),
        ("```\n  ls‸\n```", "```\n  ls\n  ‸\n```"),
        ("```sh‸", "```sh\n‸\n```"),
        ("---\ntitle: a‸\n---", "---\ntitle: a\n‸\n---"),
        ("---\ntags:\n  - a‸\n---", "---\ntags:\n  - a\n‸\n---"),
        ("<div>‸", "<div>\n‸"),
        ("| a | b |‸\n| - | - |", "| a | b |\n‸\n| - | - |"),
        (
            "| a | b |\n| - | - |\n| 1 ‸| 2 |",
            "| a | b |\n| - | - |\n| 1 \n‸| 2 |",
        ),
    ] {
        assert_eq!(newline(before), after, "newline {before:?}");
        assert_eq!(line_end(before), after, "line_end {before:?}");
    }
}

// TEXT-8, TEXT-9: the next item, with the next number and an open box; in a list whose items an
// empty line parts, after an empty line; the tail of an item becomes the next item.
#[test]
fn items_go_on_in_write_mode() {
    check(
        newline,
        &[
            ("- a‸", "- a\n- ‸"),
            ("7. a‸", "7. a\n8. ‸"),
            ("- [x] a‸", "- [x] a\n- [ ] ‸"),
            ("- a\n\n- b‸", "- a\n\n- b\n\n- ‸"),
            ("- a ‸b", "- a \n- ‸b"),
            ("- ‸a", "- \n- ‸a"),
            ("- aa\n  bb‸", "- aa\n  bb\n- ‸"),
            ("- aa\n  b‸b", "- aa\n  b\n- ‸b"),
            ("- aa‸\n  bb", "- aa\n- ‸bb"),
            ("- aa\nbb‸", "- aa\nbb\n- ‸"),
        ],
    );
}

// TEXT-8, TEXT-9: on an empty item, the list ends with an empty line under it.
#[test]
fn an_empty_item_ends_the_list_in_write_mode() {
    check(
        newline,
        &[
            ("x\n- ‸", "x\n\n‸"),
            ("- a\n12. ‸", "- a\n\n‸"),
            ("- a\n\n- ‸", "- a\n\n‸"),
            ("- ‸", "‸"),
            ("- a\n- ‸\n- b", "- a\n\n‸\n\n- b"),
        ],
    );
}

// TEXT-12: a new line on a quote line starts a new paragraph of the quote: a line `>` and a line
// that starts with `> `; on an empty quote line, the quote ends with an empty line under it.
#[test]
fn quotes_part_their_paragraphs() {
    check(
        newline,
        &[
            ("> a‸", "> a\n>\n> ‸"),
            ("> a ‸b", "> a \n>\n> ‸b"),
            ("> ‸a", "> ‸\n>\n> a"),
            ("> aa‸\n> bb", "> aa\n>\n> ‸bb"),
            ("> a‸\n>\n> b", "> a\n>\n> ‸\n>\n> b"),
            ("> > a‸", "> > a\n> >\n> > ‸"),
            ("> a\n>\n> ‸", "> a\n\n‸"),
            ("> a\n> ‸", "> a\n\n‸"),
            ("> ‸", "‸"),
        ],
    );
}

// TEXT-27: when the cursor leaves an empty line that `write.newline` made, the empty lines that
// it made go, but the line of the cursor and one empty line between two lines of text that were
// not next to each other before.
#[test]
fn an_untouched_empty_line_goes_when_the_cursor_leaves() {
    let mut e = editor("one‸");
    e.newline();
    assert_eq!(shown(&e), "one\n\n‸");
    assert!(!e.leave_made_line(), "the cursor is still on the line");
    e.row = 1;
    assert!(e.leave_made_line());
    assert_eq!(shown(&e), "one\n‸");

    // One empty line stays between the paragraphs, as before the line end (#451).
    let mut e = editor("one‸\n\ntwo");
    e.newline();
    e.row = 4;
    assert!(e.leave_made_line());
    assert_eq!(shown(&e), "one\n\n‸two");

    let mut e = editor("one‸\n\ntwo");
    e.newline();
    e.row = 1;
    assert!(e.leave_made_line());
    assert_eq!(shown(&e), "one\n‸\ntwo");

    let mut e = editor("one\n‸\ntwo");
    e.newline();
    e.row = 3;
    assert!(e.leave_made_line());
    assert_eq!(shown(&e), "one\n‸\ntwo");

    // The empty lines of the user stay: only the lines that the line end added go.
    let mut e = editor("a\n‸\n\nb");
    e.newline();
    assert_eq!(shown(&e), "a\n\n‸\n\nb");
    e.row = 4;
    assert!(e.leave_made_line());
    assert_eq!(shown(&e), "a\n\n\n‸b");

    let mut e = editor("a‸\n\n\nb");
    e.newline();
    e.row = 5;
    assert!(e.leave_made_line());
    assert_eq!(shown(&e), "a\n\n\n‸b");

    // After the end of a list or a quote, one empty line keeps the next line out of it (#86).
    for (row, after) in [
        (1, "- a\n‸\nnext"),
        (3, "- a\n‸\nnext"),
        (4, "- a\n\n‸next"),
    ] {
        let mut e = editor("- a\n- ‸\nnext");
        e.newline();
        assert_eq!(shown(&e), "- a\n\n‸\n\nnext");
        e.row = row;
        assert!(e.leave_made_line());
        assert_eq!(shown(&e), after, "the cursor to row {row}");
    }
    for before in ["> a\n>\n> ‸\nnext", "1. a\n2. ‸\n\nnext"] {
        let mut e = editor(before);
        e.newline();
        e.row = 4;
        assert!(e.leave_made_line());
        let head = &before[..before.find('\n').expect("two lines")];
        assert_eq!(shown(&e), format!("{head}\n\n‸next"), "{before:?}");
    }
}

// TEXT-27: a line with a typed char, a line after another edit, and a line with no empty line
// beside it stay.
#[test]
fn a_touched_empty_line_stays() {
    let mut e = editor("one‸");
    e.newline();
    e.type_char('x');
    e.backspace();
    e.row = 0;
    assert!(!e.leave_made_line());
    assert_eq!(e.text(), "one\n\n");

    let mut e = editor("‸");
    e.newline();
    e.row = 0;
    assert!(!e.leave_made_line());
    assert_eq!(e.text(), "");
}
