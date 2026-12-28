//! The drawing of each form of table (NOTE-46 to NOTE-51).
use super::{Mark, Row};
use crate::core::shared::row_span as write_rows;
use crate::text::ink::Hue;
use crate::text::markdown::Inked;
use crate::text::markdown::blocks;
use crate::text::markdown::inked;
use crate::text::markdown::inked_live;
use crate::text::markdown::kept::Kept;
use crate::text::markdown::plain;
use crate::text::markdown::split::inked_blocks;
use proptest::prelude::{
    ProptestConfig, Strategy, prop_assert, prop_assert_eq, prop_oneof, proptest,
};
use proptest::{collection, option, sample, string};
use std::iter;

const PIPE: &str = "Name  | Size | Kind\n:---- | ---: | :--:\na.md  |   12 | note\nb.md  |    3 | spec\nc.md  |    7 | plan";
const SIMPLE: &str = "  Right Left     Center\n------- ------ ----------\n     12 12       12\n    123 123     123\n      1 1        1";
const MULTILINE: &str = "------------------------------------\n Key     Pane     What it does\n-------- -------- ------------------\n `g d`   code     Go to the\n                  definition.\n\n `g r`   code     The uses.\n\n `K`     code     The type.\n------------------------------------";
const GRID: &str = "+--------+--------+-------------------+\n| Key    | Pane   | What it does      |\n+========+========+===================+\n| `g d`  | code   | - the definition  |\n|        |        | - also `F12`      |\n+--------+--------+-------------------+\n| `g r`  | code   | the uses          |\n+--------+--------+-------------------+\n| in every pane   | the same keys     |\n+--------+--------+-------------------+";

fn rows(src: &str, width: usize) -> Inked {
    inked(&plain(src), width, false)
}

fn text(r: &Inked) -> Vec<String> {
    r.lines.iter().map(|l| l.text.clone()).collect()
}

/// Whether the row has the stripe background: a piece of inline code keeps its own.
fn striped(row: &Row) -> bool {
    row.inks.iter().any(|(_, _, ink)| ink.bg == Hue::Stripe)
}

/// The rows of a table in `rows` from its top border to its bottom border.
fn table(r: &Inked) -> Vec<Row> {
    let top = r
        .lines
        .iter()
        .position(|l| l.text.starts_with('┌'))
        .expect("a top border");
    let bottom = r
        .lines
        .iter()
        .position(|l| l.text.starts_with('└'))
        .expect("a bottom border");
    r.lines[top..=bottom].to_vec()
}

// NOTE-46, NOTE-47: a pipe table with no outer pipes, a simple table, a multiline table and a grid
// table with a list in a cell and a cell that spans two columns, each with three columns, render 80
// columns wide with solid borders, three columns and striped body rows; the list shows in its cell,
// and the spanned cell takes the width of two columns.
#[test]
fn each_pandoc_table_renders_with_borders() {
    let note = [PIPE, SIMPLE, MULTILINE, GRID].join("\n\n");
    let r = rows(&note, 80);
    let all = text(&r);
    let tops: Vec<usize> = all
        .iter()
        .enumerate()
        .filter(|(_, l)| l.starts_with('┌'))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(tops.len(), 4, "four tables: {all:#?}");
    for top in tops {
        let end = top
            + all[top..]
                .iter()
                .position(|l| l.starts_with('└'))
                .expect("a bottom");
        let t = &r.lines[top..=end];
        let w = t[0].width();
        assert!(
            w <= 80 && t.iter().all(|l| l.width() == w),
            "solid borders that fit: {all:#?}"
        );
        assert_eq!(
            t[0].text.matches('┬').count(),
            2,
            "three columns: {}",
            t[0].text
        );
        assert!(
            t[2].text.starts_with('├'),
            "a rule under the head: {all:#?}"
        );
        let body: Vec<&Row> = t[3..t.len() - 1].iter().collect();
        assert!(
            body.iter().any(|l| striped(l)) && body.iter().any(|l| !striped(l)),
            "striped body rows at {top}: {:?}",
            body.iter()
                .map(|l| (&l.text, striped(l)))
                .collect::<Vec<_>>()
        );
    }
    assert!(
        all.iter().any(|l| l.contains("│ • the definition")),
        "the list in its cell: {all:#?}"
    );
    let head = all
        .iter()
        .rev()
        .find(|l| l.contains("What it does") && l.contains("Pane"))
        .expect("the head of the grid");
    let spanned = all
        .iter()
        .find(|l| l.contains("in every pane"))
        .expect("the spanned cell");
    let bars = |l: &str| {
        l.chars()
            .enumerate()
            .filter(|(_, c)| *c == '│')
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        bars(spanned),
        [bars(head)[0], bars(head)[2], bars(head)[3]],
        "the cell takes two columns: {spanned}\n{head}"
    );
}

