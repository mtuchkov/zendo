//! The blocks that the model keeps, and the ones that an edit renders again (DOC-7, DOC-15,
//! DOC-16).
use super::{BlockState, Kept, Lines, Mark, Parse, count_words};
use crate::core::shared::theme;
use crate::text::code;
use crate::text::markdown::blocks;
use crate::text::markdown::plain;
use crate::text::markdown::themed::render_live;
use crate::text::markdown::themed::render_text;
use crate::text::note_names;
use proptest::prelude::{
    ProptestConfig, Strategy, TestCaseError, any, prop, prop_assert, prop_assert_eq, proptest,
};
use proptest::test_runner::RngSeed;
use std::mem;
use zendo_test_support::testing;

fn src(text: &str) -> Vec<(String, Mark)> {
    plain(text)
}

/// The geometry of the whole document, rendered at once.
fn whole(text: &str, width: usize) -> (Vec<String>, Vec<usize>, Vec<usize>) {
    let r = render_text(&src(text), width, &theme::THEMES[0], true, None, false);
    (
        r.lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect(),
        r.rows,
        r.words,
    )
}

fn kept(k: &Kept) -> (Vec<String>, Vec<usize>, Vec<usize>) {
    (k.text(), k.rows(), k.words())
}

const DOC: &str = "# Title\n\nThe first paragraph.\n\nThe second paragraph.\n\n- an item\n\nThe last paragraph.\n";

// DOC-7, DOC-15: an edit of one paragraph renders that block again, and no other.
#[test]
fn an_edit_renders_only_its_block() {
    let mut k = Kept::new(true);
    k.update(&src(DOC), 40, None);
    assert_eq!(kept(&k), whole(DOC, 40));
    let before = k.renders();
    let edited = DOC.replace("second paragraph", "second paragraph, longer now");
    k.update(&src(&edited), 40, None);
    assert_eq!(k.renders() - before, 1, "only the changed block");
    assert_eq!(kept(&k), whole(&edited, 40));
}

// DOC-1, DOC-2 (D21-1): the lines that an editor names as changed are checked at their edges in
// each build: a range that leaves out a changed line next to it compares all lines, and the rows
// are the ones of the new text.
#[test]
fn a_wrong_range_of_the_editor_compares_all_lines() {
    let lines = |text: &str| -> Vec<String> { src(text).into_iter().map(|(l, _)| l).collect() };
    let mut k = Kept::new(true);
    k.update(&src(DOC), 40, None);
    let edited = DOC
        .replace("The first paragraph.", "The first paragraph, changed.")
        .replace("- an item", "- an item, changed");
    let changed = lines(&edited)
        .iter()
        .position(|l| l.contains("item"))
        .expect("the item");
    // The editor names only the item; the line of the first paragraph changed too, right above
    // the lines that it names the same at the start.
    let first = lines(&edited)
        .iter()
        .position(|l| l.contains("first"))
        .expect("the paragraph");
    let named = (first + 1, lines(&edited).len() - changed - 1);
    k.update_lines(&lines(&edited), Some((named.0, named.1)), 40, None);
    assert_eq!(kept(&k), whole(&edited, 40), "the rows of the new text");
}

// DOC-16: a block is the same only with the same text and the same state at its start: when the
// title goes, the blank after it shows, and each block after it renders again.
#[test]
fn a_new_state_renders_the_blocks_after_it() {
    let mut k = Kept::new(true);
    k.update(&src(DOC), 40, None);
    let before = k.renders();
    let edited = DOC.replace("# Title", "Title");
    k.update(&src(&edited), 40, None);
    assert_eq!(kept(&k), whole(&edited, 40));
    assert_eq!(
        k.renders() - before,
        1,
        "the first block only: the state after it is the same"
    );
}

// DOC-2, DOC-7: a resize wraps each block again.
#[test]
fn a_resize_renders_each_block() {
    let mut k = Kept::new(true);
    k.update(&src(DOC), 40, None);
    let before = k.renders();
    k.update(&src(DOC), 20, None);
    assert_eq!(k.renders() - before, blocks(&src(DOC)).len());
    assert_eq!(kept(&k), whole(DOC, 20));
}

/// A note with a fence of rust in three pieces, and two blocks after it.
const FENCE: &str = "```rust\nlet a = 1;\n\nlet b = 2;\n\nlet c = 3;\n```\n\nafter\n\nmore\n";

// DOC-3, DOC-15, DOC-16: an edit of a line of a fence that opens a comment renders its piece only:
// the later pieces of the fence start in the same state, since the model keeps no highlight.
#[test]
fn an_edit_in_a_fence_renders_its_piece_only() {
    let mut k = Kept::new(false);
    k.update(&src(FENCE), 40, None);
    assert_eq!(k.renders(), 5, "three pieces of the fence and two blocks");
    let edited = FENCE.replace("let a = 1;", "let a = /* 1;");
    k.update(&src(&edited), 40, None);
    assert_eq!(k.renders() - 5, 1, "the piece of the edit only");
    let r = render_text(&src(&edited), 40, &theme::THEMES[0], false, None, false);
    assert_eq!(
        k.text(),
        r.lines
            .iter()
            .map(|l| l
                .spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>())
            .collect::<Vec<_>>()
    );
}

