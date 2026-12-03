//! The blocks of the window that a scroll reaches render before a draw (DOC-25), a resize keeps the
//! blocks after the limit with their rows (DOC-17), and the words of the blocks that are not
//! current follow the state before them (DOC-17).
use super::*;

fn src(text: &str) -> Vec<(String, Mark)> {
    plain(text)
}

/// The blocks of `text` rendered by a new `Kept`.
fn fresh(text: &str, width: usize) -> Kept {
    let mut k = Kept::new(true);
    k.update(&src(text), width, None);
    k
}

/// A note of `n` short paragraphs.
fn paragraphs(n: usize) -> String {
    (0..n).map(|i| format!("paragraph {i} has five words\n\n")).collect()
}

/// The note `text` with a fence opened after its fourth paragraph.
fn opened(text: &str, fence: &str) -> String {
    text.replacen("paragraph 3 has five words\n\n", &format!("paragraph 3 has five words\n\n{fence}\n\n"), 1)
}

/// The states of the blocks of `k`.
fn states(k: &Kept) -> Vec<BlockState> {
    (0..k.block_count()).filter_map(|i| k.view(i)).map(|v| v.state).collect()
}

// DOC-25: a scroll that reaches the blocks that are not current renders on from the first of
// them up to its limit, and no further: the rows up to the limit are the ones of a new parse.
#[test]
fn a_scroll_renders_the_blocks_up_to_its_limit() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let open = opened(&text, "```");
    k.update(&src(&open), 40, Some(100));
    let stale = k.stale().expect("the tail is not current");
    let base = k.renders();
    k.extend(&src(&open), 0..stale - 10);
    assert_eq!((k.renders(), k.stale()), (base, Some(stale)), "a limit above the first block that is not current renders nothing");
    k.extend(&src(&open), 200..300);
    let now = k.stale().expect("the tail after the limit is not current");
    assert!((300..310).contains(&now), "the first row that is not current: {now}");
    let made = k.renders() - base;
    assert!(made <= (310 - stale) / 2 + 2, "the blocks between the rows {stale} and 300: {made}");
    let whole = fresh(&open, 40);
    assert_eq!(k.text()[..now], whole.text()[..now], "the rows up to the limit are the new ones");
    assert_eq!(k.code_rows()[..now], whole.code_rows()[..now], "the rows are code");
}

// DOC-17, DOC-25 (D18-1, part 19): a resize renders no block: each block keeps the state at its
// start, which does not depend on the width, and its rows of the old width, not current, and no
// line is a row of its source; a window far down wraps only its own blocks again, and they are the
// blocks of a new parse at the new width.
#[test]
fn a_resize_wraps_only_the_blocks_of_a_window() {
    let text = paragraphs(400);
    let mut k = fresh(&text, 80);
    let (before, base) = (k.text(), k.renders());
    k.update(&src(&text), 30, Some(100));
    assert_eq!((k.renders(), k.stale()), (base, Some(0)), "no block renders; none is current");
    assert!(!states(&k).contains(&BlockState::Raw), "no line is a row of its source");
    assert_eq!(k.text(), before, "the blocks keep the rows of the old width");
    let far = 700..760;
    k.extend(&src(&text), far.clone());
    assert!(k.current_in(far.clone()), "the blocks of the window are current");
    let made = k.renders() - base;
    assert!(made <= 40, "the blocks of the window only: {made}");
    let new = fresh(&text, 30);
    for i in k.blocks_in(far) {
        let v = k.view(i).expect("a view");
        let j = new.block_of_line(v.line).expect("the block of a new parse");
        assert_eq!(v.text, new.view(j).expect("a view").text, "the block of the line {} at the new width", v.line);
    }
    k.update(&src(&text), 30, None);
    assert_eq!(k.text(), new.text());
}

// DOC-17 (D18-2): the words of the blocks that are not current are the ones of a new parse: a
// fence opened at the top makes the rest code, a paste past the limit counts its words under the
// state before it, and a resize keeps the words.
#[test]
fn the_words_of_the_tail_follow_the_state_before_it() {
    let text = paragraphs(2000);
    let words = |t: &str, w| fresh(t, w).totals().1;
    for fence in ["```", "```rust"] {
        let mut k = fresh(&text, 40);
        let open = opened(&text, fence);
        k.update(&src(&open), 40, Some(100));
        assert!(k.stale().is_some(), "the tail is not current");
        assert_eq!(k.totals().1, words(&open, 40), "a fence {fence} at the top: the tail is code");
        assert_eq!(k.words().iter().sum::<usize>(), words(&open, 40), "the words of the rows");
    }
    let pasted: String = (0..400).map(|i| format!("## Pasted {i}\n\nA pasted line {i} with **bold** words\n\n")).collect();
    let paste = text.replacen("paragraph 3 has five words\n\n", &format!("paragraph 3 has five words\n\n{pasted}"), 1);
    let mut k = fresh(&text, 40);
    k.update(&src(&paste), 40, Some(100));
    assert!(states(&k).contains(&BlockState::Raw), "the pasted lines past the limit are not rendered");
    assert_eq!(k.totals().1, words(&paste, 40), "a paste");
    let mut k = fresh(&text, 40);
    k.update(&src(&text), 30, Some(100));
    assert_eq!(k.totals().1, words(&text, 30), "a resize");
}

// DOC-17, BUDGET-1: the words of a block that is not current are counted once for each state
// before it: an edit on the screen with a fence open above counts no block of the tail again.
#[test]
fn the_words_of_the_tail_are_counted_once() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let open = opened(&text, "```");
    k.update(&src(&open), 40, Some(100));
    let counted = k.counted();
    assert!(counted > 1000, "the blocks of the tail: {counted}");
    let edited = open.replacen("paragraph 5 has", "paragraph 5 now has", 1);
    k.update(&src(&edited), 40, Some(100));
    assert!(k.counted() - counted <= 2, "an edit on the screen: {}", k.counted() - counted);
    assert_eq!(k.totals().1, fresh(&edited, 40).totals().1);
}
