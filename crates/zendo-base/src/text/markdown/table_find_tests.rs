//! The forms of a table that the reader finds (NOTE-47 to NOTE-50).
use super::{Finder, Model, Part, find};
use std::iter;

fn model(text: &str) -> Option<Model> {
    let lines: Vec<&str> = text.lines().collect();
    find(&lines[..], 0, false)
}

fn texts(m: &Model) -> Vec<Vec<String>> {
    (0..m.bands)
        .map(|r| {
            m.cells
                .iter()
                .filter(|c| c.row == r)
                .map(|c| c.text.join("\n"))
                .collect()
        })
        .collect()
}

// NOTE-47: a pipe table with no outer pipes.
#[test]
fn a_pipe_table_without_outer_pipes() {
    let m = model("Name  | Size\n:---- | ---:\na.md  |   12\nb.md  |    3\n\nafter | x")
        .expect("a table");
    assert_eq!(texts(&m), [["Name", "Size"], ["a.md", "12"], ["b.md", "3"]]);
    assert_eq!(m.align, ['l', 'r']);
    assert_eq!(
        m.parts,
        [Part::Band(0), Part::Head, Part::Band(1), Part::Band(2)],
        "a blank line ends it"
    );
}

// NOTE-47, NOTE-48: a simple table: the place of the head over its dashes aligns each column.
#[test]
fn a_simple_table_aligns_by_its_head() {
    let m = model("  Right Left     Center   Default\n------- ------ ---------- -------\n     12 12       12        12\n    123 123     123        123\n").expect("a table");
    assert_eq!(m.align, ['r', 'l', 'c', 'l']);
    assert_eq!(texts(&m)[2], ["123", "123", "123", "123"]);
    assert_eq!(m.head, 1);
}

// NOTE-47: a simple table with no head starts and ends with a row of dashes.
#[test]
fn a_simple_table_with_no_head() {
    let m = model("------- ------\n     12 12\n    123 123\n------- ------\n").expect("a table");
    assert_eq!((m.head, m.bands), (0, 2));
    assert_eq!(
        m.parts,
        [Part::Top, Part::Band(0), Part::Band(1), Part::Bottom]
    );
    assert_eq!(
        m.align,
        ['r', 'l'],
        "the first row aligns a table with no head"
    );
}

// NOTE-47: a multiline table: a row spans lines, a blank line ends a row, and the lines of a cell
// join into one paragraph.
#[test]
fn a_multiline_table_joins_the_lines_of_a_cell() {
    let src = "-----------------------------\n Key     What it does\n-------- --------------------\n `g d`   Go to the\n         definition.\n\n `g r`   The uses.\n-----------------------------\n";
    let m = model(src).expect("a table");
    assert_eq!(
        texts(&m),
        [
            ["Key", "What it does"],
            ["`g d`", "Go to the definition."],
            ["`g r`", "The uses."]
        ]
    );
    assert_eq!(
        m.parts,
        [
            Part::Top,
            Part::Band(0),
            Part::Head,
            Part::Band(1),
            Part::Band(1),
            Part::Gap,
            Part::Band(2),
            Part::Bottom
        ]
    );
    let open = src.lines().take(7).collect::<Vec<_>>().join("\n");
    assert!(model(&open).is_none(), "with no closing row it is no table");
}

// NOTE-47: a multiline table with no head.
#[test]
fn a_multiline_table_with_no_head() {
    let m = model(
        "-------- --------\n one     two\n         lines\n\n three   four\n-------- --------\n",
    )
    .expect("a table");
    assert_eq!(texts(&m), [["one", "two lines"], ["three", "four"]]);
    assert_eq!(m.head, 0);
}

// NOTE-47, NOTE-48: a grid table: a head over `=`, a list in a cell, colons that align.
#[test]
fn a_grid_table_with_blocks_in_a_cell() {
    let m = model("+-------+------------------+\n| Key   | What it does     |\n+:======+=================:+\n| `g d` | - the definition |\n|       | - also `F12`     |\n+-------+------------------+\n").expect("a table");
    assert_eq!((m.head, m.bands, m.cols), (1, 2, 2));
    assert_eq!(m.align, ['l', 'r']);
    let list = m
        .cells
        .iter()
        .find(|c| c.row == 1 && c.col == 1)
        .expect("the cell");
    assert!(
        list.blocks && list.text == ["- the definition", "- also `F12`"],
        "{list:?}"
    );
    assert_eq!(
        m.parts,
        [
            Part::Top,
            Part::Band(0),
            Part::Head,
            Part::Band(1),
            Part::Band(1),
            Part::Bottom
        ]
    );
}