// DOC-15, DOC-16 (D15-2): an edit in a piece of a fence that leaves the state of the highlight as it
// was renders that piece only: the later pieces start in the same state, with the same text.
#[test]
fn an_edit_that_keeps_the_state_of_a_fence_renders_one_block() {
    let text = "```rust\nlet a = 1;\n\nlet b = 2;\n\nlet c = 3;\n\nlet d = 4;\n```\n\nafter\n";
    let mut k = Kept::new(false);
    k.update(&src(text), 40, None);
    let before = k.renders();
    let edited = text.replace("let a = 1;", "let ab = 1;");
    k.update(&src(&edited), 40, None);
    assert_eq!(k.renders() - before, 1, "the changed piece only");
    let r = render_text(&src(&edited), 40, &theme::THEMES[0], false, None, false);
    assert_eq!(
        k.text(),
        r.lines
            .iter()
            .map(|l| l
                .spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>())
            .collect::<Vec<_>>()
    );
}

/// A note of 2,000 paragraphs with a fence of rust opened after the fourth one and a long body of
/// code with no end: the fence of a user who types code into it.
fn long_rust_fence() -> String {
    let code: String = (0..3000)
        .map(|k| {
            if k % 5 == 4 {
                "\n".to_string()
            } else {
                format!("let x{k} = {k};\n")
            }
        })
        .collect();
    opened(&paragraphs(2000)).replacen("```\n\n", &format!("```rust\n{code}"), 1)
}

// DOC-15, DOC-16, BUDGET-1 (D16-4): a key in a long open fence with a language renders one or two
// blocks: the pieces after the change start in the same state.
#[test]
fn a_key_in_a_long_fence_renders_one_or_two_blocks() {
    let text = long_rust_fence();
    let mut k = Kept::new(true);
    k.update(&src(&text), 40, Some(100));
    let before = k.renders();
    let edited = text.replacen("let x12 = 12;", "let x12 = 12 + 1;", 1);
    k.update(&src(&edited), 40, Some(100));
    let made = k.renders() - before;
    assert!((1..=2).contains(&made), "one or two blocks: {made}");
    let current = k.stale().unwrap_or(k.text().len());
    assert_eq!(k.text()[..current], fresh(&edited, 40).text()[..current]);
}

/// The rows, the row of each line, the words, the starts and the marks of code.
type Geometry = (
    Vec<String>,
    Vec<usize>,
    Vec<usize>,
    Vec<Option<(usize, usize)>>,
    Vec<bool>,
);

fn all(k: &Kept) -> Geometry {
    (k.text(), k.rows(), k.words(), k.starts(), k.code_rows())
}

/// The blocks of `text` rendered by a new `Kept`.
fn fresh(text: &str, width: usize) -> Kept {
    let mut k = Kept::new(true);
    k.update(&src(text), width, None);
    k
}

/// A note of `n` short paragraphs.
fn paragraphs(n: usize) -> String {
    (0..n).map(|i| format!("paragraph {i}\n\n")).collect()
}

/// The note of 2,000 paragraphs with a fence opened after the fourth one.
fn opened(text: &str) -> String {
    text.replacen("paragraph 3\n\n", "paragraph 3\n\n```\n\n", 1)
}

// DOC-10, DOC-17: a fence opened near the top renders the blocks up to the limit and no more; the
// blocks after it keep their rows and are not current.
#[test]
fn an_open_fence_renders_up_to_the_limit() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let (before, base) = (k.text(), k.renders());
    let open = opened(&text);
    k.update(&src(&open), 40, Some(100));
    let made = k.renders() - base;
    assert!(made <= 60, "the blocks up to about the limit: {made}");
    let stale = k.stale().expect("the tail is not current");
    assert!(
        (100..110).contains(&stale),
        "the first row that is not current: {stale}"
    );
    let whole = all(&fresh(&open, 40));
    assert_eq!(
        k.text()[..stale],
        whole.0[..stale],
        "the rows up to the limit are the new ones"
    );
    assert!(
        k.code_rows()[10..stale].iter().all(|c| *c),
        "the rows of the screen are code"
    );
    assert_eq!(
        k.text()[stale..],
        before[before.len() - (k.text().len() - stale)..],
        "the tail keeps its rows"
    );
    assert_eq!(
        k.rows().len(),
        src(&open).len(),
        "a row for each source line"
    );
}

