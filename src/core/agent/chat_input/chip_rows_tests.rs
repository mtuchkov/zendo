//! The rows of the chip window and its scroll (CLAUDE-48, CLAUDE-50, BUDGET-1).
use super::{ChipMove, ChipView, ascii_row_end, marks_row_end, mixed_row_end, simple_row_end};
use proptest::prelude::ProptestConfig;
use proptest::test_runner::RngSeed;
use ratatui::buffer::CellWidth;
use std::{env, iter};
use unicode_width::UnicodeWidthStr;

fn view(lines: &[&str]) -> ChipView {
    ChipView::new(
        "label".into(),
        lines.iter().map(|l| (l.to_string(), false)).collect(),
        1,
    )
}

fn shown(v: &ChipView, width: usize, height: usize) -> Vec<String> {
    v.shown(width, height).map(|(l, _)| l.to_string()).collect()
}

// CLAUDE-48 (W2R-8): a row holds the cells of the window, not as many chars: a combining mark and a
// zero width joiner take no cell, so the rows of a window fill with such text too.
#[test]
fn a_row_holds_the_cells_of_the_window() {
    let marks = view(&[&"e\u{301}".repeat(1_200)]);
    let rows = shown(&marks, 30, 10);
    assert_eq!(rows.len(), 10);
    assert!(
        rows.iter()
            .all(|r| r.chars().count() == 60 && r.width() == 30),
        "{:?}",
        rows[0]
    );
    let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
    let emoji = view(&[&family.repeat(150)]);
    let rows = shown(&emoji, 30, 10);
    assert_eq!(rows.len(), 10, "15 of 2 cells in each row");
    assert!(
        rows.iter().all(|r| *r == family.repeat(15)),
        "{:?}",
        rows[0]
    );
    let wide = view(&["日本語のテキスト"]);
    assert_eq!(
        shown(&wide, 5, 10),
        ["日本", "語の", "テキ", "スト"],
        "a wide char that does not fit goes to the next row"
    );
}