// NOTE-48: the colons of a pipe table and the place of the head of a simple table align columns.
#[test]
fn the_columns_align_as_pandoc_aligns_them() {
    let all = text(&rows(SIMPLE, 80));
    let row = all.iter().find(|l| l.contains("123")).expect("a row");
    assert_eq!(
        row, "│   123 │ 123  │  123   │",
        "right, left and center: {all:#?}"
    );
}

// NOTE-49: a caption shows under the table in the dim color, before or after the table.
#[test]
fn a_caption_shows_under_the_table_dim() {
    for src in [
        "Table: The keys\n\n| a | b |\n|---|---|\n| 1 | 2 |",
        "| a | b |\n|---|---|\n| 1 | 2 |\n\n: The keys",
    ] {
        let r = rows(src, 40);
        let last = r.lines.last().expect("rows");
        assert_eq!(last.text, "The keys", "{:#?}", text(&r));
        assert!(
            last.inks
                .iter()
                .filter(|(a, b, _)| a < b)
                .all(|(_, _, ink)| ink.fg == Hue::Dim),
            "{last:?}"
        );
        assert!(
            r.lines[r.lines.len() - 2].text.starts_with('└'),
            "{:#?}",
            text(&r)
        );
    }
}

// NOTE-50: a heading underline, a rule and a simple table of one column stay what they are.
#[test]
fn dashes_of_one_group_stay_what_they_are() {
    for src in [
        "Title\n-----\ntext",
        "text\n\n-----\n\nmore",
        "Head\n-----\nrow",
    ] {
        assert!(
            text(&rows(src, 40)).iter().all(|l| !l.contains('┌')),
            "{src:?}"
        );
    }
}

// NOTE-51, NOTE-30: in write mode the row of a grid table with the cursor shows all its source
// lines; the rest of the table keeps its borders.
#[test]
fn write_mode_shows_the_whole_row_of_a_grid_as_source() {
    let src = plain(GRID);
    let r = inked_live(&src, 80, Some(4));
    let all = text(&r);
    assert!(
        all.contains(&GRID.lines().nth(3).expect("a line").to_string())
            && all.contains(&GRID.lines().nth(4).expect("a line").to_string()),
        "{all:#?}"
    );
    assert!(
        all[0].starts_with('┌') && all.iter().any(|l| l.starts_with('│') && l.contains("g r")),
        "the rest keeps its borders: {all:#?}"
    );
    assert_eq!(r.starts[r.rows[3]], Some((3, 0)));
    assert_eq!(r.starts[r.rows[4]], Some((4, 0)));
}

// NOTE-51: in a multiline table every line of the row with the cursor shows as source.
#[test]
fn write_mode_shows_the_whole_row_of_a_multiline_table_as_source() {
    let r = inked_live(&plain(MULTILINE), 80, Some(3));
    let all = text(&r);
    for k in [3, 4] {
        assert!(
            all.contains(&MULTILINE.lines().nth(k).expect("a line").to_string()),
            "line {k}: {all:#?}"
        );
    }
    assert!(
        all.iter().any(|l| l.starts_with('│') && l.contains("g r"))
            && all.iter().any(|l| l.starts_with('└')),
        "{all:#?}"
    );
}

// NOTE-47, DOC-15: a table is one block, also a multiline table with blank lines and a caption
// after a blank line; the blocks render as the whole note.
#[test]
fn a_table_is_one_block() {
    let note = format!("Before.\n\n{MULTILINE}\n\nTable: The keys\n\nAfter.");
    let src = plain(&note);
    assert_eq!(blocks(&src), [0..2, 2..15, 15..16]);
    let (whole, parts) = (inked(&src, 60, false), inked_blocks(&src, 60, false));
    assert_eq!((text(&whole), whole.rows), (text(&parts), parts.rows));
}

