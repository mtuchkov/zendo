//! The window of read mode from the blocks of the model is read mode of the whole note for the rows
//! that it has (DOC-2, DOC-10, DOC-17, BUDGET-1).
use super::{Kept, Line, ReadOf, ReadShown, Style, plain_of, say_row, window};
use crate::core::app::cursor_map::source_to_shown_in;
use crate::core::ui::code_pane;
use crate::core::ui::ink::tests::styled_chars as cells;
use crate::core::ui::review::confusing_in;
use crate::core::ui::theme::THEMES;
use crate::text::counts;
use crate::text::decor::Decor;
use crate::text::markdown::Mark;
use crate::text::{code, decor, markdown};
use proptest::prelude::{
    ProptestConfig, Strategy, TestCaseError, any, prop, prop_assert, prop_assert_eq, prop_oneof,
    proptest,
};
use proptest::test_runner::RngSeed;
use std::{env, iter};

/// Read mode of a whole note at a width: its rows, the oracle of the window.
#[derive(Default)]
pub struct ReadRows {
    pub lines: Vec<Line<'static>>,
    /// The rows as plain text.
    pub text: Vec<String>,
    /// The row of each source line.
    pub rows: Vec<usize>,
    /// The words of prose of each row.
    pub words: Vec<usize>,
    /// Whether each row is code (NOTE-28).
    pub code: Vec<bool>,
}

/// The row where the word after the limit is, in a list of words per row.
pub(crate) fn over_limit(words: &[usize], limit: usize) -> Option<usize> {
    if limit == 0 {
        return None;
    }
    let mut sum = 0;
    words.iter().position(|w| {
        sum += w;
        sum > limit
    })
}

/// The head lines, then the text; the rows of the source lines and the words count the head too.
fn with_head(
    mut lines: Vec<Line<'static>>,
    head: usize,
    r: markdown::Rendered,
) -> (Vec<Line<'static>>, Vec<usize>, Vec<usize>) {
    let rows = r.rows.iter().map(|x| x + head).collect();
    let mut words = vec![0; head];
    words.extend(r.words);
    lines.extend(r.lines);
    (lines, rows, words)
}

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
        "#tag #other",
        "**a** **b** **c** **d** **e** **f** **g** **h** **i** **j** **k** **l**",
        "[x](http://a.very.long.url/path/to/some/where) and [y](http://b.c/d/e/f/g)",
    ])
    .prop_map(str::to_string)
}

/// A code file: rust or python with comments and strings that span lines, or lines of a language
/// that zendo does not know, with lines that wrap.
pub(crate) fn code_file() -> impl Strategy<Value = (&'static str, Vec<String>)> {
    let rust = [
        "fn main() {",
        "}",
        "/* a comment",
        "the end */ let y = 2;",
        "let s = \"a string",
        "that ends\";",
        "",
        "\tlet x = 1; // a note",
        "let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]; // a long line",
    ];
    let python = [
        "def f(x):",
        "    return x",
        "\"\"\"a doc",
        "that ends\"\"\"",
        "# a comment",
        "",
        "s = 'text' * 40 + 'more text that wraps'",
    ];
    // A language that is off in the fences of a note, and a run of spaces longer than a row, which
    // a wrapped row of code keeps as its text, with no indent (D20-5).
    let toml = [
        "[section]",
        "key = \"value\"",
        "# a comment",
        "list = [1, 2,",
        "  3]",
        "",
        "spaced = 1                                                        # x",
    ];
    let lines = |pick: Vec<&'static str>| {
        prop::collection::vec(prop::sample::select(pick).prop_map(str::to_string), 1..60)
    };
    prop_oneof![
        lines(rust.to_vec()).prop_map(|l| ("rs", l)),
        lines(python.to_vec()).prop_map(|l| ("py", l)),
        lines(toml.to_vec()).prop_map(|l| ("toml", l)),
        lines(rust.to_vec()).prop_map(|l| ("no-such-language", l))
    ]
}

/// The rows of the head: `n` rows of text.
fn head_of(n: usize) -> Vec<Line<'static>> {
    (0..n)
        .map(|k| Line::styled(format!("head row {k}"), Style::new().fg(THEMES[0].dim)))
        .collect()
}

