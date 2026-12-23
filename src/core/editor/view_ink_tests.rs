//! The windows of read mode and of write mode color the rows that the model keeps for each block
//! that is current, and for the live block of the cursor line: in each theme, their cells are the
//! cells of the old path, which rendered each block of the window again in the view (MODEL-7,
//! DOC-1, DOC-7, VIEW-4, VIEW-6).
use super::super::view_window as read_window;
use super::{BlockView, Kept, Live};
use super::{WindowOf, window};
use crate::core::shared::ink;
use crate::core::shared::read_rows::RowsOf as ReadOf;
use crate::core::shared::theme::{THEMES, Theme};
use crate::text::decor::Decor;
use crate::text::markdown;
use crate::text::markdown::{BlockState, Mark};
use proptest::prelude::{
    ProptestConfig, Strategy, TestCaseError, any, prop, prop_assert_eq, prop_oneof, proptest,
};
use proptest::test_runner::RngSeed;
use ratatui::style::Style;
use ratatui::text::Line;
use std::{env, slice};

/// The lines of a note: each kind of block, inline styles, links, tags and wide chars.
fn line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "",
        "",
        "",
        "# Title",
        "## Section with **bold**",
        "### Third",
        "A paragraph of prose that is long enough to wrap at a narrow width.",
        "Text with **bold**, *italic*, ~~crossed~~, `code` and a [link](http://x.y/z).",
        "#tag and #other-tag WHEN it SHALL",
        "漢字の文字が並ぶ長い行は折り返されます。全角は二つのセルを取ります。",
        "emoji 🎉🚀 and 한국어 between words",
        "- an item",
        "  - a sub item with `code`",
        "- [ ] an open task",
        "- [x] a done task",
        "1. a numbered item",
        "> a quote with **bold** that is long enough to wrap",
        "> > a nested quote",
        "| a | b | c |",
        "|---|:-:|--:|",
        "| a cell with words that wrap in a narrow column | `code` and **bold** | 漢字漢字漢字 |",
        "| 1 | 2 | 3 |",
        "```",
        "```rust",
        "```python",
        "fn main() { let s = \"a string\"; } // a comment",
        "def f(x): return x  # note",
        "    indented code",
        "---",
        "***",
        "[x](http://a.very.long.url/path/to/some/where)",
    ])
    .prop_map(str::to_string)
}

/// A note, with front matter at its top or not.
fn note() -> impl Strategy<Value = Vec<String>> {
    let front = ["---", "title: A note", "tags: [one, two]", "---"].map(str::to_string);
    (any::<bool>(), prop::collection::vec(line(), 1..60)).prop_map(move |(with, lines)| {
        if with {
            front.iter().cloned().chain(lines).collect()
        } else {
            lines
        }
    })
}

/// A text: a note, or a code file in a language.
fn text() -> impl Strategy<Value = (Option<&'static str>, Vec<String>)> {
    prop_oneof![3 => note().prop_map(|l| (None, l)), 1 => read_window::tests::code_file().prop_map(|(lang, l)| (Some(lang), l))]
}

/// The themes, and the theme of the float of each.
fn themes() -> Vec<Theme> {
    THEMES.iter().flat_map(|t| [*t, t.on_float()]).collect()
}

/// The cells of rows: the symbol and the style of each, and the style of the row.
fn cells(lines: &[Line<'static>]) -> Vec<(Vec<(String, Style)>, Style)> {
    lines
        .iter()
        .map(|l| {
            (
                l.styled_graphemes(Style::default())
                    .map(|g| (g.symbol.to_string(), g.style))
                    .collect(),
                l.style,
            )
        })
        .collect()
}

/// The rows of the whole text as the old path made them, each block rendered again from the state
/// at its start, as the store of blocks of the view did; the block `live` with its line as source.
fn old_rows(kept: &Kept, t: &Theme, live: Option<(usize, usize)>) -> Vec<Line<'static>> {
    let block = |(i, v): (usize, BlockView)| {
        let raw = live.filter(|l| l.0 == i && !v.at.is_code()).map(|l| l.1);
        markdown::render_block(v.src, kept.width(), t, v.at.clone(), raw)
            .0
            .lines
    };
    (0..kept.block_count())
        .filter_map(|i| Some((i, kept.view(i)?)))
        .flat_map(block)
        .collect()
}

