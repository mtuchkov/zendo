use super::Column;
use proptest::prelude::{ProptestConfig, Strategy, prop, prop_assert_eq, proptest};
use proptest::test_runner::RngSeed;
use std::{cell, env};

thread_local! {
    /// The rows that the splits of chunks on this thread moved: a test counts the work of a split.
    static MOVED: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// `n` more rows moved by a split of a chunk.
pub(super) fn moved(n: usize) {
    MOVED.set(MOVED.get() + n);
}

/// The rows that the splits of chunks on this thread moved so far.
pub(super) fn rows_moved() -> usize {
    MOVED.get()
}

/// One change of a column: a splice of rows at a place, of a count of rows, with new rows.
type Op = (usize, usize, Vec<usize>);

fn op() -> impl Strategy<Value = Op> {
    (
        0usize..6000,
        0usize..3000,
        prop::collection::vec(0usize..100_000, 0..3000),
    )
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-2, BUDGET-1: the rows in chunks read as a plain list after any splice: each row, a
    // range of them, and a slice of them.
    #[test]
    fn a_column_reads_as_a_plain_list(ops in prop::collection::vec(op(), 0..12)) {
        let mut text = Column::<String>::default();
        let mut want: Vec<String> = Vec::new();
        for (a, n, m) in ops {
            let a = a.min(want.len());
            let r = a..(a + n).min(want.len());
            want.splice(r.clone(), m.iter().map(|v| v.to_string()));
            text.splice(r, m.iter().map(|v| v.to_string()));
            prop_assert_eq!(&text, &want);
            let n = want.len();
            let (a, b) = (n / 3, n / 3 + n / 4);
            prop_assert_eq!(text.slice(a..b).to_vec(), want[a..b].to_vec());
            prop_assert_eq!(text.range(a..b).cloned().collect::<Vec<_>>(), want[a..b].to_vec());
            prop_assert_eq!(text.get(b), want.get(b));
            prop_assert_eq!(text.last(), want.last());
        }
    }
}

// BUDGET-1: a splice of the rows of a window in a long column writes the rows of its chunks, not
// the rows after it: the rows after it stay where they are.
#[test]
fn a_splice_moves_no_row_after_its_chunk() {
    let moved = |n: usize| {
        let mut c: Column<String> = (0..n).map(|i| i.to_string()).collect();
        let at = c.chunks[1].as_ptr();
        c.splice(10..20, (0..30).map(|i| format!("new {i}")));
        assert_eq!(c.len(), n + 20);
        assert_eq!(c[25], "new 15");
        assert_eq!(c[n + 19], (n - 1).to_string());
        c.chunks[1].as_ptr() != at
    };
    assert!(
        !moved(100_000),
        "the chunk after the window keeps its rows in place"
    );
}

// BUDGET-1, DOC-2: a column made of many rows, as the rows of a whole note, moves each row once
// into its chunk: the work grows with the rows, not with their square.
#[test]
fn a_long_column_moves_each_row_once() {
    let work = |n: usize| {
        let before = rows_moved();
        let c: Column<usize> = (0..n).collect();
        assert_eq!(c.len(), n);
        assert_eq!(
            (c[0], c[n - 1], c.get(n / 2).copied()),
            (0, n - 1, Some(n / 2))
        );
        rows_moved() - before
    };
    let (short, long) = (work(100_000), work(1_000_000));
    assert!(short <= 100_000, "the rows of the short column: {short}");
    assert!(
        long <= 10 * short,
        "ten times the rows, ten times the work: {short} and {long}"
    );
}
