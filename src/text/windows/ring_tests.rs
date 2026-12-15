use super::Ring;
use proptest::collection;
use proptest::prelude::ProptestConfig;
use proptest::test_runner::RngSeed;
use std::env;

// DOC-30 (A6b windows): the oldest window gives its room to a new one, the newer stay.
#[test]
fn the_oldest_window_goes_first() {
    let mut ring = Ring::new(10);
    assert!(ring.push(0, b"aaaa"));
    assert!(ring.push(100, b"bbbb"));
    assert!(ring.push(200, b"cccc"));
    assert_eq!(ring.ranges().collect::<Vec<_>>(), [200..204, 100..104]);
    assert_eq!(ring.slice(100..104).as_deref(), Some(&b"bbbb"[..]));
    assert_eq!(ring.slice(200..204).as_deref(), Some(&b"cccc"[..]));
    assert_eq!(ring.slice(0..1), None);
}

// DOC-30 (A6b windows): a window that wraps round the end of the buffer reads as one.
#[test]
fn a_window_wraps_round_the_end() {
    let mut ring = Ring::new(10);
    ring.push(0, b"0123");
    ring.push(20, b"4567");
    ring.push(50, b"abcdef");
    assert_eq!(ring.ranges().collect::<Vec<_>>(), [50..56, 20..24]);
    assert_eq!(ring.slice(50..56).as_deref(), Some(&b"abcdef"[..]));
    assert_eq!(ring.slice(52..55).as_deref(), Some(&b"cde"[..]));
    assert_eq!(ring.held(), 10);
}

// DOC-30 (A6b windows): a text longer than the ring is refused, and the ring keeps its windows.
#[test]
fn a_text_longer_than_the_ring_is_refused() {
    let mut ring = Ring::new(4);
    ring.push(0, b"ab");
    assert!(!ring.push(9, b"12345"));
    assert_eq!(ring.ranges().collect::<Vec<_>>(), vec![(0..2)]);
}

// DOC-30 (A6b windows): the ring of one document does not touch the ring of another.
#[test]
fn the_rings_of_two_documents_are_apart() {
    let (mut one, mut two) = (Ring::new(8), Ring::new(8));
    one.push(0, b"one!");
    (0..10).for_each(|n| {
        two.push(n * 8, b"two two!");
    });
    assert_eq!(one.slice(0..4).as_deref(), Some(&b"one!"[..]));
}

proptest::proptest! {
    #![proptest_config(ProptestConfig { cases: 500, failure_persistence: None, rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)), ..ProptestConfig::default() })]

    // DOC-30 (A6b windows), A6W-5: each window that the ring keeps reads as its text, the windows
    // that it keeps are the newest, an empty text keeps none, and the buffer never grows past the
    // ring.
    #[test]
    fn the_ring_keeps_the_newest_windows(cap in 1usize..40, sizes in collection::vec(0usize..50, 0..30)) {
        let mut ring = Ring::new(cap);
        let mut kept: Vec<(u64, Vec<u8>)> = Vec::new();
        for (n, size) in sizes.into_iter().enumerate() {
            let start = n as u64 * 100;
            let text: Vec<u8> = (0..size).map(|i| (n * 7 + i) as u8).collect();
            if ring.push(start, &text) && !text.is_empty() {
                kept.push((start, text));
            }
            proptest::prop_assert!(ring.held() <= cap);
        }
        let ranges: Vec<_> = ring.ranges().collect();
        let newest: Vec<_> = kept.iter().rev().take(ranges.len()).map(|(start, text)| *start..start + text.len() as u64).collect();
        proptest::prop_assert_eq!(&ranges, &newest);
        proptest::prop_assert!(ranges.iter().map(|r| r.end - r.start).sum::<u64>() <= cap as u64);
        for (start, text) in kept.iter().rev().take(ranges.len()) {
            let got = ring.slice(*start..start + text.len() as u64);
            proptest::prop_assert_eq!(got.as_deref(), Some(&text[..]));
        }
    }
}
