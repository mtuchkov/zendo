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

    // DOC-7, NOTE-31, D11-4: through one store, a run of edits, moves of the cursor line, widths and
    // themes gives each time the write mode of the whole: the styled rows, their words, the row of
    // each source line, the starts and the marks of code; the store keeps only the blocks of the
    // last render.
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
            prop_assert!(store.len() <= blocks(&src).len(), "the store keeps the blocks of the last render");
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

// DOC-15: a block starts after a blank line outside a fence and outside the front matter.
#[test]
fn a_block_starts_after_a_blank_line_outside_a_fence() {
    let src = plain("---\nkey: v\n---\n# T\n\nprose\nmore\n\n```\na\n\nb\n```\n\n- item\n");
    assert_eq!(blocks(&src), [0..3, 3..5, 5..8, 8..14, 14..15]);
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
