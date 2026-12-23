//! The window of write mode from the blocks of the model is write mode of the whole text for the
//! rows that it has (DOC-7, DOC-10, DOC-17, NOTE-31, BUDGET-1).
use super::super::write_shown::spans_of;
use super::super::{Line, Theme};
use super::{BlockState, Kept};
use super::{Window, WindowOf, window};
use crate::core::app::fit as app_fit;
use crate::core::app::new;
use crate::core::app::query;
use crate::core::app::write_rows::{self, RowSpan};
use crate::core::app::{App, Msg, step};
use crate::core::docs::{self, EditorPlain, PlainMsg};
use crate::core::editor::view_window::tests;
use crate::core::editor::view_window::tests::over_limit;
use crate::core::editor::{Msg as EditorMsg, Pass};
use crate::core::shared::ink;
use crate::core::shared::ink::tests::styled_chars as cells;
use crate::core::shared::theme::THEMES;
use crate::core::ui;
use crate::core::ui::read_plan::tests as plan_tests;
use crate::testing;
use crate::text::counts;
use crate::text::decor::Decor;
use crate::text::markdown::{Mark, render_block, render_live_blocks};
use crate::text::{code, decor, editor};
use proptest::prelude::{
    ProptestConfig, Strategy, TestCaseError, any, prop, prop_assert, prop_assert_eq, proptest,
};
use proptest::test_runner::RngSeed;
use ratatui::crossterm::event::KeyCode;
use std::env;
use std::ops::Range;
use std::rc::Rc;

/// The lines that a note is made of: each kind that markdown reads in its own way.
fn line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "",
        "",
        "",
        "",
        "# Title",
        "## Section",
        "A paragraph of prose that is long enough to wrap at a narrow width.",
        "and the next line of it",
        "- an item",
        "  - a sub item",
        "1. a numbered item",
        "> a quote",
        "```",
        "```rust",
        "fn main() {}",
        "| a | b |",
        "|---|---|",
        "| 1 | 2 |",
        "---",
        "key: value",
        "Text with **bold**, `code` and a [link](http://x.y).",
        "  - [ ] an indented task",
        "    indented code",
        "words words words words words words words words words",
        "**a** **b** **c** **d** **e** **f** **g** **h** **i** **j** **k** **l**",
        "[x](http://a.very.long.url/path/to/some/where) and [y](http://b.c/d/e/f/g)",
    ])
    .prop_map(str::to_string)
}

/// Write mode of the whole text, as the view made it before the window: the rows, the row of each
/// source line, the spans of the rows with the head of `head` rows, the words and the row of the
/// word after `limit`.
struct Whole {
    lines: Vec<Line<'static>>,
    line_rows: Vec<usize>,
    spans: Vec<RowSpan>,
    words: usize,
    over: Option<usize>,
}

fn whole(
    lines: &[String],
    cursor: usize,
    (head, title): (usize, Option<usize>),
    width: usize,
    limit: usize,
) -> Whole {
    let (t, src): (&Theme, Vec<(String, Mark)>) = (
        &THEMES[0],
        lines.iter().map(|l| (l.clone(), Mark::None)).collect(),
    );
    let raw = (title != Some(cursor)).then_some(cursor);
    let r = render_live_blocks(&src, raw, |part, at, raw| {
        Rc::new(render_block(part, width, t, at, raw))
    });
    let shown = |k: usize| -> String {
        r.lines[k]
            .spans
            .iter()
            .map(|s| s.content.as_ref())
            .collect()
    };
    let mut starts: Vec<(usize, (usize, usize), usize)> = match title {
        Some(i) if i == cursor => editor::wrap_line(&lines[i], width)
            .into_iter()
            .enumerate()
            .map(|(k, (a, _))| (k, (i, a), 0))
            .collect(),
        Some(i) => vec![(0, (i, 0), 0)],
        None => Vec::new(),
    };
    for (k, start) in r.starts.iter().enumerate() {
        let Some((l, c)) = *start else { continue };
        let indent = if c > 0 {
            shown(k).chars().take_while(|ch| *ch == ' ').count()
        } else {
            0
        };
        starts.push((head + k, (l, c), indent));
    }
    let line_rows: Vec<usize> = (0..lines.len()).map(|l| head + r.rows[l]).collect();
    let titled: Vec<usize> = (0..lines.len())
        .map(|l| if title == Some(l) { 0 } else { line_rows[l] })
        .collect();
    let spans = write_rows::spans(lines, 0, &starts, &titled);
    let over = over_limit(&r.words, limit).map(|row| row + head);
    Whole {
        lines: r.lines,
        line_rows,
        spans,
        words: r.words.iter().sum(),
        over,
    }
}