/// Read mode of the whole note under the head, as the view drew it before the window.
fn whole(lines: &[String], head: &[Line<'static>], width: usize) -> ReadRows {
    let src: Vec<(String, Mark)> = lines.iter().map(|l| (l.clone(), Mark::None)).collect();
    let body = markdown::render(&src, width, &THEMES[0], true);
    let code = iter::repeat_n(false, head.len())
        .chain(body.code.iter().copied())
        .collect();
    let (lines, rows, words) = with_head(head.to_vec(), head.len(), body);
    let text = lines.iter().map(plain_of).collect();
    ReadRows {
        lines,
        text,
        rows,
        words,
        code,
    }
}

/// One case: the text before, the text, the limit of rows of the model, the scroll, the height,
/// the width, the rows of the head, the word limit, the confusing lines and the say mark.
type Case = (
    Vec<String>,
    Vec<String>,
    Option<usize>,
    usize,
    usize,
    usize,
    usize,
    usize,
    Vec<prop::sample::Index>,
    (prop::sample::Index, usize),
);

fn case() -> impl Strategy<Value = Case> {
    let texts = (
        prop::collection::vec(line(), 0..30),
        prop::collection::vec(line(), 1..80),
        prop::option::weighted(0.3, 0usize..60),
    );
    let marks = (
        prop::collection::vec(any::<prop::sample::Index>(), 0..4),
        (any::<prop::sample::Index>(), 0usize..40),
    );
    (
        texts,
        0usize..140,
        1usize..16,
        12usize..50,
        0usize..5,
        0usize..80,
        marks,
    )
        .prop_map(
            |((before, lines, limit), scroll, height, width, head, words, (confusing, say))| {
                (
                    before, lines, limit, scroll, height, width, head, words, confusing, say,
                )
            },
        )
}

/// The rows of `rows` that `w` draws: the screen of `scroll` and `height` within the view.
fn on_screen(rows: Vec<usize>, w: &ReadShown, scroll: usize, height: usize) -> Vec<usize> {
    rows.into_iter()
        .filter(|r| *r >= scroll && *r < (scroll + height).min(w.total))
        .collect()
}

fn check(
    (before, lines, limit, scroll, height, width, head, word_limit, confusing, say): Case,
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
    let head = head_of(head);
    let decor = decor::filled(&kept);
    let w = window(
        &ReadOf {
            kept: &kept,
            head: &head,
            scroll,
            height,
            word_limit,
            decor: &decor,
        },
        &THEMES[0],
    );
    let all = whole(&lines, &head, width);
    let model: Vec<String> = head.iter().map(plain_of).chain(kept.text()).collect();
    let end = w.first + w.lines.len();
    prop_assert_eq!(w.total, model.len(), "the rows of the view");
    prop_assert!(
        w.first <= scroll.saturating_sub(height).min(w.total)
            && end >= (scroll + 2 * height).min(w.total),
        "the window has the screen and a screen above and below it: {}..{}",
        w.first,
        end
    );
    prop_assert!(
        w.lines.len() <= 3 * height,
        "no row outside the window: {}",
        w.lines.len()
    );
    prop_assert_eq!(
        &w.text[..],
        &model[w.first..end],
        "the rows of the model as plain text"
    );
    // The rows of the model that are current: all of them, or the ones above the first block that
    // is not current (DOC-17), which show plainly.
    let current = kept.stale().map_or(usize::MAX, |s| head.len() + s);
    for row in (w.first..end).filter(|row| *row < current) {
        prop_assert_eq!(
            cells(&w.lines[row - w.first..=row - w.first]),
            cells(&all.lines[row..=row]),
            "the row {}",
            row
        );
    }
    if kept.stale().is_some() {
        return Ok(());
    }
    check_marks(
        (&w, &all, &kept),
        (&lines, head.len()),
        (word_limit, scroll, height),
        (confusing, say),
    )
}

/// The words, the row of the word after the limit, the confusing rows on the screen and the row of
/// the say mark of the window `w`, as read mode of the whole note `all` has them.
fn check_marks(
    (w, all, kept): (&ReadShown, &ReadRows, &Kept),
    (lines, head): (&[String], usize),
    (word_limit, scroll, height): (usize, usize, usize),
    (confusing, say): (Vec<prop::sample::Index>, (prop::sample::Index, usize)),
) -> Result<(), TestCaseError> {
    let (words, over) = (
        all.words.iter().sum::<usize>(),
        over_limit(&all.words, word_limit),
    );
    prop_assert_eq!(
        (w.words, w.over_limit),
        (words, over),
        "the words and the row of the word after the limit"
    );
    let marked: Vec<usize> = confusing.iter().map(|i| i.index(lines.len())).collect();
    let near = confusing_in(marked.iter().copied(), (w.line0, &w.line_rows), w.end);
    let far = confusing_in(marked.iter().copied(), (0, &all.rows), all.lines.len());
    prop_assert_eq!(
        on_screen(near, w, scroll, height),
        on_screen(far, w, scroll, height),
        "the confusing rows on the screen"
    );
    let say = (say.0.index(lines.len() + 2), say.1);
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    prop_assert_eq!(
        say_row(kept, head, say),
        source_to_shown_in(&all.text, &all.rows, (&all.code, &[]), &refs, say).0,
        "the row of the say mark"
    );
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-2, DOC-10, DOC-17, BUDGET-1: the window of read mode from the blocks of the model, over
    // random notes, heads, scrolls and widths, has the rows of read mode of the whole note, the
    // words, the row of the word after the limit, the confusing rows and the row of the say mark;
    // with a limit of rows in the model, the rows of the model, styled above the first block that
    // is not current.
    #[test]
    fn the_read_window_is_read_mode_of_the_whole(cases in prop::collection::vec(case(), 1..4)) {
        for c in cases {
            check(c)?;
        }
    }

    // DOC-3, DOC-8, FILES-22, BUDGET-1: the window of a code file from the lines of the model, with
    // the highlight of the cache of the view, has the rows and the colors of the render of the
    // whole file, its line numbers and the line of the cursor in the gutter, over
    // rust, python and toml with comments and strings that span lines, a language that zendo does
    // not know, long lines, scrolls and widths.
    #[test]
    fn the_window_of_a_code_file_has_its_rows_and_line_numbers((lang, lines) in code_file(), scroll in 0usize..80, height in 1usize..16, width in 12usize..50, cursor in 0usize..16) {
        let body = code::render(&lines, lang, width, &THEMES[0]);
        let head = head_of(2);
        let code = iter::repeat_n(false, 2).chain(body.code.iter().copied()).collect();
        let (all, rows, words) = with_head(head.clone(), 2, body);
        let text = all.iter().map(plain_of).collect();
        let all = ReadRows { lines: all, text, rows, words, code };
        let mut kept = Kept::code(lang);
        kept.update(&lines.iter().map(|l| (l.clone(), Mark::None)).collect::<Vec<_>>(), width, None);
        let decor = decor::filled(&kept);
        let w = window(&ReadOf { kept: &kept, head: &head, scroll, height, word_limit: 10, decor: &decor }, &THEMES[0]);
        let end = w.first + w.lines.len();
        prop_assert_eq!(w.total, all.lines.len());
        prop_assert_eq!(cells(&w.lines), cells(&all.lines[w.first..end]), "the rows and their colors");
        prop_assert!(w.first <= scroll.saturating_sub(height).min(w.total) && end >= (scroll + 2 * height).min(w.total));
        let cursor = Some(scroll + cursor % height);
        let gutter = |rows: (usize, &[usize])| code_pane::gutter_rows(rows, scroll, height, cursor);
        prop_assert_eq!(gutter((w.line0, &w.line_rows)), gutter((0, &all.rows)), "the line numbers on the screen");
    }
}

// DOC-10, BUDGET-1, MODEL-7: the window of a long note has the screen and a screen above and below
// it, and colors only the rows of the model there; a scroll by a screen renders no block.
#[test]
fn the_read_window_colors_only_the_rows_of_the_window() {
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
    let head = head_of(3);
    let (renders, colored) = (kept.renders(), counts::rows_colored());
    let of = ReadOf {
        kept: &kept,
        head: &head,
        scroll: 990,
        height: 20,
        word_limit: 100,
        decor: Decor::none(),
    };
    let w = window(&of, &THEMES[0]);
    let n = counts::rows_colored() - colored;
    assert!(
        n <= 60,
        "the rows of three screens are colored, not the 10,000 of the note: {n}"
    );
    assert!(
        w.first <= 970 && w.first + w.lines.len() >= 1030 && w.lines.len() <= 60,
        "a screen above and below: {}..{}",
        w.first,
        w.first + w.lines.len()
    );
    assert_eq!(w.total, 3 + 10_000);
    let colored = counts::rows_colored();
    let w = window(
        &ReadOf {
            scroll: 1_010,
            ..of
        },
        &THEMES[0],
    );
    let n = counts::rows_colored() - colored;
    assert!(n <= 60, "a scroll colors the rows of the window: {n}");
    assert!(
        w.first <= 990 && w.first + w.lines.len() >= 1050 && w.lines.len() <= 60,
        "a screen above and below: {}..{}",
        w.first,
        w.first + w.lines.len()
    );
    assert_eq!(kept.renders(), renders, "no block renders again");
}

// NOTE-25, DOC-19 (D28-4, D28-10): the row of the say mark and the row of the word after the limit
// are rows of the text, under the rows of an annotation of their block.
#[test]
fn the_say_mark_and_the_word_limit_go_under_an_annotation() {
    use crate::text::ink::{Ink, Row};
    use crate::text::markdown::Annotation;
    let by_ann = |line: usize| Annotation::new(line, vec![Row::whole("by Ann", Ink::default())], 1);
    let mut kept = Kept::code("rs");
    kept.update(
        &(0..10)
            .map(|i| (format!("line {i}"), Mark::None))
            .collect::<Vec<_>>(),
        40,
        None,
    );
    kept.annotate(vec![by_ann(4)]);
    let rows: Vec<usize> = (0..=6).map(|col| say_row(&kept, 2, (4, col))).collect();
    assert_eq!(
        rows,
        [2 + kept.rows()[4]; 7],
        "each char of the line is on its row"
    );
    let mut kept = Kept::new(true);
    kept.update(&markdown::plain("one two\n\nthree four\n"), 40, None);
    kept.annotate(vec![by_ann(2)]);
    let w = window(
        &ReadOf {
            kept: &kept,
            head: &head_of(1),
            scroll: 0,
            height: 20,
            word_limit: 2,
            decor: Decor::none(),
        },
        &THEMES[0],
    );
    assert_eq!(
        w.over_limit,
        Some(1 + kept.rows()[2]),
        "the third word, on the row of its line"
    );
}
