use super::Editor;

fn typed(text: &str, width: usize) -> Editor {
    let mut e = Editor::new(text);
    e.move_to_end();
    while e.hard_wrap(width) {}
    e
}

// NOTE-29: a line longer than the text column breaks at a word; read mode joins it again.
#[test]
fn a_long_line_breaks_at_a_word() {
    let e = typed("one two three four five six", 14);
    assert_eq!(e.lines, vec!["one two three", "four five six"]);
    assert_eq!(
        (e.row, e.col),
        (1, 13),
        "the cursor stays after the last char"
    );
}

#[test]
fn list_items_and_quotes_go_on_under_their_marker() {
    assert_eq!(
        typed("- an item with words", 12).lines,
        vec!["- an item", "  with words"]
    );
    assert_eq!(
        typed("> a quote with words", 12).lines,
        vec!["> a quote", "> with words"]
    );
}

#[test]
fn headings_tables_and_code_keep_their_length() {
    assert_eq!(typed("# a long heading of words", 10).lines.len(), 1);
    assert_eq!(typed("| a | long | table | row |", 10).lines.len(), 1);
    assert_eq!(typed("```\nlet a_long_line = of code;", 10).lines.len(), 2);
}

#[test]
fn a_line_does_not_start_with_a_block_marker() {
    let e = typed("see the list - item", 15);
    assert!(!e.lines[1].starts_with("- "), "{:?}", e.lines);
}

// NOTE-29, NOTE-47: a row of each form of table keeps its length, also a line of a row of a
// multiline or a grid table that has no pipe at its start.
#[test]
fn the_rows_of_each_form_of_table_keep_their_length() {
    let simple = "Name    Size\n------- -----\na long row of words  12";
    assert_eq!(typed(simple, 12).lines.len(), 3, "a simple table");
    let multi = "-------- --------\n one     two\n         a long line of words";
    assert_eq!(
        typed(multi, 12).lines.len(),
        3,
        "a multiline table that is not closed yet"
    );
    let pipe = "a | b\n--|--\none two three | four five six";
    assert_eq!(
        typed(pipe, 12).lines.len(),
        3,
        "a pipe table with no outer pipes"
    );
    assert!(
        typed("text\n\nthe end of a long paragraph of words", 12)
            .lines
            .len()
            > 3,
        "prose still breaks"
    );
}

// NOTE-29 (findings 4, 8, critic D): a row of dashes of two groups keeps its length before its table
// is whole, and so do the head lines under a top rule, which have columns; prose under a rule, under
// front matter or under a stray row of dashes breaks.
#[test]
fn a_row_of_dashes_and_the_head_under_a_rule_keep_their_length() {
    assert_eq!(
        typed("------- ------- -------", 10).lines.len(),
        1,
        "a row of dashes"
    );
    assert_eq!(
        typed("-----------\n Key     a long head line of words", 12)
            .lines
            .len(),
        2,
        "a head under a top rule"
    );
    assert!(
        typed("text\n\n---\nthe end of a long paragraph of words", 12)
            .lines
            .len()
            > 5,
        "prose under a rule breaks"
    );
    assert!(
        typed(
            "---\ntitle: x\n---\nthe end of a long paragraph of words",
            12
        )
        .lines
        .len()
            > 4,
        "prose under front matter breaks"
    );
    assert!(
        typed("--- ---\n\nthe end of a long paragraph of words", 12)
            .lines
            .len()
            > 3,
        "prose after a blank line breaks"
    );
}

// NOTE-29, NOTE-54: a line of code keeps its length in a block of tildes, and after a fence of three
// backticks in a block of four, as read mode shows it as code.
#[test]
fn code_in_each_form_of_fence_keeps_its_length() {
    assert_eq!(typed("~~~\nlet a_long_line = of code;", 10).lines.len(), 2);
    assert_eq!(
        typed("````\n```\nlet a_long_line = of code;", 10)
            .lines
            .len(),
        3
    );
}

// NOTE-29, NOTE-54: a break makes no line that starts with a fence of tildes, which would open a
// code block to the end of the note.
#[test]
fn a_break_makes_no_fence_of_tildes() {
    let e = typed("use the mark ~~~ for a fence", 13);
    assert!(e.lines.len() > 1, "{:?}", e.lines);
    assert!(
        e.lines[1..]
            .iter()
            .all(|l| !l.trim_start().starts_with("~~~")),
        "{:?}",
        e.lines
    );
}