// NOTE-46: a table in a cell of a grid table, and a table too narrow for the pane, render with no
// row wider than the pane.
#[test]
fn a_table_never_gets_wider_than_the_pane() {
    let r = rows(GRID, 30);
    assert!(r.lines.iter().all(|l| l.width() <= 30), "{:#?}", text(&r));
    assert!(table(&r).iter().all(|l| l.width() == r.lines[0].width()));
}

/// The rows of `text` that a `Kept` gives after it took `before` and then `text`, and the rows that
/// a new `Kept` gives for `text`: an edit renders as the whole text (DOC-7, DOC-16).
fn edited(before: &str, text: &str, width: usize) -> (Vec<String>, Vec<String>) {
    let mut k = Kept::new(false);
    k.update(&plain(before), width, None);
    k.update(&plain(text), width, None);
    let mut fresh = Kept::new(false);
    fresh.update(&plain(text), width, None);
    (k.text(), fresh.text())
}

// NOTE-47 (finding 1): a head with its row of dashes and no body renders as a table with borders.
#[test]
fn a_head_with_no_body_renders() {
    let all = text(&rows("Name  Size\n----  ----", 40));
    assert_eq!(
        all,
        ["┌──────┬──────┐", "│ Name │ Size │", "└──────┴──────┘"]
    );
}

// NOTE-47 (findings 2, 11): a fence over a row of dashes stays a fence: the note after it is no
// code, and the blocks render as the whole note.
#[test]
fn a_fence_over_dashes_stays_a_fence() {
    let src = plain("```\n------- ------\n12 12\n------- ------\n```\n\nafter");
    let r = inked(&src, 40, false);
    let after = r.rows[6];
    assert!(!r.code[after], "{:#?}", text(&r));
    let head = plain("-------\n```\n--- ---\nrow\n-------\n\nafter");
    assert_eq!(
        text(&inked(&head, 40, false)),
        text(&inked_blocks(&head, 40, false))
    );
}

// DOC-7, DOC-16, NOTE-49 (finding 3): a separator typed under a head below a caption and a blank
// line renders the table with its caption, as the whole note does.
#[test]
fn a_table_completed_under_its_caption_renders_as_the_whole() {
    let (k, fresh) = edited(
        "Table: Keys\n\n| a | b |\n| 1 | 2 |",
        "Table: Keys\n\n| a | b |\n|---|---|\n| 1 | 2 |",
        40,
    );
    assert_eq!(k, fresh);
    assert_eq!(k.last().map(String::as_str), Some("Keys"));
}

// DOC-7, DOC-16, NOTE-47 (finding 4): the row that closes a multiline table with blank lines in it
// renders the table, as the whole note does, though the open table held no lines.
#[test]
fn a_multiline_table_closed_later_renders_as_the_whole() {
    let open = "Before.\n\n-------- --------\n one     two\n\n three   four\n\n five    six";
    let (k, fresh) = edited(open, &format!("{open}\n-------- --------"), 40);
    assert_eq!(k, fresh);
    assert!(k.iter().any(|l| l.starts_with('┌')), "{k:#?}");
    let (k, fresh) = edited(&format!("{open}\n-------- --------"), open, 40);
    assert_eq!(k, fresh, "and the table goes when the row goes");
}

// NOTE-45, DOC-16 (critic B): the closing row typed at the bound of 256 lines below the top, and
// one line past it, renders as the whole note: a table from the top in the first case, none in
// the second.
#[test]
fn a_closing_row_at_the_bound_renders_as_the_whole() {
    for rows in [255, 256] {
        let open = iter::once("------- ------".to_string())
            .chain((0..rows).map(|i| format!("  {i:<5} x")))
            .collect::<Vec<_>>()
            .join("\n");
        let (k, fresh) = edited(&open, &format!("{open}\n------- ------"), 30);
        assert_eq!(k, fresh, "{rows} rows");
        assert_eq!(
            k[0].starts_with('┌'),
            rows == 255,
            "a table from the top: {rows} rows"
        );
    }
}

// DOC-15, BUDGET-1 (finding 4): a stray row of dashes, or a rule over a simple table, holds no
// section in one block.
#[test]
fn a_stray_row_of_dashes_holds_no_section() {
    let src = plain("--- ---\ntext\n\nmore text\n\nthe end");
    assert_eq!(blocks(&src), [0..3, 3..5, 5..6]);
    let src = plain("text\n\n---\nName  Size\n----  ----\na     1\n\nprose\n\nmore");
    assert_eq!(blocks(&src), [0..2, 2..7, 7..9, 9..10]);
}