/// The windows of the text `lines` in the model `kept`, with the cursor on the line `cursor`, have
/// in each theme the cells of the old path.
fn check(
    kept: &mut Kept,
    (lines, code): (&[String], bool),
    cursor: usize,
    (scroll, height): (usize, usize),
) -> Result<(), TestCaseError> {
    let title = (!code)
        .then(|| super::super::view_write_rows::title_line(lines))
        .flatten();
    let head = usize::from(title.is_some());
    let live = kept
        .live(cursor, title != Some(cursor))
        .expect("a live block");
    let kept = &*kept;
    for t in themes() {
        for (i, v) in (0..kept.block_count()).filter_map(|i| Some((i, kept.view(i)?))) {
            let old = markdown::render_block(v.src, kept.width(), &t, v.at.clone(), None);
            prop_assert_eq!(
                cells(&ink::lines(v.text, &t)),
                cells(&old.0.lines),
                "the rows of the block {} in {}",
                i,
                t.name
            );
        }
        let heads: Vec<Line<'static>> = (0..head)
            .map(|_| Line::styled("head", Style::new().fg(t.dim)))
            .collect();
        let read = read_window::window(
            &ReadOf {
                kept,
                head: &heads,
                scroll,
                height,
                decor: Decor::none(),
            },
            &t,
        );
        let all: Vec<Line<'static>> = heads
            .iter()
            .cloned()
            .chain(old_rows(kept, &t, None))
            .collect();
        prop_assert_eq!(
            cells(&read.lines),
            cells(&all[read.first..read.first + read.lines.len()]),
            "read mode in {}",
            t.name
        );
        let write = window(&WindowOf {
            kept,
            live: &live,
            head,
            scroll,
            height,
            word_limit: 0,
            decor: Decor::none(),
        })
        .expect("a window");
        let bc = kept.block_of_line(cursor).expect("a block");
        let old_live =
            (title != Some(cursor)).then(|| (bc, cursor - kept.view(bc).expect("a view").line));
        let all = old_rows(kept, &t, old_live);
        prop_assert_eq!(
            cells(&ink::lines(&write.body, &t)),
            cells(&all[write.first - head..write.first - head + write.body.len()]),
            "write mode in {}, the cursor on the line {}",
            t.name,
            cursor
        );
    }
    Ok(())
}

/// Where the cursor is: on a line, or on the first or the last line of its block.
fn placed(kept: &Kept, line: usize, at: usize) -> usize {
    let v = kept
        .view(kept.block_of_line(line).expect("a block"))
        .expect("a view");
    [line, v.line, v.line + v.lines - 1][at]
}

/// What the user types at the cursor line `cursor` of `lines`, step by step: a fence that opens and
/// closes again below, or a table whose cell grows; the cursor line after each step.
fn typed(lines: &mut Vec<String>, cursor: usize, edit: usize, step: usize) -> usize {
    match (edit, step) {
        (0, 0) => {
            lines.insert(cursor, "```".into());
            cursor
        }
        (0, _) => {
            let at = (cursor + 3).min(lines.len());
            lines.insert(at, "```".into());
            at
        }
        (_, 0) => {
            lines.splice(
                cursor..cursor,
                ["| a | b |", "|---|---|", "| cell | 1 |"].map(String::from),
            );
            cursor + 2
        }
        (_, _) => {
            lines[cursor].insert_str(6, " that grows past the width of the column");
            cursor
        }
    }
}