/// The row and the column of the cursor at `at` on the spans.
fn cursor_of(spans: &[RowSpan], at: (usize, usize)) -> (usize, usize) {
    let cur = write_rows::cursor_span(spans, at).unwrap_or(0);
    spans.get(cur).map_or((0, 0), |s| (s.row, s.x_of(at)))
}

/// One case: the text before, the text, the place of the cursor, the scroll, the height of the
/// screen, the width, the rows of the head, the word limit, and the limit of rows of the model.
type Case = (
    Vec<String>,
    Vec<String>,
    (usize, usize),
    usize,
    usize,
    usize,
    usize,
    usize,
    Option<usize>,
);

fn case() -> impl Strategy<Value = Case> {
    let texts = (
        prop::collection::vec(line(), 0..40),
        prop::collection::vec(line(), 1..80),
    );
    let cursor = (any::<prop::sample::Index>(), any::<prop::sample::Index>());
    (
        texts,
        cursor,
        0usize..120,
        1usize..16,
        12usize..50,
        0usize..4,
        0usize..80,
        prop::option::weighted(0.3, 0usize..60),
    )
        .prop_map(
            |((before, lines), (row, col), scroll, height, width, head, words, limit)| {
                let row = row.index(lines.len());
                let at = (row, col.index(lines[row].chars().count() + 1));
                (before, lines, at, scroll, height, width, head, words, limit)
            },
        )
}

/// The renders of the window that the fit of the app does at most before a draw.
const FITS: usize = app_fit::FITS;

/// The fit before a draw (DOC-25): the view follows the cursor, and when the screen comes within
/// half of the margin of the first block that is not current, or the cursor is in such a block,
/// the model renders on up to the screen and the margin around the cursor.
pub(crate) fn fit(kept: &mut Kept, cursor: usize, scroll: usize, height: usize) {
    let margin = app_fit::margin(height);
    let top = scroll.saturating_sub(height);
    for _ in 0..FITS {
        let block = kept
            .view(kept.block_of_line(cursor).expect("a block"))
            .expect("a view");
        let (state, row, end) = (block.state, block.row, block.row + block.rows);
        if !kept.current_in(top..scroll + height + margin / 2) {
            kept.extend(top..scroll + height + margin);
        } else if state != BlockState::Current {
            kept.extend(row.saturating_sub(height)..end + height + margin);
        } else {
            return;
        }
    }
}

/// The rows of the view of the run of current blocks around the block `i` of the cursor: the rows
/// after the block of the cursor move by its `gain`.
fn current_run(kept: &Kept, i: usize, head: usize, gain: isize) -> Range<usize> {
    let current = |j: &usize| {
        kept.view(*j)
            .is_some_and(|v| v.state == BlockState::Current)
    };
    let first = (0..i).rev().find(|j| !current(j)).map_or(0, |j| j + 1);
    let start = head + kept.view(first).expect("a view").row;
    let end = (i..kept.block_count())
        .find(|j| !current(j))
        .map_or(usize::MAX, |j| {
            (head + kept.view(j).expect("a view").row).saturating_add_signed(gain)
        });
    start..end
}

