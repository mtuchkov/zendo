//! The lines that an annotation follows through a change (DOC-19).
use super::*;

fn lines(texts: &[&str]) -> Vec<(String, Mark)> {
    texts.iter().map(|t| (t.to_string(), Mark::None)).collect()
}

// DOC-19 (D28-15): a text that the old or the new lines have twice is no pair, also where its first
// line would match; texts are the same but for the spaces at their ends.
#[test]
fn a_pair_is_a_line_that_each_side_has_once() {
    assert_eq!(follow_all(&lines(&["x", "k", "x"]), &lines(&["k", "q", "x"])), [None, Some(0), Some(2)]);
    assert_eq!(follow_all(&lines(&["a", "  b", "c"]), &lines(&["b  ", "c", "a"])), [Some(2), Some(0), Some(1)]);
    assert_eq!(follow_all(&lines(&["x", "a"]), &lines(&["a", "x", "x"])), [None, Some(0)], "the new lines have x twice");
}

// DOC-19 (D28-19): a line whose spaces at its ends changed and that moved out of the run in order
// goes to its new line by the pair of its text, not to the line at its place.
#[test]
fn a_moved_line_with_new_spaces_follows_its_pair() {
    let (old, new) = (lines(&["  b", "x", "c", "d", "e"]), lines(&["c", "d", "e", "x", "y", "b  "]));
    assert_eq!(follow_all(&old, &new), [Some(5), Some(3), Some(0), Some(1), Some(2)]);
}

// DOC-19 (D28-16): a line that moved goes to its new place; the other lines of a part take the
// lines at their place, never the new line of a pair, and the lines of the same text at the ends
// of a part each other.
#[test]
fn a_line_follows_its_pair_or_its_place() {
    let old = lines(&["a", "fn b() {", "c", "d", "e", "fn f() {", "g"]);
    let new = lines(&["a", "fn f() {", "c", "d", "e", "fn b() {", "g"]);
    assert_eq!(follow_all(&old, &new), [Some(0), Some(5), Some(2), Some(3), Some(4), Some(1), Some(6)]);
    assert_eq!(follow_all(&lines(&["k", "}", "x", "}"]), &lines(&["k", "}", "y", "z", "}"])), [Some(0), Some(1), Some(2), Some(4)]);
    assert_eq!(follow_all(&lines(&["k", "gone", "m"]), &lines(&["k", "m"])), [Some(0), None, Some(1)]);
}
