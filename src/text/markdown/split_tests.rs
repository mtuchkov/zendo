//! The blocks of a document render as the whole document (DOC-7, DOC-15, DOC-16).
use super::*;
use crate::core::ui::theme::THEMES;
use proptest::prelude::*;

fn text(r: &Rendered) -> Vec<String> {
    r.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect()
}

/// The lines that a document is made of: each kind that markdown reads in its own way.
fn line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "", "", "", "# Title", "## Section", "A paragraph of prose that is long enough to wrap at a narrow width.",
        "and the next line of it", "- an item", "  - a sub item", "1. a numbered item", "> a quote",
        "> more of the quote", "```", "```rust", "fn main() {}", "| a | b |", "|---|---|", "| 1 | 2 |",
        "---", "key: value", "Text with **bold**, `code` and a [link](http://x.y).", "WHEN this THEN that SHALL hold.",
        "a hard break  ", "<!-- a comment -->", "***", "#tag #other", "  - [ ] an indented task", "* a star item", "+ a plus item",
        "- - -", "> - an item in a quote", "a break\\", "  ## an indented heading", "~~~", "    indented code",
        "/* a comment", "the end of it */", "```py", "\"\"\"",
    ])
    .prop_map(str::to_string)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 2000,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-7, DOC-15, DOC-16: each block renders alone, with the state of the parse at its start, and
    // the blocks put together are the whole document: the same rows, the same row of each source
    // line, the same words.
    #[test]
    fn the_blocks_render_as_the_whole_document(lines in prop::collection::vec(line(), 0..40), width in 12usize..60, skip in any::<bool>()) {
        let src: Vec<(String, Mark)> = lines.iter().map(|l| (l.clone(), Mark::None)).collect();
        let t = &THEMES[0];
        let whole = render_text(&src, width, t, skip, None, false);
        let parts = render_blocks(&src, width, t, skip);
        prop_assert_eq!(&parts.lines, &whole.lines);
        prop_assert_eq!(&parts.rows, &whole.rows);
        prop_assert_eq!(&parts.words, &whole.words);
        prop_assert_eq!(&parts.starts, &whole.starts);
        prop_assert_eq!(&parts.code, &whole.code);
    }

    // DOC-7, NOTE-31, D11-4, DOC-26: through one store, a run of edits, moves of the cursor line,
    // widths and themes gives each time the write mode of the whole: the styled rows, their words,
    // the row of each source line, the starts and the marks of code; the store keeps the blocks of
    // the last render and, of earlier renders, at most `SPARE_ROWS` rows.
    #[test]
    fn a_store_of_blocks_follows_edits_moves_widths_and_themes(steps in prop::collection::vec((prop::collection::vec(line(), 1..20), any::<prop::sample::Index>(), 12usize..40, 0usize..2), 1..6)) {
        let mut store = BlockStore::default();
        for (lines, raw, width, theme) in steps {
            let src: Vec<(String, Mark)> = lines.into_iter().map(|l| (l, Mark::None)).collect();
            let t = &THEMES[theme];
            let raw = Some(raw.index(src.len()));
            let whole = render_text(&src, width, t, true, raw, true);
            let parts = store.render(&src, raw, width, t);
            prop_assert_eq!(&parts.lines, &whole.lines);
            prop_assert_eq!(&parts.words, &whole.words);
            prop_assert_eq!(&parts.rows, &whole.rows);
            prop_assert_eq!(&parts.starts, &whole.starts);
            prop_assert_eq!(&parts.code, &whole.code);
            let (rows, used) = store.rows();
            prop_assert!(used <= parts.lines.len() + blocks(&src).len(), "a block of the last render counts its rows, one at least");
            prop_assert!(rows <= used + super::super::store::SPARE_ROWS, "the store keeps at most the spare rows of earlier renders");
        }
    }

    // DOC-7, NOTE-31: write mode block by block, each from the state at its start and with the
    // cursor line as source in its block, is write mode of the whole document: the same rows, the
    // same row of each source line, the same starts and marks of code.
    #[test]
    fn write_mode_by_blocks_is_write_mode_of_the_whole(lines in prop::collection::vec(line(), 1..40), width in 12usize..60, raw in any::<prop::sample::Index>()) {
        let src: Vec<(String, Mark)> = lines.into_iter().map(|l| (l, Mark::None)).collect();
        let t = &THEMES[0];
        let raw = Some(raw.index(src.len()));
        let whole = render_text(&src, width, t, true, raw, true);
        let parts = render_live_blocks(&src, raw, |part, at, raw| std::rc::Rc::new(render_block(part, width, t, at, raw)));
        prop_assert_eq!(text(&parts), text(&whole));
        prop_assert_eq!(&parts.rows, &whole.rows);
        prop_assert_eq!(&parts.starts, &whole.starts);
        prop_assert_eq!(&parts.code, &whole.code);
    }

    // DOC-2, NOTE-31: the rows of write mode with no line as source are the rows of read mode
    // (text, rows, words): one geometry serves both modes, and write mode knows where each row
    // starts in the source.
    #[test]
    fn live_rows_without_a_source_line_are_the_read_rows(lines in prop::collection::vec(line(), 0..40), width in 12usize..60) {
        let src: Vec<(String, Mark)> = lines.into_iter().map(|l| (l, Mark::None)).collect();
        let t = &THEMES[0];
        let read = render_text(&src, width, t, true, None, false);
        let live = render_text(&src, width, t, true, None, true);
        prop_assert_eq!(text(&live), text(&read));
        prop_assert_eq!(&live.rows, &read.rows);
        prop_assert_eq!(&live.words, &read.words);
        prop_assert_eq!(live.starts.len(), live.lines.len());
    }
}