// NOTE-47: a cell of a grid table spans columns and rows, as in pandoc 3.
#[test]
fn a_grid_cell_spans_columns_and_rows() {
    let src = "+-------------+-------+------+\n| Property            | Earth |\n+=============+=======+======+\n|             | min   | -89  |\n| Temperature +-------+------+\n|             | max   | 56   |\n+-------------+-------+------+\n";
    let m = model(src).expect("a table");
    let cell = |r: usize, c: usize| {
        m.cells
            .iter()
            .find(|x| x.row == r && x.col == c)
            .expect("a cell")
    };
    assert_eq!(
        (cell(0, 0).cols, cell(0, 0).text.join(" ")),
        (2, "Property".to_string())
    );
    assert_eq!(
        (cell(1, 0).rows, cell(1, 0).text.join(" ")),
        (2, "Temperature".to_string())
    );
    assert_eq!(cell(2, 1).text, ["max"]);
    assert_eq!(
        m.parts[4],
        Part::Gap,
        "the line of a border that a cell crosses"
    );
}

// NOTE-47: a grid whose cells are no rectangles is no table.
#[test]
fn a_broken_grid_is_no_table() {
    assert!(
        model("+---+---+\n| a   b |\n+---+   +\n| c | d |\n+---+---+\n").is_none(),
        "an L of units"
    );
    assert!(
        model("+---+---+\n| a | b |\n+---+---+\n| c | d |\n").is_some(),
        "the table ends at its last border"
    );
    assert!(model("+---+\n| a |\n").is_none());
}

// NOTE-49: a caption right before or after a table, also with a blank line between.
#[test]
fn a_caption_before_or_after() {
    let m = model("Table: Keys\n\n| a | b |\n|---|---|\n| 1 | 2 |").expect("a table");
    assert_eq!(
        (m.caption.as_deref(), &m.parts[..2]),
        (Some("Keys"), &[Part::Caption, Part::Skip][..])
    );
    let m = model("| a | b |\n|---|---|\n| 1 | 2 |\n\n: The keys\nof the pane").expect("a table");
    assert_eq!(m.caption.as_deref(), Some("The keys of the pane"));
    assert_eq!(&m.parts[3..], [Part::Skip, Part::Caption, Part::Caption]);
    let m = model("| a | b |\n|---|---|\n\n\n: far").expect("a table");
    assert_eq!(m.caption, None, "two blank lines are not right after");
}

// NOTE-50: a row of dashes with one group is no table: a heading underline or a rule; and a simple
// table needs two columns.
#[test]
fn one_group_of_dashes_is_no_table() {
    for src in [
        "Title\n-----\ntext",
        "-----\n\ntext",
        "a\n- - -\nb",
        "Head\n-----\nrow\n",
        "------\nrow\n------\n",
        "text\n\n---\n",
    ] {
        assert!(model(src).is_none(), "{src:?}");
    }
    assert!(find(&["Title", "-----", "text"][..], 0, false).is_none());
}

// NOTE-47 (finding 1): a head and its row of dashes with no row under them is a table with no
// body, at the end of the text, before a blank line and before a fence; no panic.
#[test]
fn a_head_with_no_body_is_a_table() {
    for src in [
        "Name  Size\n----  ----",
        "Name  Size\n----  ----\n\nafter",
        "Name  Size\n----  ----\n```\ncode\n```",
    ] {
        let m = model(src).unwrap_or_else(|| panic!("a table: {src:?}"));
        assert_eq!(
            (m.parts.as_slice(), m.bands),
            (&[Part::Band(0), Part::Head][..], 1),
            "{src:?}"
        );
    }
}

// NOTE-47 (finding 2): a code fence or a heading is no head of a table, also over a row of dashes
// of two groups.
#[test]
fn a_fence_or_a_heading_is_no_head() {
    for src in [
        "```\n------- ------\n12 12\n------- ------\n```",
        "# Title\n----- -----\nrow",
        "-------\n```\n--- ---\nrow\n-------",
    ] {
        assert!(model(src).is_none(), "{src:?}");
    }
}

// NOTE-47 (finding 5): a row of dashes closes a multiline table only before a blank line or the
// end, as pandoc reads it: a simple table further down takes no prose into a multiline table.
#[test]
fn a_closing_row_stands_before_a_blank_line() {
    let src =
        "---\nName  Size\n----  ----\na     1\n\nSome prose.\n\nOther  Col\n-----  ---\nx      y";
    assert!(model(src).is_none(), "no multiline table from the rule");
    let lines: Vec<&str> = src.lines().collect();
    assert_eq!(
        find(&lines[..], 1, false).map(|m| m.parts.len()),
        Some(3),
        "the simple table under the rule"
    );
}

