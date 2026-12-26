//! The diffs of the delta pane in the cache of the view (VIEW-7, D26-3, D26-6).
use super::{Decor, Diff, Row, weight};
use crate::text::ink;

/// A diff of `rows` rows of `width` chars.
fn diff(rows: usize, width: usize) -> Diff {
    let row = Row::of(vec![ink::piece("x".repeat(width), Default::default())]);
    Diff {
        label: String::new(),
        added: rows,
        removed: 0,
        rows: Some(vec![row; rows]),
    }
}

// VIEW-7: the diff that the model shows stays beside a newer one of the same document and the last
// diff of another document: the cache keeps three, and tells which.
#[test]
fn the_shown_diff_stays_beside_the_newer_ones() {
    let mut d = Decor::default();
    assert_eq!(d.keep_diff(1, diff(2, 10)), [1]);
    assert_eq!(d.keep_diff(2, diff(2, 10)), [1, 2]);
    assert_eq!(d.keep_diff(3, diff(2, 10)), [1, 2, 3]);
    assert_eq!(d.keep_diff(4, diff(2, 10)), [2, 3, 4], "the oldest goes");
    assert!(d.diff(1).is_none() && d.diff(2).is_some() && d.diff(4).is_some());
}

// VIEW-7, BUDGET-1: a diff that the cache has comes again with no new work, as the newest one.
#[test]
fn a_diff_of_the_cache_comes_again_as_the_newest() {
    let mut d = Decor::default();
    for key in 1..=3 {
        d.keep_diff(key, diff(2, 10));
    }
    assert_eq!(d.reuse_diff(1), Some((Some(2), vec![2, 3, 1])));
    assert_eq!(d.reuse_diff(9), None, "a key that the cache does not have");
    assert_eq!(
        d.keep_diff(4, diff(2, 10)),
        [3, 1, 4],
        "the one used the longest time ago goes"
    );
}

// D26-6, VIEW-7 (D26-11): the diffs of the cache are bound by their bytes: the older ones go while
// the diffs are heavier than the bound, and the two newest stay: the one that the pane shows until
// the model takes the newer one, and that one.
#[test]
fn the_diffs_are_bound_by_their_bytes() {
    let mut d = Decor::default();
    let bound = 3 * weight(&diff(100, 100));
    assert_eq!(d.keep_within(1, diff(100, 100), bound), [1]);
    assert_eq!(d.keep_within(2, diff(100, 100), bound), [1, 2]);
    assert_eq!(
        d.keep_within(3, diff(200, 100), bound),
        [2, 3],
        "the oldest goes"
    );
    assert_eq!(
        d.keep_within(4, diff(400, 100), bound),
        [3, 4],
        "the two newest stay"
    );
    assert_eq!(
        d.keep_within(5, diff(400, 100), bound),
        [4, 5],
        "the two newest stay"
    );
}
