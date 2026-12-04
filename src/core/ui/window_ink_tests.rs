//! The windows of read mode and of write mode color the rows that the model keeps for each block
//! that is current: in each theme, their cells are the cells of the old path, which rendered each
//! block of the window again through the store of blocks (MODEL-7, DOC-1, VIEW-4, VIEW-6).
use super::*;
use crate::core::ui::ink;
use crate::core::ui::read_window::{self, ReadOf};
use crate::core::ui::theme::THEMES;
use crate::text::markdown::Mark;
use proptest::prelude::*;

/// The lines of a note: each kind of block, inline styles, links, tags and wide chars.
fn line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "", "", "", "# Title", "## Section with **bold**", "### Third", "A paragraph of prose that is long enough to wrap at a narrow width.",
        "Text with **bold**, *italic*, ~~crossed~~, `code` and a [link](http://x.y/z).", "#tag and #other-tag WHEN it SHALL", "漢字の文字が並ぶ長い行は折り返されます。全角は二つのセルを取ります。",
        "emoji 🎉🚀 and 한국어 between words", "- an item", "  - a sub item with `code`", "- [ ] an open task", "- [x] a done task", "1. a numbered item",
        "> a quote with **bold** that is long enough to wrap", "> > a nested quote", "| a | b | c |", "|---|:-:|--:|",
        "| a cell with words that wrap in a narrow column | `code` and **bold** | 漢字漢字漢字 |", "| 1 | 2 | 3 |", "```", "```rust", "```python",
        "fn main() { let s = \"a string\"; } // a comment", "def f(x): return x  # note", "    indented code", "---", "***", "[x](http://a.very.long.url/path/to/some/where)",
    ])
    .prop_map(str::to_string)
}

/// A note, with front matter at its top or not.
fn note() -> impl Strategy<Value = Vec<String>> {
    let front = ["---", "title: A note", "tags: [one, two]", "---"].map(str::to_string);
    (any::<bool>(), prop::collection::vec(line(), 1..60)).prop_map(move |(with, lines)| if with { front.iter().cloned().chain(lines).collect() } else { lines })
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
    lines.iter().map(|l| (l.styled_graphemes(Style::default()).map(|g| (g.symbol.to_string(), g.style)).collect(), l.style)).collect()
}

/// The rows of the whole text through the store of blocks, each block rendered again from the state
/// at its start; the block `live` with its line as source.
fn old_rows(kept: &Kept, store: &mut BlockStore, t: &Theme, live: Option<(usize, usize)>) -> Vec<Line<'static>> {
    let block = |(i, v): (usize, BlockView)| store.block(v.src, v.at, live.filter(|l| l.0 == i).map(|l| l.1), kept.width(), t).0.lines.clone();
    (0..kept.block_count()).filter_map(|i| Some((i, kept.view(i)?))).flat_map(block).collect()
}

/// One case: the text, the width, the scroll, the height, and the line of the cursor.
type Case = ((Option<&'static str>, Vec<String>), usize, usize, usize, prop::sample::Index);

fn check(((lang, lines), width, scroll, height, cursor): Case) -> Result<(), TestCaseError> {
    let src: Vec<(String, Mark)> = lines.iter().map(|l| (l.clone(), Mark::None)).collect();
    let mut kept = lang.map_or_else(|| Kept::new(true), Kept::code);
    kept.update(&src, width, None);
    let cursor = cursor.index(lines.len());
    let title = lang.is_none().then(|| super::super::write_shown::title_line(&lines)).flatten();
    let head = usize::from(title.is_some());
    let mut store = BlockStore::default();
    for t in themes() {
        for (i, v) in (0..kept.block_count()).filter_map(|i| Some((i, kept.view(i)?))) {
            let old = store.block(v.src, v.at, None, width, &t);
            prop_assert_eq!(cells(&ink::lines(v.text, &t)), cells(&old.0.lines), "the rows of the block {} in {}", i, t.name);
        }
        let heads: Vec<Line<'static>> = (0..head).map(|_| Line::styled("head", Style::new().fg(t.dim))).collect();
        let read = read_window::window(&ReadOf { kept: &kept, head: &heads, scroll, height, word_limit: 0 }, &t);
        let all: Vec<Line<'static>> = heads.iter().cloned().chain(old_rows(&kept, &mut store, &t, None)).collect();
        prop_assert_eq!(cells(&read.lines), cells(&all[read.first..read.first + read.lines.len()]), "read mode in {}", t.name);
        let of = WindowOf { kept: &kept, cursor, title, head, scroll, height, width, word_limit: 0 };
        let write = window(&of, &mut store, &t).expect("a window");
        let bc = kept.block_of_line(cursor).expect("a block");
        let live = (title != Some(cursor)).then(|| (bc, cursor - kept.view(bc).expect("a view").line));
        let all = old_rows(&kept, &mut store, &t, live);
        prop_assert_eq!(cells(&write.body), cells(&all[write.first - head..write.first - head + write.body.len()]), "write mode in {}", t.name);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 96,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // MODEL-7, DOC-1, VIEW-4, VIEW-6: over random notes and code files, widths, scrolls and cursor
    // lines, in each theme, the rows of each block of the model colored by the theme are the rows
    // of the old render of the block, and the windows of read mode and of write mode have the cells
    // of the old path, which rendered each block of the window again.
    #[test]
    fn the_windows_color_the_rows_of_the_model(case in (text(), 12usize..110, 0usize..120, 1usize..20, any::<prop::sample::Index>())) {
        check(case)?;
    }
}