/// The window of `lines` after `before` in the model, with its rows of the whole: the rows that
/// the view draws in the run of current blocks around the cursor, which the fit keeps over the
/// screen and half of the margin; the words, the cursor and the spans in each case.
fn check(
    (before, lines, at, scroll, height, width, head, word_limit, limit): Case,
) -> Result<(), TestCaseError> {
    let src: Vec<(String, Mark)> = lines.iter().map(|l| (l.clone(), Mark::None)).collect();
    let mut kept = Kept::new(true);
    kept.update(
        &before
            .iter()
            .map(|l| (l.clone(), Mark::None))
            .collect::<Vec<_>>(),
        width,
        None,
    );
    kept.update(&src, width, limit);
    let cursor = at.0;
    fit(&mut kept, cursor, scroll, height);
    let title = super::super::write_shown::title_line(&lines);
    // The head has the rows of the title, as the head of a note has.
    let head = title.map_or(head, |i| {
        head.max(editor::wrap_line(&lines[i], width).len())
    });
    let live = kept
        .live(cursor, title != Some(cursor))
        .expect("a live block");
    let decor = decor::filled(&kept);
    let of = WindowOf {
        kept: &kept,
        live: &live,
        head,
        scroll,
        height,
        word_limit,
        decor: &decor,
    };
    let w = window(&of).expect("a window");
    let all = whole(&lines, cursor, (head, title), width, word_limit);
    // The rows of the view that are current: the run of current blocks around the block of the
    // cursor, whose end moves by its gain. Above it are the blocks that a jump skimmed, below it
    // the blocks after the limit, which the fit keeps below the screen and half of the margin.
    let gain = w.total as isize - (head + kept.totals().0) as isize;
    let i = kept.block_of_line(cursor).expect("a block");
    let cursor_block = kept.view(i).expect("a view");
    prop_assert_eq!(
        cursor_block.state,
        BlockState::Current,
        "the fit renders the block of the cursor"
    );
    let run = current_run(&kept, i, head, gain);
    if cursor_block.row + head < scroll + height
        && cursor_block.row + cursor_block.rows + head > scroll
    {
        prop_assert!(
            run.end >= scroll + height,
            "the screen of the cursor is current: {} < {}",
            run.end,
            scroll + height
        );
    }
    // The rows above the run that are not rendered count as their source lines (D16-8): the rows of
    // the run are the rows of the whole, moved by the same rows.
    let shift = if title == Some(cursor) {
        0
    } else {
        w.line_rows[cursor - w.line0] as isize - all.line_rows[cursor] as isize
    };
    let (lo, end) = (
        run.start.max(w.first),
        (w.first + w.body.len()).min(run.end),
    );
    check_rows(&w, &all, (lo, end), (shift, head))?;
    check_spans(&w, &all, (&lines, title, width), (lo, end), (shift, at))?;
    check_over(&w, &all, &run, shift)?;
    if kept.stale().is_none() {
        check_total(&w, &all, head, (scroll, height, cursor_block.row))?;
    }
    Ok(())
}

/// With every block current: the rows of the view are the head and the whole, and the window
/// starts at the head, a screen above `scroll`, or at the row `cursor_row` of the block of the
/// cursor.
fn check_total(
    w: &Window,
    all: &Whole,
    head: usize,
    (scroll, height, cursor_row): (usize, usize, usize),
) -> Result<(), TestCaseError> {
    prop_assert_eq!(w.total, head + all.lines.len(), "the rows of the view");
    prop_assert!(
        w.first == head || w.first <= scroll.saturating_sub(height) || w.first <= head + cursor_row,
        "the window starts a screen above"
    );
    Ok(())
}

/// The rows of the window on the current rows `lo..end`, and the rows of its lines there, are the
/// rows of the whole, moved by `shift`; `head` rows of the head come first.
fn check_rows(
    w: &Window,
    all: &Whole,
    (lo, end): (usize, usize),
    (shift, head): (isize, usize),
) -> Result<(), TestCaseError> {
    let moved = |row: usize| row.saturating_add_signed(shift);
    for row in lo..end {
        let at = row.saturating_add_signed(-shift) - head;
        prop_assert_eq!(
            cells(&[w.body[row - w.first].line(&THEMES[0])]),
            cells(&all.lines[at..=at]),
            "the row {} of the window",
            row
        );
    }
    for (k, row) in w
        .line_rows
        .iter()
        .enumerate()
        .filter(|(_, row)| (lo..end).contains(*row))
    {
        prop_assert_eq!(
            *row,
            moved(all.line_rows[w.line0 + k]),
            "the row of the line {}",
            w.line0 + k
        );
    }
    Ok(())
}

/// The spans of the lines of the window on the current rows `lo..end`, and the row and the column
/// of the cursor `at`, are those of the whole, moved by `shift`.
fn check_spans(
    w: &Window,
    all: &Whole,
    (lines, title, width): (&[String], Option<usize>, usize),
    (lo, end): (usize, usize),
    (shift, at): (isize, (usize, usize)),
) -> Result<(), TestCaseError> {
    let moved = |row: usize| row.saturating_add_signed(shift);
    let n = w.line_rows.len();
    let spans = spans_of(&lines[w.line0..w.line0 + n], w, title, at.0, width);
    let all_spans: Vec<RowSpan> = all
        .spans
        .iter()
        .map(|s| RowSpan {
            row: moved(s.row),
            ..s.clone()
        })
        .collect();
    // The spans of the lines of the window on its current rows; the title is in the head, and the
    // whole puts a title below the rows of the window into the row before it.
    let titled: Vec<usize> = all_spans
        .iter()
        .filter(|s| title.is_some_and(|i| s.end.0 == i || s.chars.iter().any(|c| c.0.0 == i)))
        .map(|s| s.row)
        .collect();
    let shown = |s: &&RowSpan| {
        (lo..end).contains(&s.row)
            && s.chars.first().map_or(s.end, |c| c.0).0 >= w.line0
            && !titled.contains(&s.row)
    };
    prop_assert_eq!(
        spans.iter().filter(shown).collect::<Vec<_>>(),
        all_spans.iter().filter(shown).collect::<Vec<_>>(),
        "the spans of the current rows"
    );
    prop_assert_eq!(
        cursor_of(&spans, at),
        cursor_of(&all_spans, at),
        "the row and the column of the cursor"
    );
    Ok(())
}