// DOC-18, DOC-26: the fence closed again finds the blocks of the screen in the spare store and the
// tail with the same text and state: no block renders, and the blocks are the ones of a new parse.
#[test]
fn a_closed_fence_renders_no_block() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    k.update(&src(&opened(&text)), 40, Some(100));
    let base = k.renders();
    k.update(&src(&text), 40, Some(100));
    assert_eq!(
        k.renders() - base,
        0,
        "no block of the screen or of the tail renders"
    );
    assert_eq!(k.stale(), None, "the tail is current again");
    assert_eq!(all(&k), all(&fresh(&text, 40)));
}

// DOC-16: the place of a block is not part of its identity: lines inserted above shift the blocks
// after them, with no render.
#[test]
fn an_insert_above_shifts_the_blocks() {
    let text = paragraphs(50);
    let mut k = fresh(&text, 40);
    let base = k.renders();
    let edited = text.replacen("paragraph 0\n\n", "paragraph 0\n\na new one\n\n", 1);
    k.update(&src(&edited), 40, Some(10));
    assert_eq!(k.renders() - base, 1, "the new block only");
    assert_eq!(k.stale(), None);
    assert_eq!(all(&k), all(&fresh(&edited, 40)));
}

/// The source lines of the blocks that are not rendered.
fn raw_lines(k: &Kept) -> usize {
    k.blocks.iter().filter(|b| b.raw).map(|b| b.src.len()).sum()
}

/// The rows of `k` up to its first row that is not current are the ones of a new parse of `text`,
/// each source line has a row, and the rows of the blocks that are not rendered are their source
/// lines; the blocks that rendered since `base`.
fn check_limited(k: &Kept, text: &str, base: usize) -> usize {
    let whole = all(&fresh(text, 40));
    let stale = k.stale().expect("the tail is not current");
    assert_eq!(
        k.text()[..stale],
        whole.0[..stale],
        "the rows up to the limit are the new ones"
    );
    assert_eq!(
        k.rows().len(),
        src(text).len(),
        "a row for each source line"
    );
    assert_eq!(k.starts().len(), k.text().len(), "a start for each row");
    k.renders() - base
}

// DOC-10, BUDGET-1 (D16-1): an Enter in a fence of 10,000 lines of json with no blank line moves
// each later cut of the fence: the walk stops at the limit, and the old blocks after it stay.
#[test]
fn an_enter_in_a_long_fence_renders_up_to_the_limit() {
    let body: String = (0..10_000).map(|k| format!("  \"k{k}\": {k},\n")).collect();
    let text = format!("# Title\n\n```json\n{{\n{body}}}\n```\n\nafter\n");
    let mut k = fresh(&text, 40);
    let base = k.renders();
    let edited = text.replacen("  \"k3\": 3,\n", "  \"k3\": 3,\n\n", 1);
    k.update(&src(&edited), 40, Some(100));
    let made = check_limited(&k, &edited, base);
    assert!(made <= 8, "the blocks up to about the limit: {made}");
    assert!(
        k.stale().is_some_and(|s| s < 140),
        "the first row that is not current: {:?}",
        k.stale()
    );
    assert!(
        raw_lines(&k) <= 40,
        "the old pieces stay with their rows: {} lines not rendered",
        raw_lines(&k)
    );
}

// DOC-10, BUDGET-1 (D16-1): a paste of 10,000 lines of rust in a fence near the top renders up to
// the limit; the rest of the pasted lines are rows of their source, not rendered.
#[test]
fn a_long_paste_renders_up_to_the_limit() {
    let text = format!(
        "# Title\n\n```rust\nfn a() {{}}\n```\n\n{}",
        paragraphs(200)
    );
    let mut k = fresh(&text, 40);
    let base = k.renders();
    let pasted: String = (0..10_000).map(|k| format!("let x{k} = {k};\n")).collect();
    let edited = text.replacen("fn a() {}\n", &format!("fn a() {{}}\n{pasted}"), 1);
    k.update(&src(&edited), 40, Some(100));
    let made = check_limited(&k, &edited, base);
    assert!(made <= 8, "the blocks up to about the limit: {made}");
    let rows = k.rows();
    assert_eq!(
        k.text()[rows[9_000]],
        "let x8996 = 8996;",
        "a pasted line far below is a row of its source"
    );
    assert_eq!(
        k.text()
            .iter()
            .rev()
            .find(|r| !r.is_empty())
            .map(String::as_str),
        Some("paragraph 199"),
        "the old blocks after the paste stay"
    );
    assert!(
        raw_lines(&k) < 10_010,
        "the old blocks after the paste stay: {} lines not rendered",
        raw_lines(&k)
    );
}

// DOC-10, BUDGET-1 (D16-1): one update with two distant changes, a fence opened near the top and
// a new last line, renders up to the limit; the old blocks between stay, and the new last line is
// a row of its source.
#[test]
fn two_distant_changes_render_up_to_the_limit() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let base = k.renders();
    let edited = opened(&text).replace("paragraph 1999\n", "the new last line\n");
    k.update(&src(&edited), 40, Some(100));
    let made = check_limited(&k, &edited, base);
    assert!(made <= 60, "the blocks up to about the limit: {made}");
    assert!(
        k.text().iter().any(|r| r == "the new last line"),
        "the new line is a row of its source"
    );
    assert!(
        raw_lines(&k) <= 40,
        "the old blocks between stay with their rows: {} lines not rendered",
        raw_lines(&k)
    );
}

