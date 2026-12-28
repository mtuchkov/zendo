//! The soft wrap keeps the ranges that its caller names on one row (CLAUDE-70).
use super::{wrap_line, wrap_line_kept};
use crate::text::editor::Editor;
use proptest::collection;
use proptest::prelude::{Just, ProptestConfig, prop_assert_eq, prop_oneof, proptest};
use proptest::test_runner::RngSeed;
use zendo_test_support::testing;

/// The ranges of `⟦…⟧` in a line, in chars: the chips of the chat input in their simplest form.
fn marked(line: &str) -> Vec<(usize, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let opens = chars.iter().enumerate().filter(|(_, c)| **c == '⟦');
    opens
        .filter_map(|(a, _)| {
            let b = chars[a..].iter().position(|c| *c == '⟧')?;
            Some((a, a + b + 1))
        })
        .collect()
}

/// The text of each row of `line`.
fn texts(line: &str, rows: &[(usize, usize)]) -> Vec<String> {
    rows.iter()
        .map(|(a, b)| line.chars().skip(*a).take(b - a).collect())
        .collect()
}

// CLAUDE-70: a kept range that does not fit the rest of a row starts the next row whole; the
// spaces in it are no breaks.
#[test]
fn a_kept_range_moves_whole_to_the_next_row() {
    let line = "aaaa bb ⟦c d e⟧ f";
    assert_eq!(
        texts(line, &wrap_line(line, 12)),
        ["aaaa bb ⟦c ", "d e⟧ f"],
        "the plain wrap breaks in the range"
    );
    assert_eq!(
        texts(line, &wrap_line_kept(line, 12, &marked(line))),
        ["aaaa bb ", "⟦c d e⟧ f"]
    );
}

// CLAUDE-70: a row breaks at the edge of a kept range also with no space before it, as after a
// long word that the wrap cut.
#[test]
fn a_kept_range_after_a_long_word_starts_its_own_row() {
    let line = "xxxxxxxxxxxxxx⟦ab cd⟧";
    assert_eq!(
        texts(line, &wrap_line_kept(line, 10, &marked(line))),
        ["xxxxxxxxxx", "xxxx", "⟦ab cd⟧"]
    );
}

// CLAUDE-70: a kept range wider than a whole row is cut where the row is full, as a long word is.
#[test]
fn a_kept_range_wider_than_a_row_is_cut() {
    let line = "⟦abcdefghijkl⟧";
    assert_eq!(
        texts(line, &wrap_line_kept(line, 6, &marked(line))),
        ["⟦abcde", "fghijk", "l⟧"]
    );
}

// CLAUDE-70, HISTORY-5: the cursor, the moves up and down and the edges of the input use the rows
// that keep the ranges whole.
#[test]
fn the_cursor_moves_in_the_rows_that_keep_the_ranges() {
    let mut e = Editor::new("aaaa bb ⟦c d e⟧ f");
    let rows: Vec<(usize, usize)> = e
        .segments_kept(12, marked)
        .iter()
        .map(|s| (s.start, s.end))
        .collect();
    assert_eq!(rows, [(0, 8), (8, 17)]);
    e.end();
    assert_eq!(e.cursor_visual(&e.segments_kept(12, marked), 12), (1, 9));
    assert!(e.on_edge_kept(1, 12, marked) && !e.on_edge_kept(-1, 12, marked));
    e.vertical_kept(-1, 12, marked);
    assert_eq!((e.row, e.col), (0, 7), "the last char of the row above");
    e.home();
    e.vertical_kept(1, 12, marked);
    assert_eq!((e.row, e.col), (0, 8), "the start of the chip");
}

/// The wrap of `wrap_line_kept` as its rule reads, with a scan of all the ranges at each char: the
/// oracle of the wrap that reads each range once.
fn wrap_by_scan(line: &str, width: usize, kept: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let width = width.max(4);
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() {
        return vec![(0, 0)];
    }
    let cuts = |i: usize| kept.iter().any(|&(a, b)| a < i && i < b);
    let edge = |i: usize| kept.iter().any(|&(a, b)| i == a || i == b);
    let (mut out, mut start) = (Vec::new(), 0);
    while start < chars.len() {
        let (mut w, mut end, mut brk) = (0, start, None);
        while end < chars.len() {
            if end > start && edge(end) {
                brk = Some(end);
            }
            let cw = super::char_width(chars[end]);
            if w + cw > width {
                break;
            }
            if chars[end] == ' ' && end > start && !cuts(end + 1) {
                brk = Some(end + 1);
            }
            w += cw;
            end += 1;
        }
        let end = brk.filter(|_| end < chars.len()).unwrap_or(end);
        out.push((start, end));
        start = end;
    }
    out
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries others.
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(testing::proptest_seed()),
        ..ProptestConfig::default()
    })]

    // CLAUDE-70 (review): the wrap that reads each kept range once breaks each line where the scan
    // of all the ranges at each char breaks it, for any words, chips and widths.
    #[test]
    fn the_wrap_reads_the_ranges_once_and_breaks_as_the_scan(
        words in collection::vec(
            prop_oneof![
                Just("a"), Just("bb"), Just("word"), Just("longerwordthanarow"), Just(" "),
                Just("⟦x⟧"), Just("⟦c d e⟧"), Just("⟦a long label of a chip⟧"), Just("宽字"),
            ],
            0..24,
        ),
        width in 1usize..30,
    ) {
        let line = words.join(" ");
        let kept = marked(&line);
        prop_assert_eq!(wrap_line_kept(&line, width, &kept), wrap_by_scan(&line, width, &kept));
    }
}
