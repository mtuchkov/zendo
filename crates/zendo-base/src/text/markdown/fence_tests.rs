//! The cache of the pieces of code (DOC-26, BUDGET-1).
use super::{Arc, CACHE_BYTES, Fence, HashMap, put};
use crate::text::highlight;

// DOC-26 (D20-4): the cache of the pieces stays within its limit of bytes: pieces of code, each
// with a state of the highlight, past the limit start it again; the fences of a piece share the
// state of the fence that made it.
#[test]
fn the_cache_of_pieces_stays_within_its_bytes() {
    let fence = Fence::opened("```rs file");
    let (rows, next) = fence.piece(&["let s = 1;".to_string()]);
    assert!(rows.is_some(), "the line has colors");
    let row = vec![(highlight::Kind::Plain, "x".repeat(10_000))];
    let mut cache = (HashMap::new(), 0);
    for i in 0..10_000 {
        put(
            &mut cache,
            (0, i),
            (fence.clone(), vec![row.clone()], next.clone()),
        );
        assert!(cache.1 <= CACHE_BYTES, "{} bytes after {i} pieces", cache.1);
    }
    assert!(
        cache.0.len() < 3_400,
        "the cache started again: {} pieces",
        cache.0.len()
    );
    let (a, b) = (&cache.0[&(0, 9_999)].2, &next);
    assert!(
        Arc::ptr_eq(
            a.carry.as_ref().expect("a state"),
            b.carry.as_ref().expect("a state")
        ),
        "one state for the cache and the next block"
    );
}
