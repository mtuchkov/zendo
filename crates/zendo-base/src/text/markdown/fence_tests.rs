//! The cache of the pieces of code (DOC-26, BUDGET-1), and the rule of the fences of code blocks
//! (NOTE-54).
use super::{Arc, CACHE_BYTES, Fence, HashMap, Opener, put};
use crate::core::shared::theme::THEMES;
use crate::testing::{filled, styled_chars};
use crate::text::markdown::split::{Parse, Splits, render_from};
use crate::text::markdown::{Kept, inked, inked_blocks, plain, render};
use crate::text::{decor, highlight};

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

/// For each source line of `text`, whether the whole render shows it as code. On the way it checks
/// that the skim and the render agree on each block (DOC-16): the split state at the start of each
/// block is the fence that the render has open there, each block renders alone as in the whole, and
/// the blocks that the model keeps, with the colors of the cache of the view, are the whole render.
fn code_of(text: &str) -> Vec<bool> {
    let (src, width) = (plain(text), 40);
    let whole = inked(&src, width, false);
    let mut splits = Splits::new(&src, 0, None);
    let mut at = Parse::start(false);
    while let Some(range) = splits.next() {
        let line = range.end;
        at = render_from(&src[range], width, at, None, false).1;
        assert_eq!(
            splits.fenced(),
            at.fence.as_ref().map(|f| f.opener()),
            "the split and the render at the line {line} of {text:?}"
        );
    }
    let parts = inked_blocks(&src, width, false);
    assert_eq!(
        (&parts.lines, &parts.rows, &parts.code),
        (&whole.lines, &whole.rows, &whole.code),
        "the blocks render as the whole: {text:?}"
    );
    let mut kept = Kept::new(false);
    kept.update(&src, width, None);
    assert_painted(&kept, text);
    (0..src.len()).map(|i| whole.code[whole.rows[i]]).collect()
}

/// The blocks that `kept` keeps of `text` at the width 40, with the colors that the cache of the
/// view has of its runs of code, are the whole render (DOC-3).
fn assert_painted(kept: &Kept, text: &str) {
    let theme = &THEMES[0];
    let model: Vec<_> = decor::painted(kept, &filled(kept))
        .iter()
        .map(|row| row.line(theme))
        .collect();
    assert_eq!(
        styled_chars(&model),
        styled_chars(&render(&plain(text), 40, theme, false).lines),
        "the model with the colors of the view: {text:?}"
    );
}

/// The lines `lines` of a text of `n` lines.
fn lines_of(n: usize, lines: &[usize]) -> Vec<bool> {
    (0..n).map(|i| lines.contains(&i)).collect()
}

// NOTE-54: a fence of tildes opens a code block, which a line of backticks, a fence of tildes with
// a word after it, and a heading do not close; a fence of more tildes closes it.
#[test]
fn a_fence_of_tildes_holds_code_up_to_a_fence_of_tildes() {
    let text = "prose\n\n~~~rust\nlet a = 1;\n```\n~~\n~~~ no close\n\n# no heading\n~~~~\nafter";
    assert_eq!(code_of(text), lines_of(11, &[3, 4, 5, 6, 7, 8]));
}

// NOTE-54: a block opened by four backticks keeps a fence of three backticks as code.
#[test]
fn four_backticks_keep_a_fence_of_three_as_code() {
    let text = "````md\n```rust\nlet a = 1;\n```\n````\nafter";
    assert_eq!(code_of(text), lines_of(6, &[1, 2, 3]));
}

// NOTE-54: a fence shorter than the one that opens the block is code; a longer one closes it.
#[test]
fn a_shorter_fence_is_code_and_a_longer_one_closes() {
    let text = "~~~~\n~~~\nlet a = 1;\n~~~~~\nafter\n\n`````\n````\n``````\nafter";
    assert_eq!(code_of(text), lines_of(10, &[1, 2, 7]));
}

// NOTE-54: a block of tildes that no fence closes holds the lines to the end of the text.
#[test]
fn an_open_fence_of_tildes_holds_the_rest_of_the_text() {
    let text = "prose\n~~~\n# no heading\n\n- no item\n```";
    assert_eq!(code_of(text), lines_of(6, &[2, 3, 4, 5]));
}

// NOTE-54, DOC-3: an edit that makes a fence longer, or shorter again, moves the code after it: the
// model, with the colors of the view, is the whole render after each edit.
#[test]
fn an_edit_of_the_length_of_a_fence_moves_the_code_after_it() {
    let short = "```rust\nlet a = 1;\n```\nprose\n```py\nx = 1\n```\n\n~~~sh\nls\n~~~\n";
    let long = short.replacen("```rust", "````rust", 1);
    let tilde = long.replacen("~~~sh", "~~~~sh", 1);
    let mut kept = Kept::new(false);
    for text in [short, &long, &tilde, &long, short] {
        kept.update(&plain(text), 40, None);
        assert_painted(&kept, text);
    }
}

// NOTE-54: three backticks or three tildes or more open a block; only a fence of the same char, at
// least as long, with nothing after it but spaces, closes it.
#[test]
fn a_fence_closes_only_with_the_same_char_and_length() {
    for line in ["``", "~~", "`~~", "- ```", "text", "```a`b", "> ```"] {
        assert_eq!(Opener::of(line), None, "{line:?} opens no block");
    }
    let tildes = Opener::of("  ~~~~ rust").expect("tildes open a block");
    let ticks = Opener::of("```rust").expect("backticks open a block");
    assert!(
        Opener::of("~~~ a`b").is_some(),
        "a backtick in the info of tildes"
    );
    let closes = |o: Opener, line: &str| o.closes(line);
    assert!(closes(tildes, "~~~~") && closes(tildes, "  ~~~~~~  "));
    for line in ["~~~", "````", "~~~~ x", "~~~~`", "code"] {
        assert!(!closes(tildes, line), "{line:?} does not close ~~~~");
    }
    assert!(closes(ticks, "```") && closes(ticks, "`````"));
    assert!(!closes(ticks, "~~~") && !closes(ticks, "```rust") && !closes(ticks, "``"));
    assert_eq!(Opener::after(None, "~~~"), Opener::of("~~~"));
    assert_eq!(
        Opener::after(Some(ticks), "~~~"),
        Some(ticks),
        "code in the block"
    );
    assert_eq!(Opener::after(Some(ticks), "````"), None, "the block closes");
}

// NOTE-54: a fence in a block quote, and a line of backticks with a backtick in its info string, open
// no code block: their lines are text.
#[test]
fn a_fence_in_a_quote_and_a_fence_with_a_backtick_in_its_info_are_text() {
    assert_eq!(code_of("> ~~~\n> # quote\n> ~~~\nafter"), lines_of(4, &[]));
    assert_eq!(code_of("```a`b\nprose\n\nmore"), lines_of(4, &[]));
}