/// One case: the text, the width, the scroll, the height, the line of the cursor and where in its
/// block, and what the user types there.
type Case = (
    (Option<&'static str>, Vec<String>),
    usize,
    usize,
    usize,
    (prop::sample::Index, usize),
    usize,
);

fn check_case(
    ((lang, mut lines), width, scroll, height, (line, at), edit): Case,
) -> Result<(), TestCaseError> {
    let src = |lines: &[String]| -> Vec<(String, Mark)> {
        lines.iter().map(|l| (l.clone(), Mark::None)).collect()
    };
    let mut kept = lang.map_or_else(|| Kept::new(true), Kept::code);
    kept.update(&src(&lines), width, None);
    let mut cursor = placed(&kept, line.index(lines.len()), at);
    check(
        &mut kept,
        (&lines, lang.is_some()),
        cursor,
        (scroll, height),
    )?;
    for step in 0..2 {
        cursor = typed(&mut lines, cursor, edit, step);
        kept.update(&src(&lines), width, None);
        check(
            &mut kept,
            (&lines, lang.is_some()),
            cursor,
            (scroll, height),
        )?;
    }
    Ok(())
}

/// The plain look of a row that is not current: its text in the color of the text (DOC-17).
fn plain(text: &str, t: &Theme) -> Vec<(Vec<(String, Style)>, Style)> {
    cells(&[Line::styled(text.to_string(), Style::new().fg(t.fg))])
}

/// The rows of the model that are not current in the windows of read mode and of write mode of
/// `kept`, with the cursor on the screen, have the plain look in each theme: stale blocks and lines
/// that are not rendered (DOC-17).
fn check_plain(kept: &mut Kept, (scroll, height): (usize, usize)) -> Result<(), TestCaseError> {
    let scroll = scroll.min(kept.totals().0.saturating_sub(1));
    let cursor = kept
        .view(kept.blocks_in(scroll..scroll + 1).start)
        .map_or(0, |v| v.line);
    let live = kept.live(cursor, true).expect("a live block");
    let kept = &*kept;
    for t in themes() {
        let read = read_window::window(
            &ReadOf {
                kept,
                head: &[],
                scroll,
                height,
                decor: Decor::none(),
            },
            &t,
        );
        for (k, line) in read
            .lines
            .iter()
            .enumerate()
            .filter(|(k, _)| not_current(kept, read.first + k).is_some())
        {
            prop_assert_eq!(
                cells(slice::from_ref(line)),
                plain(&read.text[k], &t),
                "read mode, the row {} in {}",
                read.first + k,
                t.name
            );
        }
        check_plain_write(kept, &live, &t, (scroll, height))?;
    }
    Ok(())
}

/// The block of the model that holds the row `row`, when it is not current.
fn not_current(kept: &Kept, row: usize) -> Option<BlockView<'_>> {
    kept.view(kept.blocks_in(row..row + 1).start)
        .filter(|v| v.state != BlockState::Current && (v.row..v.row + v.rows).contains(&row))
}

/// The rows of write mode in the blocks that are not current, in the theme `t`, are plain.
fn check_plain_write(
    kept: &Kept,
    live: &Live,
    t: &Theme,
    (scroll, height): (usize, usize),
) -> Result<(), TestCaseError> {
    let write = window(&WindowOf {
        kept,
        live,
        head: 0,
        scroll,
        height,
        word_limit: 0,
        decor: Decor::none(),
    })
    .expect("a window");
    let shown = live.block.lines.len();
    let model = |r: usize| {
        if r < live.row {
            Some(r)
        } else {
            (r >= live.row + shown).then(|| r - shown + live.rows)
        }
    };
    for (k, row) in write.body.iter().enumerate() {
        let Some((m, v)) = model(write.first + k).and_then(|m| Some((m, not_current(kept, m)?)))
        else {
            continue;
        };
        let text = v
            .row_texts(m - v.row..m - v.row + 1)
            .next()
            .expect("the text of the row");
        prop_assert_eq!(
            cells(&[row.line(t)]),
            plain(text, t),
            "write mode, the row {} in {}",
            write.first + k,
            t.name
        );
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 96,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // MODEL-7, DOC-1, DOC-7, VIEW-4, VIEW-6: over random notes and code files, widths, scrolls and
    // cursor lines, on any line of a block and on its first and its last line, and while the user
    // types a fence that opens and closes again or a table cell that grows, in each theme: the
    // rows of each block of the model colored by the theme are the rows of the old render of the
    // block, the live block of the cursor line that the model renders takes the place of its block
    // as in the old path, and the windows of read mode and of write mode have the cells of the old
    // path, which rendered each block of the window again in the view.
    #[test]
    fn the_windows_color_the_rows_of_the_model(case in (text(), 12usize..110, 0usize..120, 1usize..20, (any::<prop::sample::Index>(), 0usize..3), 0usize..2)) {
        check_case(case)?;
    }

    // DOC-17, MODEL-7: after an earlier text at another width, with a limit of rows in the model,
    // the blocks that are not current, stale or not rendered, show plainly in read mode and in
    // write mode, in each theme: their text in the color of the text, not the inks of their old
    // render.
    #[test]
    fn the_rows_that_are_not_current_are_plain(before in note(), lines in note(), width in 12usize..80, limit in 0usize..40, scroll in 0usize..80, height in 1usize..20, same in any::<bool>()) {
        let src = |lines: &[String]| -> Vec<(String, Mark)> { lines.iter().map(|l| (l.clone(), Mark::None)).collect() };
        let mut kept = Kept::new(true);
        kept.update(&src(if same { &lines } else { &before }), width + 7, None);
        kept.update(&src(&lines), width, Some(limit));
        check_plain(&mut kept, (scroll, height))?;
    }
}
