//! The layout of markdown reads no theme (MODEL-7): its rows with no theme, in the colors of each
//! theme, are the render in that theme.
use super::{
    Inked, Mark, Rendered, inked, inked_blocks, inked_live, raw_inked, raw_rows, render,
    render_blocks, render_live,
};
use crate::core::shared::ink;
use crate::core::shared::theme::{THEMES, Theme};
use crate::testing::assert_cells;
use crate::text::code;
use proptest::prelude::{
    Just, ProptestConfig, Strategy, any, prop, prop_assert_eq, prop_oneof, proptest,
};
use proptest::test_runner::RngSeed;
use zendo_test_support::testing;

/// The lines of a text: each kind that markdown reads in its own way, with the inline marks, wide
/// chars, long words, tables with code in a cell, fences with a language and with none.
fn line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "",
        "",
        "",
        "# Title",
        "## Section",
        "### A third heading that is long enough to wrap at a narrow width",
        "A paragraph of prose that is long enough to wrap at a narrow width.",
        "and the next line of it",
        "- an item",
        "  - a sub item",
        "1. a numbered item",
        "- [ ] a task",
        "- [x] a done task with *italic* words that go on over the width",
        "> a quote",
        "> a quote with **bold** and `code` and a [[link]] that wraps at the narrow widths",
        "```",
        "```rust",
        "```sh",
        "```klingon",
        "~~~",
        "~~~~rust",
        "````",
        "``` no close",
        "fn main() { let s = \"a string\"; } // a comment",
        "ls -la | grep x",
        "\tlet tab = 1;\t// a tab",
        "let 世界 = \"漢字の行が長く続いてペインの幅を超える\";",
        "| a | b |",
        "|---|---|",
        "|:--|--:|",
        "| 1 | 2 |",
        "| `code` in a cell | **bold** and a very long cell that must wrap in its column |",
        "| a \\| b | [[link]] #tag |",
        "---",
        "key: value",
        "note: \"a quoted 2026-11-18 word, longerwordthatwraps - x: `code` (a) # 'single'\"",
        "Text with **bold**, `code` and a [link](http://x.y).",
        "WHEN this THEN that SHALL hold.",
        "#tag #other",
        "see #tag-1, and IF.",
        "*italic* _under_ ***both*** <u>line</u> **bold `code` in it** and [[a note]]",
        "#nottag#x a*b*c snake_case _x_ **unclosed `code",
        "averyveryveryveryveryveryveryveryveryveryveryveryverylongwordwithnospacesthatmusthardwrap",
        "漢字の行が長く続いてペインの幅を超える 😀 😀😀",
        "  indented prose that wraps with its indent kept on each row",
        "a hard break  ",
        "***",
        "    indented code",
    ])
    .prop_map(str::to_string)
}

fn text() -> impl Strategy<Value = Vec<(String, Mark)>> {
    let mark = prop_oneof![8 => Just(Mark::None), 1 => Just(Mark::Added), 1 => Just(Mark::Removed)];
    (any::<bool>(), prop::collection::vec((line(), mark), 0..30)).prop_map(|(front, lines)| {
        front
            .then(|| ("---".to_string(), Mark::None))
            .into_iter()
            .chain(lines)
            .collect()
    })
}

fn assert_same(got: &Inked, want: &Rendered, t: &Theme, what: &str) {
    assert_cells(&got.lines, &want.lines, t, what);
    assert_eq!(
        (&got.rows, &got.words, &got.starts, &got.code),
        (&want.rows, &want.words, &want.starts, &want.code),
        "the rows of the lines, the words, the starts, the code, {what}"
    );
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 60,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(testing::proptest_seed()),
        ..ProptestConfig::default()
    })]

    // MODEL-7, VIEW-4, VIEW-6: for any markdown, at a narrow, a middle and a wide width, the rows
    // of one layout with no theme are, in the colors of each theme, the render in that theme, cell
    // by cell with the styles: read mode with and with no title, write mode with a source line,
    // the blocks of a document, and a file of code.
    #[test]
    fn the_rows_with_no_theme_are_the_render_in_each_theme(src in text(), widths in (4usize..12, 12usize..40, 40usize..120), raw in any::<prop::sample::Index>(), skip in any::<bool>()) {
        let raw = (!src.is_empty()).then(|| raw.index(src.len()));
        let code: Vec<String> = src.iter().map(|l| l.0.clone()).collect();
        for width in [widths.0, widths.1, widths.2] {
            let (read, live, parts, file) = (inked(&src, width, skip), inked_live(&src, width, raw), inked_blocks(&src, width, skip), code::inked(&code, "rs", width));
            for t in &THEMES {
                assert_same(&read, &render(&src, width, t, skip), t, "read mode");
                assert_same(&live, &render_live(&src, width, t, raw), t, "write mode");
                assert_same(&parts, &render_blocks(&src, width, t, skip), t, "the blocks");
                assert_same(&file, &code::render(&code, "rs", width, t), t, "a file of code");
                prop_assert_eq!(ink::lines(&raw_inked(&code.concat(), width), t), raw_rows(&code.concat(), width, t));
            }
        }
    }
}

// MODEL-7: the stripe of a table, the panel of code, a link, a tag, a quote and a diff mark are
// inks, not colors: the same rows give the look of each theme.
#[test]
fn the_look_of_markdown_is_in_its_inks() {
    use crate::text::ink::{Hue, Ink};
    let src = vec![
        ("| a | b |".to_string(), Mark::None),
        ("|---|---|".into(), Mark::None),
        ("| one | 1 |".into(), Mark::None),
        ("| two | `2` |".into(), Mark::None),
        ("".into(), Mark::None),
        ("> see [[note]] #tag".into(), Mark::None),
        ("gone".into(), Mark::Removed),
        ("```".into(), Mark::None),
        ("code".into(), Mark::None),
    ];
    let r = inked(&src, 40, false);
    let ink_of = |row: usize, word: &str| {
        r.lines[row]
            .pieces()
            .into_iter()
            .find(|p| p.0.contains(word))
            .map(|p| p.1.ink)
            .unwrap_or_else(|| panic!("{word} in {:?}", r.lines[row]))
    };
    assert_eq!(
        ink_of(4, "two"),
        Ink::of(Hue::Fg).bg(Hue::Stripe),
        "the second body row is striped"
    );
    assert_eq!(
        ink_of(4, "2"),
        Ink::of(Hue::Fg).bg(Hue::Panel),
        "inline code keeps its panel on the stripe"
    );
    assert_eq!(ink_of(3, "one").bg, Hue::None);
    assert_eq!(
        (ink_of(7, "│"), ink_of(7, "see")),
        (Ink::of(Hue::Line), Ink::of(Hue::Dim))
    );
    assert_eq!(
        (ink_of(7, "note"), ink_of(7, "#tag")),
        (Ink::of(Hue::Acc2).underlined(), Ink::of(Hue::Acc2))
    );
    assert_eq!(ink_of(8, "gone"), Ink::of(Hue::Del).crossed());
    assert_eq!(
        (r.lines[10].fill, ink_of(10, "code")),
        (
            Ink::default().bg(Hue::Panel),
            Ink::of(Hue::Fg).bg(Hue::Panel)
        )
    );
}
