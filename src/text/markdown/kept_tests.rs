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
    k.update(&src(DOC), 40);
    assert_eq!(kept(&k), whole(DOC, 40));
    let before = k.renders();
    let edited = DOC.replace("second paragraph", "second paragraph, longer now");
    k.update(&src(&edited), 40);
    assert_eq!(k.renders() - before, 1, "only the changed block");
    assert_eq!(kept(&k), whole(&edited, 40));
}

// DOC-16: a block is the same only with the same text and the same state at its start: when the
// title goes, the blank after it shows, and each block after it renders again.
#[test]
fn a_new_state_renders_the_blocks_after_it() {
    let mut k = Kept::new(true);
    k.update(&src(DOC), 40);
    let before = k.renders();
    let edited = DOC.replace("# Title", "Title");
    k.update(&src(&edited), 40);
    assert_eq!(kept(&k), whole(&edited, 40));
    assert_eq!(k.renders() - before, 1, "the first block only: the state after it is the same");
}

// DOC-2, DOC-7: a resize wraps each block again.
#[test]
fn a_resize_renders_each_block() {
    let mut k = Kept::new(true);
    k.update(&src(DOC), 40);
    let before = k.renders();
    k.update(&src(DOC), 20);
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
    k.update(&src(FENCE), 40);
    assert_eq!(k.renders(), 5, "three pieces of the fence and two blocks");
    let edited = FENCE.replace("let a = 1;", "let a = /* 1;");
    k.update(&src(&edited), 40);
    assert_eq!(k.renders() - 5, 3, "the pieces of the fence only");
    let r = render_text(&src(&edited), 40, &crate::core::ui::theme::THEMES[0], false, None, false);
    assert_eq!(k.text(), r.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect::<String>()).collect::<Vec<_>>());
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
    k.update(&src(file), 20);
    assert_eq!(k.renders(), 3, "each line is a block");
    assert_eq!(kept(&k), whole_code(file, "rs", 20), "the colors of the language change no row");
    let before = k.renders();
    let edited = file.replace("let x = 1;", "let x = \"a long text that wraps\";");
    k.update(&src(&edited), 20);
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
            k.update(&src(&text), width);
            prop_assert_eq!(kept(&k), whole(&text, width));
            let live = render_live(&src(&text), width, &crate::core::ui::theme::THEMES[0], None);
            prop_assert_eq!(k.code_rows(), live.code.clone(), "the marks of code");
            prop_assert_eq!(k.starts(), live.starts, "the start of each row in the source");
        }
    }

    // DOC-8: after each edit of a code file, the lines that the model keeps are the geometry of
    // the whole file.
    #[test]
    fn the_kept_lines_of_code_follow_each_edit(edits in prop::collection::vec(prop::collection::vec(line(), 0..20), 1..6), width in 12usize..50) {
        let mut k = Kept::code();
        for lines in edits {
            let text = lines.join("\n").replace("code", "\tcode");
            k.update(&src(&text), width);
            prop_assert_eq!(kept(&k), whole_code(&text, "", width));
            let lines: Vec<String> = src(&text).into_iter().map(|(l, _)| l).collect();
            prop_assert_eq!(k.starts(), crate::text::code::render(&lines, "", width, &crate::core::ui::theme::THEMES[0]).starts);
        }
    }
}
