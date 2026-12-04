//! The lines of a code file that the model keeps, each with the state of the highlight at its
//! start (DOC-8, DOC-15, DOC-16): they render as the whole file, and an edit renders again only
//! the lines whose text or state at their start changed.
use super::*;
use crate::core::ui::theme::THEMES;
use proptest::prelude::*;
use ratatui::text::Line;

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
    prop::sample::select(vec!["def f(x):", "    return x + 1", "\"\"\"a doc", "that ends\"\"\"", "# a comment", "", "s = 'text'", "class A:", "    '''single", "    end'''", "x = [1,", "     2]"]).prop_map(str::to_string)
}

/// The lines of toml, a language that is off in the fences of a note and on in a code file (D20-5).
fn toml_line() -> impl Strategy<Value = String> {
    prop::sample::select(vec!["[section]", "key = \"value\"", "# a comment", "list = [1, 2,", "  3]", "", "text = \"\"\"a long", "string\"\"\""]).prop_map(str::to_string)
}

/// A file: rust, python, toml, a language that zendo does not know, or rust of one long line.
fn file() -> impl Strategy<Value = (&'static str, Vec<Vec<String>>)> {
    let texts = |line: BoxedStrategy<String>| prop::collection::vec(prop::collection::vec(line, 0..40), 1..5);
    let long = (1usize..400).prop_map(|n| vec![vec!["let s = \"x\"; /* y */ ".repeat(n / 20 + 1)[..n].to_string()]]);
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
    crate::text::code::render(lines, lang, width, &THEMES[0])
}

/// The rows of the blocks of `k` before the first block that is not current, each styled from the
/// state at its start, as the views style them.
fn styled(k: &Kept, width: usize) -> Vec<Line<'static>> {
    (0..k.block_count()).map_while(|i| k.view(i).filter(|v| v.state == BlockState::Current)).flat_map(|v| render_block(v.src, width, &THEMES[0], v.at.clone(), None).0.lines).collect()
}

/// A file of `n` lines of rust in functions with comments and strings.
fn long_rust(n: usize) -> Vec<String> {
    let function = |i: usize| [format!("/// The function {i}."), format!("fn f{i}() -> &'static str {{"), "    let s = \"a /* string\"; // a note".to_string(), "    s".to_string(), "}".to_string()];
    (0..n.div_ceil(5)).flat_map(function).take(n).collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-8, DOC-16: after each edit of a code file, with a limit of rows or none, the lines that
    // the model keeps are the rows of the whole file up to the first block that is not current,
    // and styled from the state at their start they have the colors of the whole file; with no
    // limit, all of them.
    #[test]
    fn the_lines_of_code_render_as_the_whole_file((lang, texts) in file(), width in 12usize..60, limits in prop::collection::vec(prop::option::weighted(0.4, 0usize..30), 5)) {
        let mut k = Kept::code(lang);
        for (lines, limit) in texts.iter().zip(limits) {
            k.update(&src(lines), width, limit);
            let all = whole(lines, lang, width);
            let current = k.stale().unwrap_or(all.lines.len());
            prop_assert_eq!(&styled(&k, width)[..], &all.lines[..current], "the rows and their colors");
            let text: Vec<String> = all.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
            prop_assert_eq!(&k.text()[..current], &text[..current]);
            prop_assert_eq!(&k.starts()[..current], &all.starts[..current]);
            prop_assert_eq!(k.rows().len(), lines.len(), "a row for each line");
        }
        let lines = texts.last().expect("a text");
        k.update(&src(lines), width, None);
        prop_assert_eq!(styled(&k, width), whole(lines, lang, width).lines, "with no limit, all rows");
        prop_assert_eq!(k.rows(), whole(lines, lang, width).rows);
    }
}

// DOC-15, DOC-16: a key in a rust file of 10,000 lines renders its line, and no other: the line
// after it starts in the same state of the highlight.
#[test]
fn a_key_in_a_long_rust_file_renders_only_its_line() {
    let mut lines = long_rust(10_000);
    let mut k = Kept::code("rs");
    k.update(&src(&lines), 80, Some(100));
    let (renders, parsed) = (k.renders(), crate::text::highlight::parsed());
    assert!(renders <= 110, "the lines of the screen and the margin: {renders}");
    lines[52].insert(4, 'x');
    k.update(&src(&lines), 80, Some(100));
    assert_eq!(k.renders() - renders, 1, "the changed line only");
    assert!(crate::text::highlight::parsed() - parsed <= 1, "the highlight parses that line at most");
    let all = whole(&lines[..100], "rs", 80);
    assert_eq!(styled(&k, 80)[..90], all.lines[..90], "the colors of the whole file");
}

// DOC-10, DOC-17, DOC-18, DOC-26: a `/*` opened on a line of a long rust file renders the lines
// after it up to the limit, and no line past it; closed again, it renders no line of the tail:
// the lines after it find their blocks of before, and the tail is current again.
#[test]
fn a_comment_opened_and_closed_renders_no_line_of_the_tail() {
    let mut lines = long_rust(10_000);
    let mut k = Kept::code("rs");
    k.update(&src(&lines), 80, None);
    let before = k.text();
    let renders = k.renders();
    lines.insert(5, "/*".to_string());
    k.update(&src(&lines), 80, Some(100));
    let opened = k.renders() - renders;
    assert!((90..=110).contains(&opened), "the lines up to the limit: {opened}");
    assert!(k.stale().is_some(), "the tail is not current");
    let comment = render_block(k.view(50).expect("a line").src, 80, &THEMES[0], k.view(50).expect("a line").at.clone(), None).0;
    assert!(comment.lines[0].spans.iter().all(|s| s.style.fg == Some(THEMES[0].dim)), "the lines after it are in the comment: {:?}", comment.lines[0]);
    let renders = k.renders();
    let parsed = crate::text::highlight::parsed();
    lines[5] = "/* */".to_string();
    k.update(&src(&lines), 80, Some(100));
    assert!(k.renders() - renders <= 1, "the closed line at most: {}", k.renders() - renders);
    assert!(crate::text::highlight::parsed() - parsed <= 1, "no line of the tail is parsed");
    assert_eq!(k.stale(), None, "the tail is current again");
    assert_eq!(k.text()[..5], before[..5]);
    assert_eq!(k.text()[6..], before[5..], "the rows of before");
}


// DOC-8, DOC-9 (D16-8): the open of a code file renders the lines of its window, and gives each
// other line the state of the highlight at its start, so that a jump to the end renders only its
// window, in the colors of the whole file.
#[test]
fn an_open_of_code_gives_each_line_its_state() {
    let file: String = (0..600).map(|i| if i == 5 { "/* a comment that goes on\n".to_string() } else { format!("let x{i} = {i};\n") }).collect();
    let mut k = Kept::code("rs");
    k.open(&plain(&file), 40, 0, (50, 60));
    assert!(k.renders() <= 60, "the lines of the window: {}", k.renders());
    let base = k.renders();
    k.extend(550..650);
    assert!(k.renders() - base <= 60, "a jump renders its window: {}", k.renders() - base);
    let mut whole = Kept::code("rs");
    whole.update(&plain(&file), 40, None);
    for i in k.blocks_in(550..600) {
        let v = k.view(i).expect("a view");
        let w = whole.view(i).expect("a view");
        assert_eq!((v.at, v.text, v.state), (w.at, w.text, BlockState::Current), "the line {}", v.line);
    }
}
