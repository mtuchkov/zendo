//! The lines that an annotation follows through a change (DOC-19).
use super::{Mark, follow_all, increasing};
use std::time::{Duration, Instant};
use zendo_test_support::testing;

fn lines(texts: &[&str]) -> Vec<(String, Mark)> {
    texts.iter().map(|t| (t.to_string(), Mark::None)).collect()
}

// DOC-19 (D28-15): a text that the old or the new lines have twice is no pair, also where its first
// line would match; texts are the same but for the spaces at their ends.
#[test]
fn a_pair_is_a_line_that_each_side_has_once() {
    assert_eq!(
        follow_all(&lines(&["x", "k", "x"]), &lines(&["k", "q", "x"])),
        [None, Some(0), Some(2)]
    );
    assert_eq!(
        follow_all(&lines(&["a", "  b", "c"]), &lines(&["b  ", "c", "a"])),
        [Some(2), Some(0), Some(1)]
    );
    assert_eq!(
        follow_all(&lines(&["x", "a"]), &lines(&["a", "x", "x"])),
        [None, Some(0)],
        "the new lines have x twice"
    );
}

// DOC-19 (D28-19): a line whose spaces at its ends changed and that moved out of the run in order
// goes to its new line by the pair of its text, not to the line at its place.
#[test]
fn a_moved_line_with_new_spaces_follows_its_pair() {
    let (old, new) = (
        lines(&["  b", "x", "c", "d", "e"]),
        lines(&["c", "d", "e", "x", "y", "b  "]),
    );
    assert_eq!(
        follow_all(&old, &new),
        [Some(5), Some(3), Some(0), Some(1), Some(2)]
    );
}

// DOC-19 (D28-16): a line that moved goes to its new place; the other lines of a part take the
// lines at their place, never the new line of a pair, and the lines of the same text at the ends
// of a part each other.
#[test]
fn a_line_follows_its_pair_or_its_place() {
    let old = lines(&["a", "fn b() {", "c", "d", "e", "fn f() {", "g"]);
    let new = lines(&["a", "fn f() {", "c", "d", "e", "fn b() {", "g"]);
    assert_eq!(
        follow_all(&old, &new),
        [
            Some(0),
            Some(5),
            Some(2),
            Some(3),
            Some(4),
            Some(1),
            Some(6)
        ]
    );
    assert_eq!(
        follow_all(
            &lines(&["k", "}", "x", "}"]),
            &lines(&["k", "}", "y", "z", "}"])
        ),
        [Some(0), Some(1), Some(2), Some(4)]
    );
    assert_eq!(
        follow_all(&lines(&["k", "gone", "m"]), &lines(&["k", "m"])),
        [Some(0), None, Some(1)]
    );
}

// BUDGET-1 (C34): when no line moved, the pairs are the longest run: the run of a change of
// 100,000 lines is one pass over them, not a search. Measured against the search of the same pairs
// with one move, at the same time, so that a loaded machine slows both: about 4 ms against 60 ms in a
// debug build.
#[test]
fn the_run_of_pairs_in_order_is_one_pass() {
    let in_order: Vec<(usize, usize)> = (0..200_000).map(|i| (i, i + 1)).collect();
    // The first line moved to the end: one pair out of the order of the others.
    let mut moved = in_order.clone();
    moved[0].1 = 300_000;
    let time = |pairs: &Vec<(usize, usize)>| {
        let start = Instant::now();
        let run = increasing(pairs.clone());
        (start.elapsed(), run)
    };
    // A bound on the time of a run: the first of at most three runs within it counts (AGENTS.md,
    // Tests). Each run takes the shortest of three of each, one after the other, so that a burst
    // of load meets both.
    testing::within_three_runs_now(|| {
        let (mut pass, mut search) = (Duration::MAX, Duration::MAX);
        for _ in 0..3 {
            let (took, run) = time(&in_order);
            assert_eq!(run, in_order);
            pass = pass.min(took);
            search = search.min(time(&moved).0);
        }
        (pass * 4 < search)
            .then_some(())
            .ok_or_else(|| format!("the pass took {pass:?}, the search {search:?}"))
    });
}

// DOC-19 (S81-47): a line that moved from the end to the start is out of the order of the other
// lines: the run of the pairs leaves it out, so the edited line between them still follows its
// place, and keeps its annotation.
#[test]
fn a_moved_line_does_not_take_the_place_of_an_edited_one() {
    let (old, new) = (lines(&["a", "b", "x", "c"]), lines(&["c", "a", "b", "y"]));
    assert_eq!(follow_all(&old, &new), [Some(1), Some(2), Some(3), Some(0)]);
}