// DOC-15: a block starts after a blank line outside the front matter, in a fence too.
#[test]
fn a_block_starts_after_a_blank_line() {
    let src = plain("---\nkey: v\n\nk: w\n---\n# T\n\nprose\nmore\n\n```\na\n\n\nb\n```\n\n- item\n");
    assert_eq!(blocks(&src), [0..5, 5..7, 7..10, 10..14, 14..17, 17..18]);
}

// DOC-7: a move of the cursor within one block renders that block again, as write mode of the
// whole shows it; a render of the same text and cursor renders nothing.
#[test]
fn a_store_renders_only_the_blocks_that_change() {
    let t = &THEMES[0];
    let src: Vec<(String, Mark)> = ["#tagone", "#tagtwo", "", "- one **a**", "- two **b**", "", "after"].iter().map(|l| (l.to_string(), Mark::None)).collect();
    let mut store = BlockStore::default();
    let first = store.render(&src, Some(0), 40, t);
    assert_eq!(text(&first), text(&render_text(&src, 40, t, true, Some(0), true)));
    let made = store.made();
    let same = store.render(&src, Some(0), 40, t);
    assert_eq!(store.made(), made, "the same render makes no block");
    assert_eq!(text(&same), text(&first));
    for raw in [1, 4, 3] {
        let before = store.made();
        let moved = store.render(&src, Some(raw), 40, t);
        assert!(store.made() > before, "a move to line {raw} makes a block");
        assert_eq!(text(&moved), text(&render_text(&src, 40, t, true, Some(raw), true)), "line {raw}");
    }
}