// CLAUDE-48 (W2R-12): a row holds whole grapheme clusters, with the cells that the screen draws: a
// flag, an emoji with a skin tone, an Indic cluster, and a char with a zero width joiner before a
// control char.
#[test]
fn a_row_holds_whole_clusters() {
    assert_eq!(shown(&view(&["🇩🇪🇫🇷🇯🇵"]), 3, 10), ["🇩🇪", "🇫🇷", "🇯🇵"]);
    assert_eq!(
        shown(&view(&[&"👍🏽".repeat(6)]), 4, 10),
        ["👍🏽👍🏽"; 3],
        "a skin tone takes 2 cells with its emoji"
    );
    for width in 1..6 {
        let rows = shown(&view(&["हिन्दी किताब"]), width, 20);
        let clusters = |r: &str| {
            unicode_segmentation::UnicodeSegmentation::graphemes(r, true)
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let whole = clusters(&rows.concat());
        assert_eq!(
            rows.iter().flat_map(|r| clusters(r)).collect::<Vec<_>>(),
            whole,
            "no row starts inside a cluster at {width}"
        );
    }
    assert_eq!(
        shown(&view(&["a\u{200D}\tb"]), 1, 10),
        ["a\u{200D}\t", "b"],
        "the a draws in a cell"
    );
    assert_eq!(
        shown(&view(&[&"ｶﾞ".repeat(5)]), 10, 10),
        ["ｶﾞｶﾞｶﾞ", "ｶﾞｶﾞ"],
        "a halfwidth sound mark takes a cell (W2R-16)"
    );
    for text in [
        "ｶﾞﾊﾟﾞ日本🇩🇪👍🏽",
        "e\u{301}\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}x",
    ] {
        for width in 2..8 {
            let cells = |r: &str| {
                unicode_segmentation::UnicodeSegmentation::graphemes(r, true)
                    .map(|g| usize::from(CellWidth::cell_width(g)))
                    .sum::<usize>()
            };
            let one = |r: &str| {
                unicode_segmentation::UnicodeSegmentation::graphemes(r, true).count() == 1
            };
            assert!(
                shown(&view(&[text]), width, 20)
                    .iter()
                    .all(|r| cells(r) <= width || one(r)),
                "{text} at {width}: the cells that ratatui draws"
            );
        }
    }
}

// CLAUDE-48 (W2R-14): a mark wider than the row goes into a row of its own; control chars take no
// cell, as on the screen.
#[test]
fn wide_marks_and_control_chars() {
    assert_eq!(shown(&view(&["日本"]), 1, 10), ["日", "本"]);
    assert_eq!(
        shown(&view(&["a\u{1b}b\u{7}c\u{7f}"]), 3, 10),
        ["a\u{1b}b\u{7}c\u{7f}"]
    );
    assert_eq!(shown(&view(&["x\r\ny"]), 2, 10), ["x\r\ny"]);
}

// CLAUDE-48: a line wraps after its last white space that fits; a word longer than the row is
// cut; an empty line is one row.
#[test]
fn a_line_wraps_at_its_words() {
    assert_eq!(
        shown(&view(&["alpha beta gamma"]), 11, 10),
        ["alpha beta ", "gamma"]
    );
    assert_eq!(shown(&view(&["abcdefghij"]), 4, 10), ["abcd", "efgh", "ij"]);
    assert_eq!(
        shown(&view(&["", "", "a"]), 4, 10),
        ["", "", "a"],
        "each empty line is a row"
    );
    assert_eq!(
        shown(&view(&["a\tb"]), 4, 10),
        ["a\tb"],
        "a tab takes no cell, as on the screen"
    );
}

// CLAUDE-50 (W2R-9): the scroll reaches each row of a line that has more rows than the window:
// a row down, a row up, the bottom and the top.
#[test]
fn the_scroll_reaches_each_row_of_a_long_line() {
    let mut v = view(&[&"x".repeat(1_000)]);
    for row in 1..25 {
        v.scroll_rows(ChipMove::Rows(1), 40);
        assert_eq!((v.scroll, v.at), (0, row * 40));
    }
    v.scroll_rows(ChipMove::Rows(1), 40);
    assert_eq!(v.at, 960, "the last row is the end");
    v.scroll_rows(ChipMove::Rows(-1), 40);
    assert_eq!(v.at, 920);
    v.scroll_rows(ChipMove::Top, 40);
    assert_eq!((v.scroll, v.at), (0, 0));
    v.scroll_rows(ChipMove::Bottom, 40);
    assert_eq!((v.scroll, v.at), (0, 960));
    assert_eq!(shown(&v, 40, 10), ["x".repeat(40)]);
}

// CLAUDE-50 (W2R-9): a page of the height of the window starts at the row after the last row that
// showed: no row is skipped, up or down, also where lines wrap.
#[test]
fn a_page_moves_by_the_rows_that_show() {
    let lines: Vec<String> = (0..30)
        .map(|i| {
            if i % 3 == 0 {
                format!("{i} {}", "w ".repeat(30))
            } else {
                format!("{i}")
            }
        })
        .collect();
    let mut v = ChipView::new(
        "label".into(),
        lines.into_iter().map(|l| (l, false)).collect(),
        1,
    );
    let all: Vec<String> = v
        .rows_at(0, 0, 20)
        .map(|(l, s, e)| v.lines[l].0[s..e].to_string())
        .collect();
    let mut seen = Vec::new();
    loop {
        seen.extend(shown(&v, 20, 7));
        let before = (v.scroll, v.at);
        v.scroll_rows(ChipMove::Rows(7), 20);
        if (v.scroll, v.at) == before || seen.len() >= all.len() {
            break;
        }
    }
    assert_eq!(seen[..all.len()], all[..], "each row shows once, in order");
    let bottom = (v.scroll, v.at);
    v.scroll_rows(ChipMove::Rows(-7), 20);
    v.scroll_rows(ChipMove::Rows(7), 20);
    assert_eq!(
        (v.scroll, v.at),
        bottom,
        "a page up and a page down come back"
    );
}

// CLAUDE-50: after the window changes its width, the scroll keeps its place in the text, and a
// row up goes to the start of the row that holds it.
#[test]
fn a_new_width_keeps_the_place_of_the_scroll() {
    let mut v = view(&[&"y".repeat(100)]);
    v.scroll_rows(ChipMove::Rows(3), 20);
    assert_eq!(v.at, 60);
    assert_eq!(shown(&v, 25, 1), ["y".repeat(25)]);
    v.scroll_rows(ChipMove::Rows(-1), 25);
    assert_eq!(
        v.at, 50,
        "the start of the row of 25 cells that holds byte 60"
    );
}

// BUDGET-1 (W2R-1): the window of one line of 1,000,000 bytes takes the rows of the window only.
#[test]
fn the_rows_of_the_window_come_from_the_scroll() {
    let mut v = view(&[&"z".repeat(1_000_000)]);
    v.scroll_rows(ChipMove::Bottom, 400);
    assert_eq!(v.at, 999_600);
    assert_eq!(shown(&v, 400, 50).len(), 1);
}

proptest::proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // CLAUDE-48, BUDGET-1: the quick end of a row of printable ASCII is the end that the marks of
    // the line give, at each start and each width.
    #[test]
    fn the_ascii_row_ends_where_the_marks_end(line in "[ a-c~\t\u{7f}\u{301}\u{200D}\u{1F1E9}\u{1F3FD}é]{0,60}", width in 1usize..12) {
        let starts = iter::successors(Some(0), |&s| (s < line.len()).then(|| marks_row_end(&line, s, width)));
        for from in starts.filter(|s| *s < line.len()) {
            if let Some(end) = ascii_row_end(line.as_bytes(), from, width) {
                proptest::prop_assert_eq!(end, marks_row_end(&line, from, width), "from {}", from);
            }
        }
    }
}