// NOTE-47 (finding 12): a head with outer pipes over a separator with none is a pipe table.
#[test]
fn a_separator_with_no_outer_pipes_under_a_head_with_them() {
    let m = model("| a | b |\n---|---|\n| 1 | 2 |").expect("a table");
    assert_eq!(texts(&m), [["a", "b"], ["1", "2"]]);
}

// NOTE-47 (finding 13): a line of a row of a multiline table that starts with `#` is a line of the
// row, no heading.
#[test]
fn a_hash_in_a_multiline_row_is_text() {
    let m =
        model("-------- --------\n one     two\n #x      y\n\n three   four\n-------- --------")
            .expect("a table");
    assert_eq!(texts(&m), [["one #x", "two y"], ["three", "four"]]);
}

// NOTE-47, NOTE-48 (finding 7): the columns of a simple and of a grid table count cells of the
// screen, as pandoc does: a wide char takes two.
#[test]
fn wide_chars_take_two_columns() {
    let m = model("名前  サイズ\n----  ------\nあ    12").expect("a simple table");
    assert_eq!(texts(&m), [["名前", "サイズ"], ["あ", "12"]]);
    let m = model("+------+----+\n| 名前 | a  |\n+------+----+\n| x    | 😀 |\n+------+----+")
        .expect("a grid table");
    assert_eq!(texts(&m), [["名前", "a"], ["x", "😀"]]);
}

// BUDGET-1 (finding 9): a large grid that is no table reads each of its lines once at most as the
// start of a grid, not once for each of its borders.
#[test]
fn a_broken_grid_is_read_once() {
    let mut lines = vec!["+---+---+".to_string()];
    for _ in 0..100 {
        lines.extend(["| a | b |".to_string(), "+---+---+".to_string()]);
    }
    lines.extend(["| a   b |", "+---+   +", "| c | d |", "+---+---+"].map(str::to_string));
    let before = super::super::table_grid::grids();
    let mut finder = Finder::default();
    assert!((0..lines.len()).all(|i| finder.find(&lines[..], i, false).is_none()));
    assert!(
        super::super::table_grid::grids() - before <= 1,
        "{} reads",
        super::super::table_grid::grids() - before
    );
}

// BUDGET-1, NOTE-49: the caption under a table reads a run of grid borders in its paragraph once at
// most as the start of a grid, not once for each of its lines.
#[test]
fn a_broken_grid_under_a_caption_is_read_once() {
    let lines: Vec<String> = ["|a|", "|-|", "Table: x"]
        .map(str::to_string)
        .into_iter()
        .chain(iter::repeat_n("+------+".to_string(), 200))
        .collect();
    let before = super::super::table_grid::grids();
    let m = find(&lines[..], 0, false).expect("a table with its caption");
    assert_eq!(m.parts.len(), lines.len(), "the caption takes the borders");
    let reads = super::super::table_grid::grids() - before;
    assert!(reads <= 2, "{reads} reads");
}

// DOC-15, NOTE-47 (finding 4): a multiline table that no row closes holds no lines: a stray row of
// dashes keeps the blocks after its paragraph.
#[test]
fn an_open_multiline_table_holds_no_lines() {
    let lines = [
        "-------- --------",
        " one     two",
        "",
        " three   four",
        "",
        "",
        "after",
    ];
    assert!(find(&lines[..], 0, false).is_none());
}

// NOTE-45, BUDGET-1 (critic B, C): a multiline or a headless table whose closing row is more than
// 256 lines below its top is no table: the read of a stray row of dashes stops there.
#[test]
fn a_table_closes_within_256_lines_of_its_top() {
    let table = |rows: usize| {
        iter::once("------- ------".to_string())
            .chain((0..rows).map(|i| format!("  {i:<5} x")))
            .chain(["------- ------".to_string()])
            .collect::<Vec<_>>()
    };
    assert!(
        find(&table(255)[..], 0, false).is_some(),
        "the closing row 256 lines below the top"
    );
    assert!(find(&table(256)[..], 0, false).is_none(), "257 lines below");
    let mut multi = vec![
        "-----------".to_string(),
        " Key   What".to_string(),
        "------ ----".to_string(),
    ];
    multi.extend((0..300).map(|i| format!(" {i:<5} x")));
    multi.push("-----------".into());
    assert!(find(&multi[..], 0, false).is_none());
}