// DOC-26: the store keeps the blocks of earlier texts: a fence opened and closed again finds the
// blocks after it with no render; past the limit of rows, the blocks used longest ago go first,
// and the blocks of the last render stay.
#[test]
fn a_store_keeps_the_blocks_of_earlier_texts_within_a_limit() {
    let t = &THEMES[0];
    let src = |lines: &[String]| -> Vec<(String, Mark)> { lines.iter().map(|l| (l.clone(), Mark::None)).collect() };
    let mut lines: Vec<String> = (0..40).map(|k| if k % 2 == 0 { format!("paragraph {k}") } else { String::new() }).collect();
    let mut store = BlockStore::default();
    store.render(&src(&lines), Some(1), 40, t);
    lines[1] = "```".into();
    store.render(&src(&lines), Some(1), 40, t);
    lines[1] = String::new();
    let before = store.made();
    store.render(&src(&lines), Some(1), 40, t);
    assert!(store.made() - before <= 1, "only the block of the cursor line renders: {}", store.made() - before);
    let big: Vec<String> = (0..super::super::store::SPARE_ROWS * 2).map(|k| if k % 2 == 0 { format!("other {k}") } else { String::new() }).collect();
    store.render(&src(&big), None, 40, t);
    let (rows, used) = store.rows();
    assert!(used >= super::super::store::SPARE_ROWS, "the last render keeps its blocks: {used}");
    assert!(rows <= used + super::super::store::SPARE_ROWS, "{rows} rows, {used} of the last render");
    let before = store.made();
    store.render(&src(&big), None, 40, t);
    assert_eq!(store.made(), before, "the blocks of the last render stay");
}

// DOC-7, DOC-16: a block is the same only with the same state of the parse and the same theme: the
// title and a later heading of the same text, and a new theme, render as the whole does.
#[test]
fn a_store_keys_its_blocks_by_state_and_theme() {
    let src: Vec<(String, Mark)> = ["# A", "", "# A", "", "text"].iter().map(|l| (l.to_string(), Mark::None)).collect();
    let mut store = BlockStore::default();
    for t in [&THEMES[0], &THEMES[1], &THEMES[0]] {
        let parts = store.render(&src, Some(4), 40, t);
        assert_eq!(parts.lines, render_text(&src, 40, t, true, Some(4), true).lines);
    }
}

// DOC-7, BUDGET-1: a list with no blank line is a block for each item, so a move of the cursor in
// it renders one item, not the list.
#[test]
fn each_item_of_a_list_is_a_block() {
    let src: Vec<(String, Mark)> = ["- one", "- two", "  goes on", "- three", "## Head", "text", "  - nested", "  ## indented"].iter().map(|l| (l.to_string(), Mark::None)).collect();
    assert_eq!(blocks(&src), [0..1, 1..3, 3..4, 4..6, 6..7, 7..8].to_vec());
}

/// A note with a fence of rust that is open to its end, as when the user just typed the fence: a
/// comment that goes on over a blank line, and 1,000 lines of code after it.
fn open_fence() -> Vec<(String, Mark)> {
    let head = ["# Note", "", "```rust", "/* a comment", "", "still the comment */"].map(str::to_string);
    let code = (0..1000).map(|k| if k % 7 == 6 { String::new() } else { format!("let x{k} = \"{k}\"; // {k}") });
    head.into_iter().chain(code).map(|l| (l, Mark::None)).collect()
}

// DOC-15, DOC-7: a fence that is open to the end of the note is a run of blocks, and each piece
// renders from the fence at its start as the same lines in the whole note, with the colors of
// the code: the comment goes on into the piece after the blank line.
#[test]
fn an_open_fence_is_a_run_of_blocks_that_render_as_the_whole() {
    let src = open_fence();
    let parts = blocks(&src);
    assert!(parts.len() > 100, "a block starts after each blank line of the fence: {}", parts.len());
    assert!(parts.iter().all(|r| r.len() <= 33), "no block holds more than 32 lines of the fence");
    let t = &THEMES[0];
    let whole = render_text(&src, 40, t, true, None, false);
    let pieces = render_blocks(&src, 40, t, true);
    assert_eq!(pieces.lines, whole.lines);
    assert_eq!(pieces.rows, whole.rows);
    assert_eq!(pieces.code, whole.code);
    let still = &whole.lines[whole.rows[5]];
    let comment = still.spans.iter().find(|s| s.content.contains("still")).expect("the line shows");
    assert!(comment.style.add_modifier.contains(ratatui::style::Modifier::ITALIC), "the comment goes on after the blank line");
    let live = render_text(&src, 40, t, true, Some(500), true);
    let live_pieces = render_live_blocks(&src, Some(500), |part, at, raw| std::rc::Rc::new(render_block(part, 40, t, at, raw)));
    assert_eq!(live_pieces.lines, live.lines);
    assert_eq!(live_pieces.starts, live.starts);
}

