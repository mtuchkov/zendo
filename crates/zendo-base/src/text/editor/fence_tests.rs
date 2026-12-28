use super::{Editor, Since};

fn at_end(text: &str) -> Editor {
    let mut e = Editor::new(text);
    e.move_to_end();
    e
}

// TEXT-7: Enter after an opening fence puts the cursor on a new line and closes the fence under it.
#[test]
fn enter_after_an_opening_fence_closes_it() {
    for (open, close) in [
        ("```", "```"),
        ("```rust", "```"),
        ("  ```sh", "  ```"),
        ("~~~", "~~~"),
        ("````md", "````"),
    ] {
        let mut e = at_end(&format!("text\n{open}"));
        e.enter(true);
        assert_eq!(
            e.text(),
            format!("text\n{open}\n{}\n{close}", indent_of(open)),
            "{open:?}"
        );
        assert_eq!((e.row, e.col), (2, indent_of(open).len()), "{open:?}");
    }
}

fn indent_of(s: &str) -> String {
    s.chars().take_while(|c| *c == ' ').collect()
}

// TEXT-7: a fence that closes a block, or that has a closing fence already, gets no new fence.
#[test]
fn a_closed_fence_gets_no_second_close() {
    let mut e = at_end("```\ncode\n```");
    e.enter(true);
    assert_eq!(e.text(), "```\ncode\n```\n");
    let mut e = Editor::new("```\n```");
    e.row = 0;
    e.end();
    e.enter(true);
    assert_eq!(e.text(), "```\n\n```");
}

// TEXT-7: inside a code block, Enter keeps the indent and does not go on with a list.
#[test]
fn inside_a_code_block_enter_keeps_the_indent() {
    let mut e = Editor::new("```\n    - x\n```");
    e.row = 1;
    e.end();
    assert!(e.in_fence());
    e.enter(true);
    assert_eq!(e.text(), "```\n    - x\n    \n```");
}

// TEXT-6: the code key on a selection of whole lines puts fences around them; again takes them away.
#[test]
fn code_on_lines_puts_fences_around_them() {
    let mut e = Editor::new("a\nb\nc");
    e.anchor = Some((0, 0));
    (e.row, e.col) = (1, 1);
    e.wrap_code();
    assert_eq!(e.text(), "```\na\nb\n```\nc");
    e.anchor = Some((0, 0));
    (e.row, e.col) = (3, 3);
    e.wrap_code();
    assert_eq!(e.text(), "a\nb\nc");
}

// TEXT-6 (A6R-13): the code key on two fences with no line between them takes them away: the
// cursor goes to the end of the line before them, or to the start of the text, and a text of only
// the two fences becomes one empty line.
#[test]
fn code_on_two_fences_with_nothing_between_takes_them_away() {
    for (text, anchor, after, cursor) in [
        ("```\n```\n\n\n", (1, 2), "\n\n", (0, 0)),
        ("```\n```", (1, 3), "", (0, 0)),
        ("```\n```\nafter", (1, 3), "after", (0, 0)),
        ("one\n```\n```\ntwo", (2, 3), "one\ntwo", (0, 3)),
    ] {
        let mut e = Editor::new(text);
        let r1 = text.split('\n').position(|l| l == "```").expect("a fence");
        e.anchor = Some(anchor);
        (e.row, e.col) = (r1, 0);
        let (old, v) = (e.lines.clone(), e.version());
        e.wrap_code();
        assert_eq!(e.text(), after, "{text:?}");
        assert_eq!(
            e.lines.len(),
            after.split('\n').count(),
            "{text:?}: a line for each line of the text"
        );
        // DOC-7: the lines that the change names as the same are the same.
        let Since { same, after } = e.touched_since(v).expect("the change is known");
        assert!(
            old[..same] == e.lines[..same]
                && old[old.len() - after..] == e.lines[e.lines.len() - after..],
            "{text:?}: {same} {after}"
        );
        assert_eq!((e.row, e.col), cursor, "{text:?}");
        assert!(e.anchor.is_none(), "{text:?}: no selection");
    }
}

// TEXT-5: the code key in one line marks the selection or the word with backticks.
#[test]
fn code_in_a_line_marks_backticks() {
    let mut e = Editor::new("call run now");
    e.col = 6;
    e.wrap_code();
    assert_eq!(e.text(), "call `run` now");
    e.col = 7;
    e.wrap_code();
    assert_eq!(e.text(), "call run now");
}

// FILES-23 (C32, S81-52): Enter at the start of an indented line of code, or inside its indent,
// moves the line down with its indent as it is: the new line gets only the indent before the
// cursor. The same holds in a code block of prose, whose rule has no ID yet.
#[test]
fn enter_in_the_indent_of_code_keeps_the_indent_once() {
    for (prose, text, row) in [
        (false, "fn one() {}\n    fn two() {", 1),
        (true, "```\n    fn two() {\n```", 1),
    ] {
        for col in [0, 2, 4] {
            let mut e = Editor::new(text);
            (e.row, e.col) = (row, col);
            e.enter(prose);
            let lines: Vec<String> = e.text().lines().map(str::to_string).collect();
            assert_eq!(
                (lines[row].as_str(), lines[row + 1].as_str()),
                (&"    "[..col], "    fn two() {"),
                "Enter at column {col}, prose {prose}"
            );
            assert_eq!(
                (e.row, e.col),
                (row + 1, col),
                "the cursor before the text of the line"
            );
        }
    }
}

// FILES-23 (S81-51): a new line in code gets the indent of the line before it as it is: a tab stays
// a tab, as a recipe of a Makefile needs.
#[test]
fn enter_keeps_a_tab_indent() {
    let mut e = Editor::new("all:\n\techo hi");
    (e.row, e.col) = (1, "\techo hi".chars().count());
    e.enter(false);
    e.insert('x');
    assert_eq!(e.text(), "all:\n\techo hi\n\tx");
    let mut inside = Editor::new("\t\tfn two() {");
    (inside.row, inside.col) = (0, 1);
    inside.enter(false);
    assert_eq!(
        inside.text(),
        "\t\n\t\tfn two() {",
        "Enter inside a tab indent"
    );
}

// TEXT-7, NOTE-54: a fence of four backticks that only a shorter fence follows opens a block that no
// fence closes: Enter at its end puts the closing fence of four under it.
#[test]
fn a_fence_that_only_a_shorter_fence_follows_gets_its_close() {
    let mut e = Editor::new("````md\n```");
    e.row = 0;
    e.col = e.len(0);
    e.enter(true);
    assert_eq!(e.text(), "````md\n\n````\n```");
}

// TEXT-8, TEXT-10, NOTE-54: a line after a fence of another char, or of a shorter fence, in a block
// is in the block.
#[test]
fn a_line_after_an_inner_fence_is_in_the_block() {
    for text in ["````\n```\ncode", "```\n~~~\ncode", "~~~\n```\ncode"] {
        let e = at_end(text);
        assert!(e.in_fence(), "{text:?}");
    }
    assert!(
        !at_end("~~~\ncode\n~~~~\nprose").in_fence(),
        "a longer fence closes"
    );
}