// BUDGET-1, CLAUDE-50 (W2R-13): the moves up keep the row starts of the line of the scroll for
// the width of the window: up, a page up and the end do not wrap that line again; a new width
// does.
#[test]
fn a_move_up_does_not_wrap_its_line_again() {
    let mut v = view(&[&"слово ".repeat(20_000)]);
    v.scroll_rows(ChipMove::Bottom, 40);
    let made = v.starts.made;
    v.scroll_rows(ChipMove::Rows(-1), 40);
    v.scroll_rows(ChipMove::Rows(-10), 40);
    v.scroll_rows(ChipMove::Bottom, 40);
    v.scroll_rows(ChipMove::Rows(-3), 40);
    assert_eq!(v.starts.made, made, "the line was wrapped again");
    let at = v.at;
    v.scroll_rows(ChipMove::Rows(-1), 30);
    assert!(
        v.at < at && v.starts.made == made + 1,
        "a new width wraps the line again"
    );
}

// CLAUDE-48 (W2R-13, W2R-15): the rows of mixed text, where simple chars go with no work of the
// clusters, are the rows that its clusters give.
proptest::proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    #[test]
    fn the_rows_of_mixed_text_end_where_the_clusters_end(line in "[ a~яЖé日本ア한ｶﾞ\u{a0}\u{301}\u{483}\u{11a8}\u{1F3FD}\u{1F44D}\u{1F1E9}\u{200D}\u{93e}\u{915}\t\r\n\u{7f}]{0,60}", width in 1usize..12) {
        let starts = iter::successors(Some(0), |&s| (s < line.len()).then(|| marks_row_end(&line, s, width)));
        for from in starts.filter(|s| *s < line.len()) {
            proptest::prop_assert_eq!(mixed_row_end(&line, from, width), marks_row_end(&line, from, width), "from {}", from);
            if let Some(end) = simple_row_end(&line, from, width) {
                proptest::prop_assert_eq!(end, marks_row_end(&line, from, width), "simple from {}", from);
            }
        }
    }
}

// BUDGET-1, CLAUDE-50 (W2R-15): a move up at the first row of a line does not wrap that line, and
// the window keeps the row starts of the line above too: up and down at the edge of two long
// lines wrap the line above once.
#[test]
fn a_move_up_at_the_edge_of_two_lines_wraps_once() {
    let line = "слово ".repeat(5_000);
    let mut v = view(&[&line, &line]);
    (v.scroll, v.at) = (1, 0);
    let made = v.starts.made;
    v.scroll_rows(ChipMove::Rows(-1), 40);
    assert_eq!(
        (v.scroll, v.starts.made),
        (0, made + 1),
        "only the line above is wrapped"
    );
    v.scroll_rows(ChipMove::Rows(1), 40);
    v.scroll_rows(ChipMove::Rows(-1), 40);
    v.scroll_rows(ChipMove::Rows(1), 40);
    v.scroll_rows(ChipMove::Rows(-2), 40);
    assert_eq!(
        v.starts.made,
        made + 1,
        "the row starts of the line above stay"
    );
    v.scroll_rows(ChipMove::Rows(12), 40);
    v.scroll_rows(ChipMove::Rows(-1), 40);
    v.scroll_rows(ChipMove::Rows(-20), 40);
    v.scroll_rows(ChipMove::Rows(20), 40);
    v.scroll_rows(ChipMove::Rows(-1), 40);
    assert_eq!(
        v.starts.made,
        made + 2,
        "the line of the scroll and the line above stay wrapped"
    );
}