// DOC-15, DOC-7: a fence with no blank line is a block each 32 lines, and a run of table rows in
// it stays in one block, as the whole note shows it.
#[test]
fn a_long_fence_is_a_block_each_32_lines() {
    let body = (0..100).map(|k| format!("line {k}"));
    let src: Vec<(String, Mark)> = std::iter::once("```".to_string()).chain(body).chain(["```".into(), "after".into()]).map(|l| (l, Mark::None)).collect();
    assert_eq!(blocks(&src), [0..33, 33..65, 65..97, 97..103]);
    let rows = ["| a | b |", "|---|---|", "| 1 | 2 |", "| 3 | 4 |"].map(str::to_string);
    let table: Vec<(String, Mark)> = std::iter::once("```".to_string()).chain((0..30).map(|k| format!("line {k}"))).chain(rows).map(|l| (l, Mark::None)).collect();
    assert_eq!(blocks(&table), vec![0..35], "the rows of a table are not cut");
    let header = ["| a | b |", "| c | d |", "|---|---|", "| 1 | 2 |"].map(str::to_string);
    let late: Vec<(String, Mark)> = std::iter::once("```".to_string()).chain((0..31).map(|k| format!("line {k}"))).chain(header).map(|l| (l, Mark::None)).collect();
    assert_eq!(blocks(&late), vec![0..33, 33..36], "a table starts at the row over its separator");
    let t = &THEMES[0];
    for src in [&src, &table, &late] {
        assert_eq!(render_blocks(src, 30, t, false).lines, render_text(src, 30, t, false, None, false).lines);
    }
}

// DOC-15, DOC-10 (D15-4): bar lines in a fence that are no table, with no separator row, are cut
// each 32 lines like other code, and the pieces render as the whole note.
#[test]
fn bar_lines_that_are_no_table_are_cut_in_a_fence() {
    let src: Vec<(String, Mark)> = std::iter::once("```sh".to_string()).chain((0..2000).map(|k| format!("| grep x{k}"))).map(|l| (l, Mark::None)).collect();
    let parts = blocks(&src);
    assert!(parts.iter().all(|r| r.len() <= 33), "no block holds more than 32 lines of the fence");
    assert_eq!(parts.len(), 63, "a block each 32 lines: {}", parts.len());
    let t = &THEMES[0];
    let (whole, pieces) = (render_text(&src, 30, t, false, None, false), render_blocks(&src, 30, t, false));
    assert_eq!((text(&pieces), pieces.rows, pieces.code), (text(&whole), whole.rows, whole.code));
}

// DOC-9, BUDGET-1 (D15-1): the pieces of a fence come from a cache of the highlight, keyed by the
// state of the fence at their start and their lines: once the blocks rendered, the whole note and
// the blocks again render with no line highlighted again.
#[test]
fn the_pieces_of_a_fence_come_from_a_cache() {
    // Lines of this test only: the cache is shared by the tests of the process.
    let salt = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let src: Vec<(String, Mark)> = open_fence().into_iter().map(|(l, m)| (l.replace("let x", &format!("let s{salt}x")), m)).chain([("```".to_string(), Mark::None)]).collect();
    let t = &THEMES[0];
    let parts = render_blocks(&src, 40, t, true);
    let before = crate::text::highlight::parsed();
    assert!(before > 1000, "the blocks highlight the lines of the fence once");
    let whole = render_text(&src, 40, t, true, None, false);
    assert_eq!(crate::text::highlight::parsed() - before, 0, "the whole note highlights no line again");
    assert_eq!(whole.lines, parts.lines);
    render_blocks(&src, 40, t, true);
    assert_eq!(crate::text::highlight::parsed() - before, 0, "the blocks again highlight no line");
}

