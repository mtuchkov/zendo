//! The comments of a line of code, as the cache of the highlight has its kinds (LINK-5).
use super::{CHUNK, Decor};
use crate::text::decor::filled;
use crate::text::markdown::Kept;
use crate::text::markdown::plain;

// LINK-5: the comments of a line are the chars of its kinds of comment, merged: a comment after
// code, and a line in a comment of many lines. A line with no comment has none, and so has a line
// whose kinds the cache does not have yet; a line past the file is of no run.
#[test]
fn the_comments_of_a_line_are_the_chars_of_its_comment_kinds() {
    let src = plain("let s = \"[[a]]\"; // see [[b]]\n/* one\n[[c]] */\nlet y = 2;\n");
    let mut kept = Kept::code("rs");
    kept.update(&src, 80, None);
    let at = |decor: &Decor, line: usize| -> Vec<(usize, usize)> {
        let (run, i, hashes) = kept.line_run(line).expect("a line of the file");
        let spans = decor.comments((&run.lang, run.every), &hashes, i);
        spans.into_iter().map(|r| (r.start, r.end)).collect()
    };
    assert_eq!(at(&Decor::default(), 0), [], "no kinds yet");
    let decor = filled(&kept);
    assert_eq!(at(&decor, 0), [(17, 29)]);
    assert_eq!(at(&decor, 2), [(0, 8)]);
    assert_eq!(at(&decor, 3), []);
    assert_eq!(kept.line_run(9), None, "past the run");
}

// LINK-5: a line past the first chunk has the kinds of its own chunk, along the chain of the
// chunks above it: a comment of many lines that the first chunk opens holds into the second, and a
// line comment there counts at its place in its chunk.
#[test]
fn the_comments_of_a_line_past_the_first_chunk_are_its_own() {
    let line = |i: usize| match i {
        60 => "/* opened".to_string(),
        70 => "[[in]] */ let z = 0;".to_string(),
        100 => "let x = 1; // [[n]]".to_string(),
        i => format!("let x{i} = {i};"),
    };
    let text: String = (0..150).map(|i| line(i) + "\n").collect();
    let mut kept = Kept::code("rs");
    kept.update(&plain(&text), 80, None);
    let decor = filled(&kept);
    let at = |line: usize| -> (usize, Vec<(usize, usize)>) {
        let (run, i, hashes) = kept.line_run(line).expect("a line of the file");
        let spans = decor.comments((&run.lang, run.every), &hashes, i);
        (
            hashes.len(),
            spans.into_iter().map(|r| (r.start, r.end)).collect(),
        )
    };
    assert_eq!(CHUNK, 64, "the lines 70 and 100 are in the second chunk");
    assert_eq!(
        at(70),
        (2, vec![(0, 9)]),
        "the comment that the first chunk opened"
    );
    assert_eq!(at(100), (2, vec![(11, 19)]));
    assert_eq!(at(101), (2, vec![]));
    assert_eq!(at(10), (1, vec![]));
}