// DOC-10, BUDGET-1 (D16-1): a fence opened above a paragraph of 3,000 lines renders the pieces of
// the fence up to the limit, not to the end of the paragraph.
#[test]
fn a_fence_above_a_long_paragraph_renders_up_to_the_limit() {
    let paragraph: String = (0..3000).map(|k| format!("word{k}\n")).collect();
    let text = format!("# Title\n\nbefore\n\n{paragraph}\nafter\n");
    let mut k = fresh(&text, 40);
    let base = k.renders();
    let edited = text.replacen("before\n\n", "before\n\n```\n", 1);
    k.update(&src(&edited), 40, Some(100));
    let made = check_limited(&k, &edited, base);
    assert!(made <= 8, "the blocks up to about the limit: {made}");
}

// DOC-17, DOC-18, DOC-26 (D16-3): a fence that is opened, gets code, and is closed under its
// opener: the walk goes on past the limit with the blocks of the spare store, meets the old tail
// with the same state, and the tail is current again, equal to a new parse.
#[test]
fn a_fence_closed_under_its_opener_makes_the_tail_current() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let steps = [
        "```rust\n",
        "```rust\nlet a = 1;\n",
        "```rust\nlet a = 1;\nlet b = 2;\n",
        "```rust\nlet a = 1;\nlet b = 2;\n```\n\n",
    ];
    let mut edited = text.clone();
    for step in steps {
        edited = text.replacen("paragraph 4\n", &format!("{step}paragraph 4\n"), 1);
        k.update(&src(&edited), 40, Some(100));
    }
    assert_eq!(k.stale(), None, "the tail is current again");
    assert_eq!(all(&k), all(&fresh(&edited, 40)));
}

// DOC-17 (D16-6): an edit in the tail that is not current, below the limit, renders no block: the
// blocks there stay not current, and each source line has a row.
#[test]
fn an_edit_in_the_stale_tail_renders_nothing() {
    let text = paragraphs(2000);
    let mut k = fresh(&text, 40);
    let open = opened(&text);
    k.update(&src(&open), 40, Some(100));
    let (base, stale) = (k.renders(), k.stale());
    let edited = open.replacen("paragraph 1000\n", "paragraph 1000 edited\n", 1);
    k.update(&src(&edited), 40, Some(100));
    assert_eq!(k.renders() - base, 0, "no block renders");
    assert_eq!(k.stale(), stale, "the tail is not current");
    assert_eq!(
        k.rows().len(),
        src(&edited).len(),
        "a row for each source line"
    );
    k.update(&src(&edited), 40, None);
    assert_eq!(all(&k), all(&fresh(&edited, 40)));
}

/// The place of each block of `k`, its source lines, its rows, its state at its start and whether
/// it is current, from the sums of its blocks (DOC-10, DOC-17).
fn sums(k: &Kept) -> Vec<(usize, usize, usize, usize, Parse, BlockState)> {
    let (mut line, mut row) = (0, 0);
    let mut out = Vec::new();
    for (i, b) in k.blocks.iter().enumerate() {
        let state = if b.raw {
            BlockState::Raw
        } else if k.stale.is_some_and(|s| i >= s) && !b.lit(k.width) || b.width != k.width {
            BlockState::Stale
        } else {
            BlockState::Current
        };
        out.push((line, b.src.len(), row, b.height(), b.at.clone(), state));
        (line, row) = (line + b.src.len(), row + b.height());
    }
    out
}

/// The views of the blocks of `k`.
fn views(k: &Kept) -> Vec<(usize, usize, usize, usize, Parse, BlockState)> {
    (0..k.block_count())
        .map(|i| k.view(i).expect("a view of each block"))
        .map(|v| (v.line, v.lines, v.row, v.rows, v.at.clone(), v.state))
        .collect()
}

