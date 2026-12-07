//! The lines that an annotation follows through a change (DOC-19).
use super::*;

fn lines(texts: &[&str]) -> Vec<(String, Mark)> {
    texts.iter().map(|t| (t.to_string(), Mark::None)).collect()
}

// DOC-19 (D28-15): a text that the old or the new lines have twice is no anchor, also where its
// first line would match; texts are the same but for the spaces at their ends.
#[test]
fn an_anchor_is_a_line_that_each_side_has_once() {
    assert_eq!(anchors(&lines(&["x", "k", "x"]), &lines(&["k", "x", "q"])), [(1, 0)]);
    assert_eq!(anchors(&lines(&["a", "  b", "c"]), &lines(&["b  ", "c", "a"])), [(1, 0), (2, 1)], "the longest run in order");
}

// DOC-19 (D28-15): an old line goes to its anchor, or to its place among the new lines between two
// anchors, or goes when the new lines there are fewer.
#[test]
fn a_line_follows_its_anchor_or_its_place() {
    let anchors = [(1, 2), (3, 3)];
    let follow = |line| Change::follow(&anchors, 6, 5, line);
    assert_eq!((0..6).map(follow).collect::<Vec<_>>(), [Some(0), Some(2), None, Some(3), Some(4), None]);
}
