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
        "a hard break  ", "<!-- a comment -->", "***",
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
        prop_assert_eq!(text(&parts), text(&whole));
        prop_assert_eq!(&parts.rows, &whole.rows);
        prop_assert_eq!(&parts.words, &whole.words);
    }
}

// DOC-15: a block starts after a blank line outside a fence and outside the front matter.
#[test]
fn a_block_starts_after_a_blank_line_outside_a_fence() {
    let src = plain("---\nkey: v\n---\n# T\n\nprose\nmore\n\n```\na\n\nb\n```\n\n- item\n");
    assert_eq!(blocks(&src), [0..5, 5..8, 8..14, 14..15]);
}
