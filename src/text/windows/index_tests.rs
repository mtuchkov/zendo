use super::{BLOCK, LineIndex};
use proptest::prelude::ProptestConfig;
use proptest::test_runner::RngSeed;
use std::env;
use std::ops::Range;

/// The index of `text` with blocks of `block` bytes, fed in chunks of `size` bytes.
fn index_in_chunks(text: &str, block: u64, size: usize) -> LineIndex {
    let mut index = LineIndex::new(block);
    text.as_bytes()
        .chunks(size.max(1))
        .for_each(|chunk| index.push(chunk));
    index
}

/// The span of each line of `text` with its terminator, as `str::lines` splits it.
fn spans_of(text: &str) -> Vec<Range<u64>> {
    let mut at = 0u64;
    text.split_inclusive('\n')
        .map(|line| {
            let span = at..at + line.len() as u64;
            at = span.end;
            span
        })
        .collect()
}

// DOC-27 (A6b windows): an empty document has no line and no block.
#[test]
fn an_empty_document_has_no_line() {
    let index = LineIndex::default();
    assert_eq!((index.lines(), index.bytes(), index.block()), (0, 0, BLOCK));
    assert_eq!(index.reach(0..1), None);
}

// DOC-27 (A6b windows): a final newline makes no empty last line, as `str::lines`; a text without
// one has its last line all the same.
#[test]
fn the_final_newline_makes_no_line() {
    assert_eq!(index_in_chunks("a\nbc\n", 2, 3).lines(), 2);
    assert_eq!(index_in_chunks("a\nbc", 2, 1).lines(), 2);
    assert_eq!(index_in_chunks("a\r\n\r\nb", 4, 2).lines(), 3);
}

// DOC-27 (A6b windows): the reach of lines starts at the block of the newline before the first
// line and ends with the block of the newline after the last, or at the end of the document.
#[test]
fn the_reach_of_lines_is_in_whole_blocks() {
    // Blocks of 4: "aaaa" "\nbb\n" "cccc" "cc\nd".
    let index = index_in_chunks("aaaa\nbb\ncccccc\nd", 4, 3);
    assert_eq!(index.reach(0..1), Some(0..8));
    assert_eq!(index.reach(1..2), Some(4..8));
    assert_eq!(index.reach(2..3), Some(4..16));
    assert_eq!(index.reach(3..4), Some(12..16));
    assert_eq!(index.reach(1..4), Some(4..16));
    assert_eq!(index.reach(4..5), None);
    assert_eq!(index.reach(2..2), None);
}

// DOC-27 (A6b windows): the index takes a word a block, whatever the length of the lines.
#[test]
fn the_index_takes_a_word_a_block() {
    for line in ["\n", "short\n", &format!("{}\n", "x".repeat(5000))] {
        let mut index = LineIndex::new(1024);
        (0..400).for_each(|_| index.push(line.as_bytes()));
        index.shrink_to_fit();
        assert_eq!(
            index.held() as u64,
            index.bytes().div_ceil(1024) * 8,
            "lines {:?}",
            line.len()
        );
    }
    let index = LineIndex::default();
    assert_eq!(
        200_000_000u64.div_ceil(index.block()) * 8,
        24_416,
        "the index of 200 MB"
    );
}

proptest::proptest! {
    #![proptest_config(ProptestConfig { cases: 1000, failure_persistence: None, rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)), ..ProptestConfig::default() })]

    // DOC-27 (A6b windows): the index, built from chunks of any size, counts the lines of
    // `str::lines`, with `\r\n` and without a final newline, and the reach of each span of lines
    // holds their bytes in whole blocks.
    #[test]
    fn the_index_counts_and_reaches_as_str_lines(text in "(a|é|\r|\n|\r\n){0,80}", block in 1u64..9, size in 1usize..9) {
        let index = index_in_chunks(&text, block, size);
        let spans = spans_of(&text);
        proptest::prop_assert_eq!(index.lines(), text.lines().count());
        proptest::prop_assert_eq!(index.bytes(), text.len() as u64);
        for first in 0..spans.len() {
            for past in first + 1..=spans.len() {
                let reach = index.reach(first..past).unwrap();
                proptest::prop_assert!(reach.start <= spans[first].start && spans[past - 1].end <= reach.end);
                proptest::prop_assert!(reach.start.is_multiple_of(block) && (reach.end.is_multiple_of(block) || reach.end == index.bytes()));
                proptest::prop_assert!(spans[first].start - reach.start <= block, "starts in the block of the newline before");
            }
        }
    }
}
