//! The blocks that the model keeps, and the ones that an edit renders again (DOC-7, DOC-15,
//! DOC-16).
use super::*;
use proptest::prelude::*;

fn src(text: &str) -> Vec<(String, Mark)> {
    plain(text)
}

/// The geometry of the whole document, rendered at once.
fn whole(text: &str, width: usize) -> (Vec<String>, Vec<usize>, Vec<usize>) {
    let r = render_text(&src(text), width, &crate::core::ui::theme::THEMES[0], true, None, false);
    (r.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect(), r.rows, r.words)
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
    assert_eq!(k.renders() - before, 1, "the first block only: the state after it is the same");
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

// DOC-15, DOC-16: an edit of a line of a fence renders its piece and each later piece of the
// fence again, and no block after the fence.
#[test]
fn an_edit_in_a_fence_renders_the_rest_of_the_fence() {
    let mut k = Kept::new(false);
    k.update(&src(FENCE), 40, None);
    assert_eq!(k.renders(), 5, "three pieces of the fence and two blocks");
    let edited = FENCE.replace("let a = 1;", "let a = /* 1;");
    k.update(&src(&edited), 40, None);
    assert_eq!(k.renders() - 5, 3, "the pieces of the fence only");
    let r = render_text(&src(&edited), 40, &crate::core::ui::theme::THEMES[0], false, None, false);
    assert_eq!(k.text(), r.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect::<String>()).collect::<Vec<_>>());
}

/// The rows, the row of each line, the words, the starts and the marks of code.
type Geometry = (Vec<String>, Vec<usize>, Vec<usize>, Vec<Option<(usize, usize)>>, Vec<bool>);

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
    assert!((100..110).contains(&stale), "the first row that is not current: {stale}");
    let whole = all(&fresh(&open, 40));
    assert_eq!(k.text()[..stale], whole.0[..stale], "the rows up to the limit are the new ones");
    assert!(k.code_rows()[10..stale].iter().all(|c| *c), "the rows of the screen are code");
    assert_eq!(k.text()[stale..], before[before.len() - (k.text().len() - stale)..], "the tail keeps its rows");
    assert_eq!(k.rows().len(), src(&open).len(), "a row for each source line");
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
    assert_eq!(k.renders() - base, 0, "no block of the screen or of the tail renders");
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

/// An edit: at a place of the lines, the number of lines it deletes, the lines it inserts, and the
/// limit of rows.
type Edit = (prop::sample::Index, usize, Vec<String>, Option<usize>);

fn edit() -> impl Strategy<Value = Edit> {
    (any::<prop::sample::Index>(), 0usize..4, prop::collection::vec(line(), 0..4), prop::option::of(0usize..40))
}

fn line() -> impl Strategy<Value = String> {
    prop::sample::select(vec!["", "", "# Title", "prose that wraps at a narrow width of the column", "- item", "```", "code", "| a |", "|---|", "> quote", "---", "#tag #other", "  - [ ] nested task", "* star", "- - -", "> - quoted item", "## heading", "1. numbered **bold**", "```rust", "/* a comment", "the end */", "let x = 1;"]).prop_map(str::to_string)
}

/// The geometry of a whole code file in the language `lang`, rendered at once.
fn whole_code(text: &str, lang: &str, width: usize) -> (Vec<String>, Vec<usize>, Vec<usize>) {
    let lines: Vec<String> = src(text).into_iter().map(|(l, _)| l).collect();
    let r = crate::text::code::render(&lines, lang, width, &crate::core::ui::theme::THEMES[0]);
    (r.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect(), r.rows, r.words)
}