// NOTE-46 (finding 6): a cell of blocks narrower than ten columns keeps all its text.
#[test]
fn a_narrow_cell_of_blocks_keeps_its_text() {
    let grid = "+----+---------------------------------+\n| a  | - alpha beta gamma delta epsilon |\n|    | - zeta                           |\n+----+---------------------------------+";
    let all = text(&rows(grid, 16));
    let cell: String = all
        .iter()
        .filter_map(|l| l.split('│').nth(2))
        .collect::<String>()
        .split_whitespace()
        .collect();
    assert_eq!(cell, "•alphabetagammadeltaepsilon•zeta", "{all:#?}");
}

// NOTE-30, NOTE-51 (finding 10): in write mode the borders around the row of a grid with the cursor
// show as source too, so that the cursor reaches them; a caption before the table and the blank
// line after it are rows with their start.
#[test]
fn write_mode_reaches_each_line_of_a_table() {
    let r = inked_live(&plain(GRID), 80, Some(6));
    for k in [5, 6, 7] {
        assert!(
            r.starts.contains(&Some((k, 0))),
            "line {k}: {:#?}",
            text(&r)
        );
    }
    let caption = plain("Table: Keys\n\n| a | b |\n|---|---|\n| 1 | 2 |");
    let r = inked_live(&caption, 40, Some(0));
    assert!(r.starts.contains(&Some((1, 0))), "{:#?}", text(&r));
}

/// The starts of the rows of `r` in order, as write mode reads them, with the span of the row that
/// holds the source position `pos` (NOTE-32).
fn span_of(src: &[(String, Mark)], r: &Inked, pos: (usize, usize)) -> (Vec<(usize, usize)>, usize) {
    let starts: Vec<(usize, (usize, usize), usize)> = r
        .starts
        .iter()
        .enumerate()
        .filter_map(|(row, s)| s.map(|s| (row, s, 0)))
        .collect();
    let lines: Vec<String> = src.iter().map(|l| l.0.clone()).collect();
    let spans = write_rows::spans(&lines, 0, &starts, &r.rows);
    let k = write_rows::cursor_span(&spans, pos).expect("a span");
    (starts.iter().map(|s| s.1).collect(), spans[k].row)
}

// NOTE-30, NOTE-32, NOTE-49 (critic A): with a caption before the table, the starts of the rows go
// in the order of the source, and the cursor in a row of the table is on the row of that row, not
// on the caption under the table; the caption line starts at the top border.
#[test]
fn a_caption_before_a_table_keeps_the_starts_in_order() {
    let src = plain("Table: Keys\n\n| a | b |\n|---|---|\n| 1 | 2 |");
    let r = inked_live(&src, 40, None);
    let (starts, row) = span_of(&src, &r, (4, 2));
    assert!(
        starts.windows(2).all(|w| w[0] < w[1]),
        "{starts:?}: {:#?}",
        text(&r)
    );
    assert_eq!(
        row,
        r.rows[4],
        "the cursor on the row of its line: {:#?}",
        text(&r)
    );
    assert_eq!(
        span_of(&src, &r, (0, 3)).1,
        0,
        "the caption line on the top border"
    );
    // A2: a grid has a top border of its own, which keeps its start, also with the cursor on it.
    let grid = plain("Table: K\n\n+---+---+\n| a | b |\n+---+---+");
    for raw in [None, Some(2)] {
        let r = inked_live(&grid, 40, raw);
        let (starts, row) = span_of(&grid, &r, (2, 0));
        assert!(
            starts.windows(2).all(|w| w[0] < w[1]) && starts.contains(&(2, 0)),
            "{raw:?} {starts:?}: {:#?}",
            text(&r)
        );
        assert_eq!(
            row,
            r.rows[2],
            "{raw:?}: the cursor on the row of the top border: {:#?}",
            text(&r)
        );
    }
}

// NOTE-30 (critic E, E2): a head with no body: the row of dashes under it starts at the bottom
// border, but for the cursor on it, which shows it as source.
#[test]
fn the_dashes_under_a_head_with_no_body_have_a_row() {
    let src = plain("Name  Size\n----  ----");
    let r = inked_live(&src, 40, None);
    assert_eq!(r.starts.last(), Some(&Some((1, 0))), "{:#?}", text(&r));
    // E2: with the cursor on the dashes, its source row holds the cursor, not the border under it.
    let r = inked_live(&src, 40, Some(1));
    let (starts, row) = span_of(&src, &r, (1, 2));
    assert!(
        starts.windows(2).all(|w| w[0] < w[1]),
        "{starts:?}: {:#?}",
        text(&r)
    );
    assert_eq!(r.lines[row].text, "----  ----", "{:#?}", text(&r));
}

