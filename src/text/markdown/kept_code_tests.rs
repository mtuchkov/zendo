//! The lines of a code file that the model keeps with no highlight (DOC-3, DOC-8, DOC-15, DOC-16):
//! they render as the whole file, an edit renders again only the lines whose text changed, and
//! with the highlight of the cache of the view they have the colors of the whole file.
use super::{BlockState, Kept, Mark};
use crate::core::shared::theme::THEMES;
use crate::testing::filled;
use crate::text::markdown::Rendered;
use crate::text::markdown::plain;
use crate::text::{code, decor, highlight};
use proptest::prelude::{
    BoxedStrategy, ProptestConfig, Strategy, prop, prop_assert_eq, prop_oneof, proptest,
};
use proptest::test_runner::RngSeed;
use ratatui::text::Line;
use std::env;

fn src(lines: &[String]) -> Vec<(String, Mark)> {
    lines.iter().map(|l| (l.clone(), Mark::None)).collect()
}

/// The lines of rust: comments and strings that span lines, tabs, and a line that wraps.
fn rust_line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "fn main() {", "}", "    let x = 1; // a note", "/* a comment", "   that goes on", "the end */ let y = 2;", "let s = \"a string", "that ends\";", "", "",
        "impl A { fn f(&self) -> u8 { 0 } }", "    if a { b() } else { c(\"}\") }", "let r = r#\"raw", "\"#;", "\t\tlet tab = '\\t';",
        "let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]; // a long line that wraps",
    ])
    .prop_map(str::to_string)
}

/// The lines of python: strings of three quotes that span lines.
fn python_line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "def f(x):",
        "    return x + 1",
        "\"\"\"a doc",
        "that ends\"\"\"",
        "# a comment",
        "",
        "s = 'text'",
        "class A:",
        "    '''single",
        "    end'''",
        "x = [1,",
        "     2]",
    ])
    .prop_map(str::to_string)
}

/// The lines of toml, a language that is off in the fences of a note and on in a code file (D20-5).
fn toml_line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "[section]",
        "key = \"value\"",
        "# a comment",
        "list = [1, 2,",
        "  3]",
        "",
        "text = \"\"\"a long",
        "string\"\"\"",
    ])
    .prop_map(str::to_string)
}

/// A file: rust, python, toml, a language that zendo does not know, or rust of one long line.
fn file() -> impl Strategy<Value = (&'static str, Vec<Vec<String>>)> {
    let texts = |line: BoxedStrategy<String>| {
        prop::collection::vec(prop::collection::vec(line, 0..40), 1..5)
    };
    let long = (1usize..400).prop_map(|n| {
        vec![vec![
            "let s = \"x\"; /* y */ ".repeat(n / 20 + 1)[..n].to_string(),
        ]]
    });
    prop_oneof![
        texts(rust_line().boxed()).prop_map(|t| ("rs", t)),
        texts(python_line().boxed()).prop_map(|t| ("py", t)),
        texts(toml_line().boxed()).prop_map(|t| ("toml", t)),
        texts(rust_line().boxed()).prop_map(|t| ("no-such-language", t)),
        long.prop_map(|t| ("rs", t)),
    ]
}

/// The rows of the whole file, highlighted at once, as the views rendered it.
fn whole(lines: &[String], lang: &str, width: usize) -> Rendered {
    code::render(lines, lang, width, &THEMES[0])
}

/// The rows of the blocks of `k` before the first block that is not current, with the highlight
/// that the runtime made of the whole file into the cache of the view, styled as the views style
/// them (DOC-3).
fn styled(k: &Kept) -> Vec<Line<'static>> {
    decor::painted(k, &filled(k))
        .iter()
        .map(|row| row.line(&THEMES[0]))
        .collect()
}

/// A file of `n` lines of rust in functions with comments and strings.
fn long_rust(n: usize) -> Vec<String> {
    let function = |i: usize| {
        [
            format!("/// The function {i}."),
            format!("fn f{i}() -> &'static str {{"),
            "    let s = \"a /* string\"; // a note".to_string(),
            "    s".to_string(),
            "}".to_string(),
        ]
    };
    (0..n.div_ceil(5)).flat_map(function).take(n).collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-3, DOC-8, DOC-16: after each edit of a code file, with a limit of rows or none, the lines
    // that the model keeps are the rows of the whole file up to the first block that is not
    // current, and with the highlight of the cache of the view they have the colors of the whole
    // file; with no limit, all of them.
    #[test]
    fn the_lines_of_code_render_as_the_whole_file((lang, texts) in file(), width in 12usize..60, limits in prop::collection::vec(prop::option::weighted(0.4, 0usize..30), 5)) {
        let mut k = Kept::code(lang);
        for (lines, limit) in texts.iter().zip(limits) {
            k.update(&src(lines), width, limit);
            let all = whole(lines, lang, width);
            let current = k.stale().unwrap_or(all.lines.len());
            prop_assert_eq!(&styled(&k)[..], &all.lines[..current], "the rows and their colors");
            let text: Vec<String> = all.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
            prop_assert_eq!(&k.text()[..current], &text[..current]);
            prop_assert_eq!(&k.starts()[..current], &all.starts[..current]);
            prop_assert_eq!(k.rows().len(), lines.len(), "a row for each line");
        }
        let lines = texts.last().expect("a text");
        k.update(&src(lines), width, None);
        prop_assert_eq!(styled(&k), whole(lines, lang, width).lines, "with no limit, all rows");
        prop_assert_eq!(k.rows(), whole(lines, lang, width).rows);
    }
}