/// The views of the blocks of `k` are the sums of its blocks, and the lookups of a row window
/// and of a source line find exactly the blocks of a walk over all of them (DOC-10).
fn check_views(k: &Kept, (a, b): (usize, usize)) -> Result<(), TestCaseError> {
    let views = views(k);
    prop_assert_eq!(&views, &sums(k), "the offsets are the sums of the blocks");
    prop_assert!(
        k.view(k.block_count()).is_none(),
        "no view after the last block"
    );
    // D21-2: the source holds the lines once; no block of the document keeps a copy of them.
    prop_assert!(
        k.blocks.iter().all(|b| matches!(b.src, Lines::At(_))),
        "a block keeps a copy of its lines"
    );
    let (rows, lines) = views.last().map_or((0, 0), |v| (v.2 + v.3, v.0 + v.1));
    let from = a % (rows + 2);
    let to = from + b % (rows + 2);
    let meets: Vec<usize> = (0..views.len())
        .filter(|&i| views[i].2 < to && views[i].2 + views[i].3 > from)
        .collect();
    prop_assert_eq!(
        k.blocks_in(from..to).collect::<Vec<_>>(),
        meets,
        "the blocks of the rows {}..{}",
        from,
        to
    );
    for line in 0..=lines {
        let walk = (0..views.len()).find(|&i| views[i].0 <= line && line < views[i].0 + views[i].1);
        prop_assert_eq!(
            k.block_of_line(line),
            walk,
            "the block of the line {}",
            line
        );
    }
    check_words(k, a, rows)
}

/// The words before each block of `k` and in it are the sums of the words of its rows; of its
/// source under the state before it, while it is not current. `rows` is the count of the rows of
/// `k`, and `a` picks a word to find.
fn check_words(k: &Kept, a: usize, rows: usize) -> Result<(), TestCaseError> {
    let stale = k.stale.unwrap_or(usize::MAX);
    let words: Vec<usize> = k
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| {
            if i >= stale {
                b.count()
            } else {
                b.words.iter().sum()
            }
        })
        .collect();
    let before: Vec<usize> = words
        .iter()
        .scan(0, |sum, w| Some(mem::replace(sum, *sum + w)))
        .collect();
    let seen: Vec<(usize, usize)> = (0..k.block_count())
        .filter_map(|i| k.view(i))
        .map(|v| (v.words_before, v.words))
        .collect();
    prop_assert_eq!(
        seen,
        before
            .iter()
            .copied()
            .zip(words.iter().copied())
            .collect::<Vec<_>>()
    );
    let total: usize = words.iter().sum();
    prop_assert_eq!(k.totals(), (rows, total));
    for n in [0, a % (total + 2), total] {
        let walk = (0..words.len()).find(|&i| before[i] + words[i] > n);
        prop_assert_eq!(
            k.block_of_word(n),
            walk,
            "the block of the word after {}",
            n
        );
    }
    Ok(())
}

/// Each block of `k` before the first one whose state is not current starts at the line and in the
/// state of a block of a new parse of `text` at `width`, with its lines, and a current block has
/// its rows (DOC-16, DOC-17, D16-8).
fn check_chain(k: &Kept, text: &str, width: usize) -> Result<(), TestCaseError> {
    let whole = fresh(text, width);
    for i in 0..k.stale.unwrap_or(k.block_count()) {
        let v = k.view(i).expect("a view");
        let w = whole
            .view(whole.block_of_line(v.line).expect("a block"))
            .expect("a view");
        prop_assert_eq!(
            (v.line, v.lines, v.at),
            (w.line, w.lines, w.at),
            "the state of the block {}",
            i
        );
        if v.state == BlockState::Current {
            prop_assert_eq!(v.text, w.text, "the rows of the block {}", i);
        }
    }
    // D16-8: a block after the first one that is not current is current only with the rows of a
    // new parse.
    for v in (k.stale.unwrap_or(k.block_count())..k.block_count())
        .filter_map(|i| k.view(i))
        .filter(|v| v.state == BlockState::Current)
    {
        let w = whole
            .view(whole.block_of_line(v.line).expect("a block"))
            .expect("a view");
        prop_assert_eq!(
            (v.line, v.lines, v.at, v.text),
            (w.line, w.lines, w.at, w.text),
            "the rows of the block at the line {}",
            v.line
        );
    }
    Ok(())
}

// DOC-10, DOC-17: the views of the blocks of a new `Kept` are current, and a row window finds its
// blocks: the row of the second paragraph is in its block alone.
#[test]
fn the_blocks_of_a_row_window() {
    let k = fresh(DOC, 40);
    let all = views(&k);
    assert!(all.iter().all(|v| v.5 == BlockState::Current));
    let second = k
        .block_of_line(4)
        .expect("the block of the second paragraph");
    let (line, lines, row, rows) = (all[second].0, all[second].1, all[second].2, all[second].3);
    assert!(
        (line..line + lines).contains(&4),
        "the block holds the line"
    );
    let text = k.text();
    let shown = (row..row + rows)
        .position(|r| text[r] == "The second paragraph.")
        .expect("the row of the paragraph")
        + row;
    assert_eq!(k.blocks_in(shown..shown + 1).collect::<Vec<_>>(), [second]);
    assert_eq!(
        k.block_of_line(usize::MAX),
        None,
        "no block after the last line"
    );
}

/// One update: one or two changes at places of the lines, each the number of lines it deletes and
/// the lines it inserts, the limit of rows, whether the width changes, the limit of a scroll after
/// it, and whether the lines that changed are known, as an editor knows them, with the lines that
/// it names more than the ones that changed at the start and at the end.
type Edit = (
    Vec<(prop::sample::Index, usize, Vec<String>)>,
    Option<usize>,
    bool,
    Option<usize>,
    Option<(usize, usize)>,
);