/// Lines from the pieces of tables: rows of dashes, rules, grid borders and rows, pipe rows, a
/// fence, a caption, blank lines and wide chars.
fn line() -> impl Strategy<Value = String> {
    let pieces = [
        "-- --",
        "---",
        "--- ---- --",
        "+--+--+",
        "+==+==+",
        "| a |",
        "| a | b |",
        "|--|--|",
        "a | b",
        "```",
        "Table: x",
        ": y",
        "",
        "",
        "名前 x",
        " one  two",
        "# h",
        "- item",
    ];
    sample::select(pieces.to_vec()).prop_map(str::to_string)
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    // DOC-7, DOC-16, NOTE-47 (finding 14): an edit of any text through the blocks renders as the
    // whole new text.
    #[test]
    fn any_edit_renders_as_the_whole(old in collection::vec(line(), 0..14), new in collection::vec(line(), 0..6), at in 0usize..14, cut in 0usize..4, width in 10usize..50, limit in option::of(0usize..6)) {
        let at = at.min(old.len());
        let mut text = old.clone();
        text.splice(at..(at + cut).min(old.len()), new);
        let (before, text) = (plain(&old.join("\n")), plain(&text.join("\n")));
        let mut k = Kept::new(false);
        k.update(&before, width, None);
        k.update(&text, width, limit);
        let mut fresh = Kept::new(false);
        fresh.update(&text, width, None);
        // The rows up to the first one that is not current are the ones of the whole text.
        let current = k.stale().unwrap_or(k.text().len()).min(fresh.text().len());
        prop_assert_eq!(&k.text()[..current], &fresh.text()[..current]);
        prop_assert_eq!(&k.starts()[..current], &fresh.starts()[..current]);
        k.update(&text, width, None);
        prop_assert_eq!((k.text(), k.rows(), k.starts()), (fresh.text(), fresh.rows(), fresh.starts()));
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    // NOTE-46, NOTE-47, DOC-15: any text reads with no panic, no row of a table is wider than the
    // pane, and the blocks render as the whole text.
    #[test]
    fn any_text_renders_within_the_pane(lines in collection::vec(prop_oneof![line(), string::string_regex("[-+|=: ab`*]{0,24}").expect("a regex")], 0..14), width in 10usize..60) {
        let src: Vec<(String, Mark)> = lines.into_iter().map(|l| (l, Mark::None)).collect();
        let whole = inked(&src, width, false);
        prop_assert!(whole.lines.iter().filter(|l| l.text.starts_with(['┌', '│', '├', '└'])).all(|l| l.width() <= width));
        let parts = inked_blocks(&src, width, false);
        prop_assert_eq!(text(&whole), text(&parts));
        prop_assert_eq!(whole.rows.len(), src.len());
    }
}

// DOC-17, NOTE-46: the state after a table is the same at a width where the table fits and at one
// where it does not: a resize keeps each block current.
#[test]
fn the_state_after_a_table_does_not_depend_on_the_width() {
    let text = "prose that wraps at a narrow width\n--- ---\n\n# Title\n\n\n\n# Title";
    let mut k = Kept::new(true);
    k.update(&plain(text), 12, None);
    k.update(&plain(text), 19, None);
    assert_eq!(k.stale(), None);
    let mut fresh = Kept::new(true);
    fresh.update(&plain(text), 19, None);
    assert_eq!((k.text(), k.words()), (fresh.text(), fresh.words()));
}

// DOC-15, DOC-16, NOTE-47: the line after a table with its caption under it renders block by block
// as in the whole text: a minimal input that the property `any_text_renders_within_the_pane` found.
#[test]
fn the_line_after_a_caption_under_a_table_renders_as_in_the_whole_text() {
    let src: Vec<(String, Mark)> = ["|", "|-", "Table: x", "名前 x", "- "]
        .iter()
        .map(|l| (l.to_string(), Mark::None))
        .collect();
    let whole = inked(&src, 10, false);
    let parts = inked_blocks(&src, 10, false);
    assert_eq!(text(&whole), text(&parts));
}