// DOC-8: in a code file a block is a line: an edit of one line wraps that line again, and no
// other.
#[test]
fn an_edit_of_code_renders_only_its_line() {
    let file = "fn main() {\n\tlet x = 1;\n}\n";
    let mut k = Kept::code();
    k.update(&src(file), 20, None);
    assert_eq!(k.renders(), 3, "each line is a block");
    assert_eq!(kept(&k), whole_code(file, "rs", 20), "the colors of the language change no row");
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
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-7, DOC-15, DOC-16: after each edit, the blocks that the model keeps are the geometry of
    // the whole document.
    #[test]
    fn the_kept_blocks_follow_each_edit(edits in prop::collection::vec(prop::collection::vec(line(), 0..50), 1..6), width in 12usize..50) {
        let mut k = Kept::new(true);
        for lines in edits {
            let text = lines.join("\n");
            k.update(&src(&text), width, None);
            prop_assert_eq!(kept(&k), whole(&text, width));
            let live = render_live(&src(&text), width, &crate::core::ui::theme::THEMES[0], None);
            prop_assert_eq!(k.code_rows(), live.code.clone(), "the marks of code");
            prop_assert_eq!(k.starts(), live.starts, "the start of each row in the source");
        }
    }

    // DOC-10, DOC-15 to DOC-18: after each edit, the blocks up to the first one that is not current
    // are the ones of a new parse, and each source line has a row; with no limit, and after an
    // update with no limit, all of them are.
    #[test]
    fn an_edit_with_a_limit_keeps_the_rest(base in prop::collection::vec(line(), 0..60), edits in prop::collection::vec(edit(), 1..8), width in 12usize..50) {
        let mut lines = base;
        let mut k = Kept::new(true);
        k.update(&src(&lines.join("\n")), width, None);
        for (at, delete, insert, limit) in edits {
            let at = at.index(lines.len() + 1);
            let end = (at + delete).min(lines.len());
            lines.splice(at..end, insert);
            let text = lines.join("\n");
            k.update(&src(&text), width, limit);
            let whole = all(&fresh(&text, width));
            prop_assert_eq!(k.rows().len(), src(&text).len(), "a row for each source line");
            prop_assert_eq!(k.starts().len(), k.text().len(), "a start for each row");
            let current = k.stale().unwrap_or(whole.0.len());
            prop_assert_eq!(&k.text()[..current], &whole.0[..current]);
            prop_assert_eq!(&k.code_rows()[..current], &whole.4[..current]);
            if limit.is_none() {
                prop_assert_eq!(k.stale(), None);
                prop_assert_eq!(all(&k), whole);
            }
        }
        let text = lines.join("\n");
        k.update(&src(&text), width, None);
        prop_assert_eq!(all(&k), all(&fresh(&text, width)));
    }

    // DOC-8: after each edit of a code file, the lines that the model keeps are the geometry of
    // the whole file.
    #[test]
    fn the_kept_lines_of_code_follow_each_edit(edits in prop::collection::vec(prop::collection::vec(line(), 0..20), 1..6), width in 12usize..50) {
        let mut k = Kept::code();
        for lines in edits {
            let text = lines.join("\n").replace("code", "\tcode");
            k.update(&src(&text), width, None);
            prop_assert_eq!(kept(&k), whole_code(&text, "", width));
            let lines: Vec<String> = src(&text).into_iter().map(|(l, _)| l).collect();
            prop_assert_eq!(k.starts(), crate::text::code::render(&lines, "", width, &crate::core::ui::theme::THEMES[0]).starts);
        }
    }
}

// DOC-26: the blocks of earlier texts stay within a limit of memory: at most twice the rows of the
// document, or 1,024 rows.
#[test]
fn the_spare_blocks_stay_within_a_limit() {
    let text = paragraphs(300);
    let mut k = fresh(&text, 40);
    for i in 0..300 {
        let edited = text.replacen(&format!("paragraph {i}\n"), &format!("paragraph {i} edited\n"), 1);
        k.update(&src(&edited), 40, None);
    }
    k.update(&src(&text), 20, None);
    assert!(k.spare.rows() <= (2 * k.text().len()).max(1024), "{} rows", k.spare.rows());
}