fn edit() -> impl Strategy<Value = Edit> {
    let change = (
        any::<prop::sample::Index>(),
        0usize..4,
        prop::collection::vec(line(), 0..4),
    );
    (
        prop::collection::vec(change, 1..3),
        prop::option::of(0usize..40),
        prop::bool::weighted(0.2),
        prop::option::weighted(0.3, 0usize..80),
        prop::option::of((0usize..3, 0usize..3)),
    )
}

/// The update of `k` from the lines `before` to the text `text` at `width` up to `limit`: with
/// `known`, through the lines of an editor that names the lines that changed, more lines than the
/// ones that changed by the numbers of `known`; else through a compare of all lines (DOC-7).
fn update(
    k: &mut Kept,
    before: &[(String, Mark)],
    text: &str,
    (width, limit): (usize, Option<usize>),
    known: Option<(usize, usize)>,
) {
    let lines = src(text);
    let Some((more, more_after)) = known else {
        return k.update(&lines, width, limit);
    };
    let same = before
        .iter()
        .zip(&lines)
        .take_while(|(a, b)| a == b)
        .count();
    let room = before.len().min(lines.len()) - same;
    let after = before
        .iter()
        .rev()
        .zip(lines.iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    let lines: Vec<String> = lines.into_iter().map(|(l, _)| l).collect();
    k.update_lines(
        &lines,
        Some((same.saturating_sub(more), after.saturating_sub(more_after))),
        width,
        limit,
    );
}

fn line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "",
        "",
        "# Title",
        "prose that wraps at a narrow width of the column",
        "- item",
        "```",
        "code",
        "| a |",
        "|---|",
        "> quote",
        "---",
        "#tag #other",
        "  - [ ] nested task",
        "* star",
        "- - -",
        "> - quoted item",
        "## heading",
        "1. numbered **bold**",
        "```rust",
        "/* a comment",
        "the end */",
        "let x = 1;",
        "--- ---",
        "a  b",
        "Table: x",
        "~~~",
        "~~~~rust",
        "````",
        "``` no close",
        "```a`b",
        "~~~ a`b",
    ])
    .prop_map(str::to_string)
}

/// The geometry of a whole code file in the language `lang`, rendered at once.
fn whole_code(text: &str, lang: &str, width: usize) -> (Vec<String>, Vec<usize>, Vec<usize>) {
    let lines: Vec<String> = src(text).into_iter().map(|(l, _)| l).collect();
    let r = code::render(&lines, lang, width, &theme::THEMES[0]);
    (
        r.lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect(),
        r.rows,
        r.words,
    )
}