// DOC-3, DOC-15, DOC-16, ASYNC-4: a key in a rust file of 10,000 lines renders its line, and no
// other, and highlights no line: the model keeps no highlight.
#[test]
fn a_key_in_a_long_rust_file_renders_only_its_line() {
    let mut lines = long_rust(10_000);
    let mut k = Kept::code("rs");
    k.update(&src(&lines), 80, Some(100));
    let (renders, parsed) = (k.renders(), highlight::parsed());
    assert!(
        renders <= 110,
        "the lines of the screen and the margin: {renders}"
    );
    lines[52].insert(4, 'x');
    k.update(&src(&lines), 80, Some(100));
    assert_eq!(k.renders() - renders, 1, "the changed line only");
    assert_eq!(highlight::parsed(), parsed, "the model highlights no line");
    let all = whole(&lines[..100], "rs", 80);
    assert_eq!(
        styled(&k)[..90],
        all.lines[..90],
        "the colors of the whole file"
    );
}

// DOC-3, DOC-10, DOC-16, DOC-18: a `/*` opened on a line of a long rust file renders only that
// line, since no state of the highlight goes on into the lines after it, which the cache of the
// view then has in the colors of the comment; closed again, it renders that line only.
#[test]
fn a_comment_opened_and_closed_renders_no_line_of_the_tail() {
    let mut lines = long_rust(10_000);
    let mut k = Kept::code("rs");
    k.update(&src(&lines), 80, None);
    let before = k.text();
    let renders = k.renders();
    lines.insert(5, "/*".to_string());
    k.update(&src(&lines), 80, Some(100));
    assert_eq!(k.renders() - renders, 1, "the opened line only");
    assert_eq!(k.stale(), None, "the tail is current");
    let comment = &styled(&k)[50];
    assert!(
        comment
            .spans
            .iter()
            .all(|s| s.style.fg == Some(THEMES[0].dim)),
        "the lines after it are in the comment: {comment:?}"
    );
    let renders = k.renders();
    lines[5] = "/* */".to_string();
    k.update(&src(&lines), 80, Some(100));
    assert_eq!(k.renders() - renders, 1, "the closed line only");
    assert_eq!(k.text()[..5], before[..5]);
    assert_eq!(k.text()[6..], before[5..], "the rows of before");
}

// DOC-8, DOC-9, ASYNC-4 (D16-8, R2C-11): the open of a code file renders the lines of its window
// and highlights no line; a jump to the end renders only its window, with the rows of the whole
// file.
#[test]
fn an_open_of_code_renders_only_its_window() {
    let file: String = (0..600)
        .map(|i| {
            if i == 5 {
                "/* a comment that goes on\n".to_string()
            } else {
                format!("let x{i} = {i};\n")
            }
        })
        .collect();
    let parsed = highlight::parsed();
    let mut k = Kept::code("rs");
    k.open(&plain(&file), 40, 0, (50, 60));
    assert!(
        k.renders() <= 60,
        "the lines of the window: {}",
        k.renders()
    );
    assert_eq!(highlight::parsed(), parsed, "the open highlights no line");
    let base = k.renders();
    k.extend(550..650);
    assert!(
        k.renders() - base <= 60,
        "a jump renders its window: {}",
        k.renders() - base
    );
    let mut whole = Kept::code("rs");
    whole.update(&plain(&file), 40, None);
    for i in k.blocks_in(550..600) {
        let v = k.view(i).expect("a view");
        let w = whole.view(i).expect("a view");
        assert_eq!(
            (v.text, v.state),
            (w.text, BlockState::Current),
            "the line {}",
            v.line
        );
    }
}

// BUDGET-1, DOC-3: the runs of code of a window at the end of a long note come from an index of
// the fences, not from a look at each line above the window: the work does not grow with the
// length of the note.
#[test]
fn the_fences_of_a_window_need_no_look_at_the_lines_above_it() {
    let looks = |n: usize| {
        let mut lines: Vec<String> = (0..n)
            .flat_map(|i| [format!("paragraph {i} of the note"), String::new()])
            .collect();
        lines.extend(["```rust", "let x = 1;", "```", "the end"].map(str::to_string));
        let mut k = Kept::new(false);
        k.update(&src(&lines), 40, None);
        let rows = k.totals().0;
        let before = super::code::fence_looks();
        let runs = k.code_runs(rows - 4..rows);
        assert_eq!(
            runs.iter().map(|r| r.lang.as_str()).collect::<Vec<_>>(),
            ["rust"],
            "the fence of the window"
        );
        super::code::fence_looks() - before
    };
    let (short, long) = (looks(1_000), looks(10_000));
    assert!(short <= 20, "the lines of the window: {short}");
    assert_eq!(short, long, "the same work in a note ten times as long");
}