/// The state of the parse at the start of each block.
fn states(src: &[(String, Mark)]) -> Vec<Parse> {
    let mut at = Parse::start(true);
    let t = &THEMES[0];
    blocks(src)
        .into_iter()
        .map(|r| {
            let end = render_from(&src[r], 40, t, at.clone(), None, false).1;
            std::mem::replace(&mut at, end)
        })
        .collect()
}

// DOC-16: a piece of a fence is the same block as an old one only with the same state of the fence
// at its start: the same text in a fence and out of it are two blocks; a change of a line of a
// fence with a language that changes the state of its highlight (an open comment) changes the
// state at each later piece of that fence, and at no block after the fence; a change that leaves
// the state as it was changes no state after it (D15-2).
#[test]
fn a_piece_of_a_fence_carries_the_fence_above_it() {
    let inside = plain("```rust\nlet a = 1;\n\nlet b = 2;\n\nlet c = 3;\n```\n\nafter\n");
    let outside = plain("```rust\nlet a = 1;\n```\n\nlet b = 2;\n\nlet c = 3;\n\nafter\n");
    let (bi, bo) = (blocks(&inside), blocks(&outside));
    assert_eq!(inside[bi[1].clone()], outside[bo[1].clone()], "the same text");
    assert_ne!(states(&inside)[1], states(&outside)[1], "in a fence and out of it");
    let changed = plain("```rust\nlet a = /* 1;\n\nlet b = 2;\n\nlet c = 3;\n```\n\nafter\n");
    let (before, after) = (states(&inside), states(&changed));
    assert_eq!(before.len(), 4);
    assert_eq!(before[0], after[0]);
    assert_ne!(before[1], after[1], "the piece after the change");
    assert_ne!(before[2], after[2], "each later piece of the fence");
    assert_eq!(before[3], after[3], "the block after the fence");
    let same = plain("```rust\nlet ab = 1;\n\nlet b = 2;\n\nlet c = 3;\n```\n\nafter\n");
    assert_eq!(states(&same), before, "the same state of the highlight after the change");
    let hash = |p: &Parse| crate::core::ui::stamp(p);
    assert_eq!(states(&same).iter().map(hash).collect::<Vec<_>>(), before.iter().map(hash).collect::<Vec<_>>(), "the same hash");
    assert_ne!(hash(&before[2]), hash(&after[2]), "another state, another hash");
}

// DOC-15, DOC-16: a fence with no language has no colors, so a change of a line of it changes
// no state at the pieces after it.
#[test]
fn a_change_in_a_fence_with_no_colors_keeps_the_pieces_after_it() {
    let (a, b) = (plain("```\nlet a = 1;\n\nlet b = 2;\n\nlet c = 3;\n"), plain("```\nlet a = /* 1;\n\nlet b = 2;\n\nlet c = 3;\n"));
    let (before, after) = (states(&a), states(&b));
    assert_eq!(before.len(), 3);
    assert_eq!(before, after);
    assert!(before[1].fence.is_some(), "the piece starts in the fence");
}