// DOC-8: in a code file a block is a line: an edit of one line wraps that line again, and no
// other.
#[test]
fn an_edit_of_code_renders_only_its_line() {
    let file = "fn main() {\n\tlet x = 1;\n}\n";
    let mut k = Kept::code("rs");
    k.update(&src(file), 20, None);
    assert_eq!(k.renders(), 3, "each line is a block");
    assert_eq!(
        kept(&k),
        whole_code(file, "rs", 20),
        "the colors of the language change no row"
    );
    let before = k.renders();
    let edited = file.replace("let x = 1;", "let x = \"a long text that wraps\";");
    k.update(&src(&edited), 20, None);
    assert_eq!(k.renders() - before, 1, "only the changed line");
    assert_eq!(kept(&k), whole_code(&edited, "rs", 20));
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 500,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(testing::proptest_seed()),
        ..ProptestConfig::default()
    })]

    // DOC-7, DOC-15, DOC-16: after each edit, the blocks that the model keeps are the geometry of
    // the whole document, and their tags the ones of a scan of the whole text.
    #[test]
    fn the_kept_blocks_follow_each_edit(edits in prop::collection::vec(prop::collection::vec(line(), 0..50), 1..6), width in 12usize..50) {
        let mut k = Kept::new(true);
        for lines in edits {
            let text = lines.join("\n");
            k.update(&src(&text), width, None);
            prop_assert_eq!(kept(&k), whole(&text, width));
            prop_assert_eq!(k.tags(), &note_names::tags_in(&text)[..], "the tags of a scan of the whole text");
            let live = render_live(&src(&text), width, &theme::THEMES[0], None);
            prop_assert_eq!(k.code_rows(), live.code.clone(), "the marks of code");
            prop_assert_eq!(k.starts(), live.starts, "the start of each row in the source");
        }
    }

    // DOC-10, DOC-15 to DOC-18, DOC-25: after each edit, resize and scroll, the blocks up to the
    // first one that is not current are the ones of a new parse, and each source line has a row;
    // with no limit, and after an update with no limit, all of them are. A scroll renders up to its
    // limit. The words are the ones of a new parse. The offsets of the blocks are their sums, and
    // the lookups of a row window and of a line find the blocks (D17-5). An update with the lines
    // that changed known, as an editor knows them, gives the same (DOC-7), and the tags of the
    // blocks are the ones of a scan of the whole text (BUDGET-1).
    #[test]
    fn an_edit_with_a_limit_keeps_the_rest(base in prop::collection::vec(line(), 0..60), edits in prop::collection::vec(edit(), 1..8), width in 12usize..50, window in (0usize..400, 0usize..400)) {
        let mut lines = base;
        let mut k = Kept::new(true);
        let mut w = width;
        k.update(&src(&lines.join("\n")), width, None);
        for (changes, limit, resize, scroll, known) in edits {
            let before = src(&lines.join("\n"));
            for (at, delete, insert) in changes {
                let at = at.index(lines.len() + 1);
                let end = (at + delete).min(lines.len());
                lines.splice(at..end, insert);
            }
            let text = lines.join("\n");
            w = if resize && w == width { width + 7 } else if resize { width } else { w };
            update(&mut k, &before, &text, (w, limit), known);
            prop_assert_eq!(k.tags(), &note_names::tags_in(&text)[..], "the tags of a scan of the whole text");
            if let Some(scroll) = scroll {
                k.extend(0..scroll);
                prop_assert!(k.stale().is_none_or(|s| s >= scroll), "a scroll renders up to {}: {:?}", scroll, k.stale());
                // A jump to rows further down skims the blocks above them (D16-8).
                let far = scroll + window.0 % 60;
                k.extend(far..far + window.1 % 30);
            }
            check_views(&k, window)?;
            check_chain(&k, &text, w)?;
            let whole = all(&fresh(&text, w));
            prop_assert_eq!(k.totals().1, whole.2.iter().sum::<usize>(), "the words of a new parse");
            prop_assert_eq!(k.words().iter().sum::<usize>(), whole.2.iter().sum::<usize>(), "the words of the rows");
            prop_assert_eq!(k.rows().len(), src(&text).len(), "a row for each source line");
            prop_assert_eq!(k.starts().len(), k.text().len(), "a start for each row");
            let current = k.stale().unwrap_or(whole.0.len());
            prop_assert_eq!(&k.text()[..current], &whole.0[..current]);
            prop_assert_eq!(&k.words()[..current], &whole.2[..current]);
            prop_assert_eq!(&k.starts()[..current], &whole.3[..current]);
            prop_assert_eq!(&k.code_rows()[..current], &whole.4[..current]);
            let lines = k.rows().iter().take_while(|r| **r < current).count();
            prop_assert_eq!(&k.rows()[..lines], &whole.1[..lines], "the row of each line of the current part");
            if limit.is_none() {
                prop_assert_eq!(k.stale(), None);
            }
            if k.stale().is_none() {
                prop_assert_eq!(all(&k), whole);
                prop_assert_eq!(views(&k), views(&fresh(&text, w)), "the blocks of a new parse");
            }
        }
        let text = lines.join("\n");
        k.update(&src(&text), w, None);
        prop_assert_eq!(all(&k), all(&fresh(&text, w)));
    }

    // DOC-8: after each edit of a code file, the lines that the model keeps are the geometry of
    // the whole file.
    #[test]
    fn the_kept_lines_of_code_follow_each_edit(edits in prop::collection::vec(prop::collection::vec(line(), 0..20), 1..6), width in 12usize..50) {
        let mut k = Kept::code("");
        for lines in edits {
            let text = lines.join("\n").replace("code", "\tcode");
            k.update(&src(&text), width, None);
            prop_assert_eq!(kept(&k), whole_code(&text, "", width));
            let lines: Vec<String> = src(&text).into_iter().map(|(l, _)| l).collect();
            prop_assert_eq!(k.starts(), code::render(&lines, "", width, &theme::THEMES[0]).starts);
        }
    }
}