/// The words of the whole, and the row of the word after the limit, moved by `shift`: on the
/// current rows `run`, above them, or below the screen.
fn check_over(
    w: &Window,
    all: &Whole,
    run: &Range<usize>,
    shift: isize,
) -> Result<(), TestCaseError> {
    let moved = |row: usize| row.saturating_add_signed(shift);
    prop_assert_eq!(w.words, all.words, "the words of the whole");
    match all.over.map(moved) {
        Some(row) if run.contains(&row) => prop_assert_eq!(
            w.over_limit,
            Some(row),
            "the row of the word after the limit"
        ),
        Some(row) if row < run.start => prop_assert!(
            w.over_limit.is_some_and(|row| row < run.start),
            "the word after the limit is above the run: {:?}",
            w.over_limit
        ),
        Some(_) => prop_assert!(
            w.over_limit.is_some_and(|row| row >= run.end),
            "the word after the limit is not on the screen: {:?}",
            w.over_limit
        ),
        None => prop_assert_eq!(w.over_limit, None, "no word after the limit"),
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-7, DOC-10, DOC-25, NOTE-31, BUDGET-1: the window of write mode from the blocks of the
    // model, over random notes, cursor places and scrolls, has the rows of write mode of the whole
    // text, the row of each source line, the spans, the row and the column of the cursor, the words
    // and the row of the word after the limit; with a limit of rows in the model and the fit before
    // a draw, the rows above the first block that is not current, which is below the screen and
    // half of the margin (DOC-17).
    #[test]
    fn the_window_is_write_mode_of_the_whole(cases in prop::collection::vec(case(), 1..4)) {
        for c in cases {
            check(c)?;
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-3, DOC-8, NOTE-31, BUDGET-1: the window of write mode of a code file from the lines of
    // the model, with the highlight of the cache of the view, has the rows and the colors of the
    // render of the whole file, the row of each line, and the row and the column of
    // the cursor, over random files, cursor places, scrolls and widths.
    #[test]
    fn the_window_of_a_code_file_is_the_whole_file((lang, lines) in tests::code_file(), cursor in any::<prop::sample::Index>(), scroll in 0usize..80, height in 1usize..16, width in 12usize..50, head in 0usize..4) {
        let row = cursor.index(lines.len());
        let at = (row, cursor.index(lines[row].chars().count() + 1));
        let mut kept = Kept::code(lang);
        kept.update(&lines.iter().map(|l| (l.clone(), Mark::None)).collect::<Vec<_>>(), width, None);
        let live = kept.live(row, true).expect("a live block");
        let decor = decor::filled(&kept);
        let of = WindowOf { kept: &kept, live: &live, head, scroll, height, word_limit: 0, decor: &decor };
        let w = window(&of).expect("a window");
        let all = code::render(&lines, lang, width, &THEMES[0]);
        prop_assert_eq!(w.total, head + all.lines.len());
        prop_assert_eq!(cells(&ink::lines(&w.body, &THEMES[0])), cells(&all.lines[w.first - head..w.first - head + w.body.len()]), "the rows and their colors");
        let line_rows: Vec<usize> = all.rows[w.line0..w.line0 + w.line_rows.len()].iter().map(|r| head + r).collect();
        prop_assert_eq!(&w.line_rows, &line_rows, "the row of each line");
        let starts: Vec<(usize, (usize, usize), usize)> = all.starts.iter().enumerate().filter_map(|(k, s)| s.map(|s| (head + k, s, 0))).collect();
        let spans = write_rows::spans(&lines, 0, &starts, &all.rows.iter().map(|r| head + r).collect::<Vec<_>>());
        let n = w.line_rows.len();
        let near = spans_of(&lines[w.line0..w.line0 + n], &w, None, row, width);
        prop_assert_eq!(cursor_of(&near, at), cursor_of(&spans, at), "the row and the column of the cursor");
    }
}

// DOC-10, NOTE-31: the cursor on the blank line under the title, which the model does not show,
// shows it as a row of source: the rows after it move by that row, and so does the row of the
// word after the limit.
#[test]
fn the_rows_after_the_cursor_block_move_by_its_gain() {
    let lines: Vec<String> = [
        "# T",
        "",
        "one two three four five six seven eight nine ten eleven twelve",
        "",
        "and more words here",
    ]
    .map(str::to_string)
    .to_vec();
    let (all, model) = (
        whole(&lines, 1, (2, Some(0)), 12, 1),
        whole(&lines, 0, (2, Some(0)), 12, 1),
    );
    assert_eq!(
        all.lines.len(),
        model.lines.len() + 1,
        "the blank line shows"
    );
    for limit in 0..all.words + 1 {
        check((Vec::new(), lines.clone(), (1, 0), 0, 6, 12, 2, limit, None))
            .map_err(|e| format!("the limit {limit}: {e}"))
            .expect("the rows of the whole");
    }
}

// DOC-10, BUDGET-1, MODEL-7: the window of a long note has the screen and a screen above and below
// it, and colors only the rows of the model there, rendering no block; the cursor far from the
// screen takes the rows around it.
#[test]
fn the_window_colors_only_the_rows_of_the_screen_and_the_margin() {
    let lines: Vec<String> = (0..10_000)
        .map(|k| {
            if k % 2 == 0 {
                format!("paragraph {k}")
            } else {
                String::new()
            }
        })
        .collect();
    let src: Vec<(String, Mark)> = lines.iter().map(|l| (l.clone(), Mark::None)).collect();
    let mut kept = Kept::new(true);
    kept.update(&src, 40, None);
    let (live, far_live) = (
        kept.live(1_000, true).expect("a live block"),
        kept.live(9_000, true).expect("a live block"),
    );
    let (renders, colored) = (kept.renders(), counts::rows_colored());
    let of = WindowOf {
        kept: &kept,
        live: &live,
        head: 2,
        scroll: 990,
        height: 20,
        word_limit: 100,
        decor: Decor::none(),
    };
    let w = window(&of).expect("a window");
    assert!(
        w.first <= 970 && w.first + w.body.len() >= 1030 && w.body.len() <= 61,
        "a screen above and below: {}..{}",
        w.first,
        w.first + w.body.len()
    );
    assert_eq!(w.total, 2 + 10_000);
    let far = window(&WindowOf {
        live: &far_live,
        ..of
    })
    .expect("a window");
    assert_eq!(
        kept.renders(),
        renders,
        "the window renders no block: it reads the model"
    );
    assert_eq!(
        counts::rows_colored(),
        colored,
        "the window colors no row: the draw colors the rows that it shows"
    );
    assert!(
        far.first <= 9_002 && far.first + far.body.len() > 9_002 && far.body.len() <= 60,
        "the rows around the cursor: {}",
        far.first
    );
}

// DOC-3, DOC-8, DOC-16 (D20-3): a comment opened at the top of a long rust file renders its line
// only, since the rows of the model hold no state of the highlight; the window far below it has
// the colors of the comment from the cache of the view, as the whole file has them, also on the
// line of the cursor.
#[test]
fn a_scroll_after_an_opened_comment_shows_the_colors_of_the_whole() {
    let function = |i: usize| {
        [
            format!("fn f{i}() -> u8 {{"),
            "    let s = \"a string\"; // a note".to_string(),
            "    1".to_string(),
            "}".to_string(),
        ]
    };
    let mut lines: Vec<String> = (0..400).flat_map(function).collect();
    let src = |lines: &[String]| {
        lines
            .iter()
            .map(|l| (l.clone(), Mark::None))
            .collect::<Vec<_>>()
    };
    let mut kept = Kept::code("rs");
    kept.update(&src(&lines), 60, None);
    let renders = kept.renders();
    lines[2] = format!("/* {}", lines[2]);
    kept.update(&src(&lines), 60, Some(60));
    assert_eq!(
        (kept.renders() - renders, kept.stale()),
        (1, None),
        "the line of the comment only"
    );
    let (scroll, height, cursor) = (200, 30, 215);
    let live = kept.live(cursor, true).expect("a live block");
    let decor = decor::filled(&kept);
    let of = WindowOf {
        kept: &kept,
        live: &live,
        head: 0,
        scroll,
        height,
        word_limit: 0,
        decor: &decor,
    };
    let w = window(&of).expect("a window");
    let all = code::render(&lines, "rs", 60, &THEMES[0]);
    for row in scroll..scroll + height {
        assert_eq!(
            cells(&[w.body[row - w.first].line(&THEMES[0])]),
            cells(&all.lines[row..=row]),
            "the row {row} with its colors"
        );
    }
}

/// The app on a screen of 80 by 50 with the note of `body` open in write mode, the cursor on the
/// line `row`, and the screen drawn.
fn write_mode_on(body: &str, row: usize) -> App {
    let mut app = plan_tests::opened(plan_tests::A, body, (80, 50));
    plan_tests::key(&mut app, KeyCode::Char('i'));
    let cursor = Msg::docs(PlainMsg::Editor(EditorPlain::Cursor { row, col: 0 }));
    drop(step::update(&mut app, cursor, testing::now()));
    plan_tests::screen(&mut app, (80, 50));
    app
}

/// The cursor of write mode goes to the line `row` with no message: the fit of the move waits.
fn cursor_alone(app: &mut App, row: usize) {
    let cursor = EditorMsg::Cursor { row, col: 0 };
    let now = query::now(app);
    drop(new::tests::docs_in(app).update(docs::Msg::Editor(cursor), now));
}

// DOC-7, DOC-10, VIEW-7 (D24-2, D24-3): before the fit of a move of the cursor, the view takes no
// live block of another cursor line: it shows a placeholder, with no row of the text; the fit gives
// the rows of the new cursor line. A line of only tags shows its source while the cursor is on it,
// and nothing else.
#[test]
fn the_view_takes_no_live_block_of_another_cursor_line() {
    let paragraphs: String = (0..2_000).map(|i| format!("paragraph {i}\n\n")).collect();
    let mut app = write_mode_on(&format!("# A\n\n#one\n\n#two\n\n{paragraphs}"), 2);
    let pass = Pass::Front;
    let area = ui::layout(&app, pass)
        .editor_area()
        .expect("write mode shows");
    let body_rows = |app: &App| {
        let plan = ui::write_plan(app, pass, area);
        let head = plan.shown.head.len();
        let row = |i| {
            plan.shown
                .row(i)
                .spans
                .iter()
                .map(|s| s.content.to_string())
                .collect::<String>()
        };
        (head..head + 12).map(row).collect::<Vec<_>>()
    };
    let shows = |rows: &[String], tag: &str| rows.iter().any(|r| r.trim() == tag);
    let rows = body_rows(&app);
    assert!(
        shows(&rows, "#one") && !shows(&rows, "#two"),
        "the cursor line shows its source: {rows:#?}"
    );
    cursor_alone(&mut app, 4);
    let rows = body_rows(&app);
    assert!(
        rows.iter().all(|r| r.trim().is_empty()),
        "before the fit, a placeholder: no row of the text: {rows:#?}"
    );
    plan_tests::fit_now(&mut app);
    let rows = body_rows(&app);
    assert!(
        shows(&rows, "#two") && !shows(&rows, "#one"),
        "after the fit, the new cursor line shows its source, the old one nothing: {rows:#?}"
    );
}

// VIEW-4, VIEW-7, BUDGET-1 (D24-2, D24-5): before the fit of a jump of the cursor far down, the view
// of write mode renders no block and builds no text of the whole note: it shows a placeholder,
// the head over an empty text; the fit renders the blocks around the cursor line.
#[test]
fn before_the_fit_the_view_renders_no_block() {
    let words = "words that wrap ".repeat(14);
    let paragraphs: String = (0..1_000)
        .map(|i| format!("paragraph {i} {words}\n\n"))
        .collect();
    let mut app = write_mode_on(&format!("# A\n\n{paragraphs}"), 2);
    let pass = Pass::Front;
    let area = ui::layout(&app, pass)
        .editor_area()
        .expect("write mode shows");
    cursor_alone(&mut app, 1_000);
    let renders = query::docs(&app).writer().renders();
    let plan = ui::write_plan(&app, pass, area);
    assert_eq!(
        query::docs(&app).writer().renders(),
        renders,
        "the view renders no block"
    );
    assert_eq!(
        plan.shown.total,
        plan.shown.head.len(),
        "a placeholder: the head over an empty text"
    );
    plan_tests::fit_now(&mut app);
    let shown = plan_tests::screen(&mut app, (80, 50));
    assert!(
        shown.iter().any(|r| r.contains("paragraph 499")),
        "the fit shows the rows of the cursor line: {shown:#?}"
    );
}