/// The lines of long fences: code whose colors go on over lines, blank lines, and rows of a table.
fn fence_line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "", "", "```", "```rust", "```py", "```rs file", "let x = 1;", "/* a comment", "the end of it */", "let s = \"a string",
        "that ends\";", "\"\"\"", "def f():", "| a | b |", "|---|---|", "prose after", "# Title", "- an item",
        "  ```rust", "````", "```klingon", "---", "key: value", "| grep x",
    ])
    .prop_map(str::to_string)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 300,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-7, DOC-15, DOC-16: long fences are runs of blocks, and the blocks put together render as
    // the whole note, with the colors of the code; in write mode through one store too.
    #[test]
    fn the_pieces_of_long_fences_render_as_the_whole(steps in prop::collection::vec((prop::collection::vec(fence_line(), 1..120), any::<prop::sample::Index>(), 12usize..60), 1..4)) {
        let t = &THEMES[0];
        let mut store = BlockStore::default();
        for (lines, raw, width) in steps {
            let src: Vec<(String, Mark)> = lines.into_iter().map(|l| (l, Mark::None)).collect();
            let whole = render_text(&src, width, t, false, None, false);
            let parts = render_blocks(&src, width, t, false);
            prop_assert_eq!(&parts.lines, &whole.lines);
            prop_assert_eq!(&parts.rows, &whole.rows);
            prop_assert_eq!(&parts.words, &whole.words);
            prop_assert_eq!(&parts.code, &whole.code);
            let raw = Some(raw.index(src.len()));
            let live = render_text(&src, width, t, true, raw, true);
            let stored = store.render(&src, raw, width, t);
            prop_assert_eq!(&stored.lines, &live.lines);
            prop_assert_eq!(&stored.rows, &live.rows);
            prop_assert_eq!(&stored.words, &live.words);
            prop_assert_eq!(&stored.starts, &live.starts);
            prop_assert_eq!(&stored.code, &live.code);
        }
    }
}

/// The lines of a message of the chat: the lines of a document and of long fences, and code with
/// tabs, wide chars and lines longer than the pane.
fn chat_line() -> impl Strategy<Value = String> {
    let more = prop::sample::select(vec![
        "\tlet tab = 1;\t// a tab", "let a_long_name_that_overflows_the_pane = compute(alpha, beta, gamma, delta, epsilon, zeta);",
        "let 世界 = \"漢字の行が長く続いてペインの幅を超える\";", "    \tmixed indent", "fn f() { /* 😀 wide */ }",
    ])
    .prop_map(str::to_string);
    prop_oneof![line(), fence_line(), more]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 500,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // VIEW-6, BUDGET-1: the count of the rows of a message of the chat with no colors of code is the
    // count of the rows of its render, at each width and theme: the sums of the transcript stay true
    // for a message that no draw rendered yet.
    #[test]
    fn the_count_of_the_rows_is_the_count_of_the_render(lines in prop::collection::vec(chat_line(), 0..60), width in 4usize..120, theme in 0usize..2) {
        let src: Vec<(String, Mark)> = lines.into_iter().map(|l| (l, Mark::None)).collect();
        prop_assert_eq!(count_rows(&src, width), super::render(&src, width, &THEMES[theme], false).lines.len());
    }
}

/// A line of front matter, often longer than the pane: words that the YAML highlight cuts into
/// pieces.
fn front_line() -> impl Strategy<Value = String> {
    let words = prop::sample::select(vec![
        "status:", "note:", "\"a", "quoted", "2026-11-18", "¯\\_(ツ)_/¯", "漢字の行", "word,", "longerwordthatwraps", "-", "x:", "\\\"",
        "`code`", "(a)", "a.b.c", "#", "'single'",
    ]);
    let head = prop::sample::select(vec!["key: ", "note: \"", "  - \"", ""]);
    (head, prop::collection::vec(words, 3..60)).prop_map(|(head, words)| format!("{head}{}", words.join(" ")))
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 1000,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // VIEW-6, BUDGET-1: the count of the rows of a message that starts with front matter is the
    // count of the rows of its render: a long line of the front matter wraps by its pieces in both.
    #[test]
    fn the_count_of_front_matter_is_the_count_of_the_render(front in prop::collection::vec(front_line(), 1..4), closed in any::<bool>(), width in 18usize..160) {
        let mut lines = vec!["---".to_string()];
        lines.extend(front);
        if closed {
            lines.extend(["---".to_string(), "Text after.".to_string()]);
        }
        let src: Vec<(String, Mark)> = lines.into_iter().map(|l| (l, Mark::None)).collect();
        prop_assert_eq!(count_rows(&src, width), super::render(&src, width, &THEMES[0], false).lines.len());
    }
}