// DOC-26: the blocks of earlier texts stay within a limit of memory: at most twice the rows of the
// document, or 1,024 rows: edits and resizes through several widths put more rows than that into
// the store.
#[test]
fn the_spare_blocks_stay_within_a_limit() {
    let text = paragraphs(600);
    let mut k = fresh(&text, 40);
    for i in 0..300 {
        let edited = text.replacen(
            &format!("paragraph {i}\n"),
            &format!("paragraph {i} edited\n"),
            1,
        );
        k.update(&src(&edited), 40, None);
    }
    let mut put = 0;
    for width in [30, 20, 15, 12, 11] {
        put += k.text().len();
        k.update(&src(&text), width, None);
    }
    let max = (2 * k.text().len()).max(1024);
    assert!(
        put > max,
        "the resizes put {put} rows into the store, more than {max}"
    );
    assert!(k.spare.rows() <= max, "{} rows", k.spare.rows());
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 500,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(testing::proptest_seed()),
        ..ProptestConfig::default()
    })]

    // DOC-9, DOC-17, DOC-25: the property `an_edit_with_a_limit_keeps_the_rest` from the state
    // that the app has: a document, prose or code, after `open` at a line, with a skim above the
    // window before an update. The words are the ones of a new parse, none for code (DOC-8), and
    // each current block has the rows of a whole render.
    #[test]
    fn edits_after_an_open_keep_the_rest(base in prop::collection::vec(line(), 0..120), at in any::<prop::sample::Index>(), around in (0usize..12, 1usize..20), edits in prop::collection::vec((edit(), prop::option::of(0usize..120)), 1..8), width in 12usize..50, window in (0usize..400, 0usize..400), code in prop::bool::weighted(0.3)) {
        let mut lines = base;
        let new = || if code { Kept::code("rs") } else { Kept::new(true) };
        let fresh_of = |text: &str, w: usize| { let mut k = new(); k.update(&src(text), w, None); k };
        let (mut k, mut w) = (new(), width);
        k.open(&src(&lines.join("\n")), width, at.index(lines.len() + 1), around);
        check_views(&k, window)?;
        for ((changes, limit, resize, scroll, known), skim) in edits {
            let before = src(&lines.join("\n"));
            for (at, delete, insert) in changes {
                let at = at.index(lines.len() + 1);
                let end = (at + delete).min(lines.len());
                lines.splice(at..end, insert);
            }
            let text = lines.join("\n");
            w = if resize && w == width { width + 7 } else if resize { width } else { w };
            let limit = match (skim, limit) {
                (Some(top), Some(l)) => { k.skim_above(top); Some(top + l) }
                (_, l) => l,
            };
            update(&mut k, &before, &text, (w, limit), known);
            if let Some(scroll) = scroll {
                k.extend(scroll + window.0 % 60..scroll + window.0 % 60 + window.1 % 30 + 1);
            }
            check_views(&k, window)?;
            let whole = fresh_of(&text, w);
            prop_assert_eq!(k.totals().1, all(&whole).2.iter().sum::<usize>(), "the words of a new parse");
            prop_assert_eq!(k.rows().len(), src(&text).len(), "a row for each source line");
            for v in (0..k.block_count()).filter_map(|i| k.view(i)).filter(|v| v.state == BlockState::Current && v.lines > 0) {
                let b = whole.block_of_line(v.line).and_then(|j| whole.view(j));
                let same = b.as_ref().is_some_and(|b| b.line == v.line && b.lines == v.lines && b.text == v.text);
                prop_assert!(same, "the current block at the line {} has other rows than a new parse: {:?} / {:?}", v.line, v.text, b.map(|b| b.text.to_vec()));
            }
        }
        let text = lines.join("\n");
        k.update(&src(&text), w, None);
        prop_assert_eq!(all(&k), all(&fresh_of(&text, w)));
    }
}

// DOC-7, DOC-17 (D24-3): the live part of a line in a block that is not rendered is that line
// alone: one row, at the row of the line, with the words of the line, whatever line of the block it
// is.
#[test]
fn the_live_part_of_a_raw_block_is_its_line_alone() {
    let text: String = (0..300)
        .map(|i| format!("first line {i}\nsecond line has more words {i}\nthird {i}\n\n"))
        .collect();
    let mut k = Kept::new(false);
    k.update(&src(&text), 40, Some(10));
    let cursor = 801;
    let v = k
        .view(k.block_of_line(cursor).expect("a block"))
        .expect("a view");
    assert!(
        v.state == BlockState::Raw && v.lines > 2 && cursor > v.line,
        "a line inside a block of lines that is not rendered: {:?}",
        (v.state, v.line, v.lines)
    );
    let row = v.row + (cursor - v.line);
    let live = k.live(cursor, true).expect("a live part");
    assert_eq!(
        (live.line, live.row, live.rows),
        (cursor, row, 1),
        "the line alone"
    );
    assert_eq!(
        live.words,
        count_words(&src(&text)[cursor].0),
        "the words of the line"
    );
    assert_eq!(live.block.lines.len(), 1, "one row of source");
}

// NOTE-54, NOTE-13: the tags of the model skip the tags in each form of fence, as a scan of the
// whole text does, also after an edit that makes a fence longer.
#[test]
fn the_tags_of_the_model_skip_each_form_of_fence() {
    let text = "#one\n\n~~~c\n#include x\n~~~\n\n````\n```\n#inner\n```\n````\n\n#two";
    let mut k = Kept::new(true);
    k.update(&src(text), 40, None);
    assert_eq!(k.tags(), ["one", "two"]);
    let longer = text.replacen("~~~c", "~~~~c", 1);
    k.update(&src(&longer), 40, None);
    assert_eq!(
        k.tags(),
        ["one"],
        "the block of four tildes runs to the end"
    );
    assert_eq!(k.tags(), &note_names::tags_in(&longer)[..]);
}
