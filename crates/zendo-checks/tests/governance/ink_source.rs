//! MODEL-7: the layout of the transcript and of markdown reads no theme. The files of the layout
//! name no type that holds a color, and in a file that also holds the styled form of a render,
//! only the styled functions name one: a new theme styles the same rows and wraps nothing again.

use crate::exceptions;
use crate::exceptions::LISTS;
use std::fs;
use std::path::Path;
use syn::spanned;
use syn::visit::Visit;

/// The names that bring a color of a theme into code: the theme and its module, the types of
/// ratatui that hold a style, and `Stylize`, whose methods (`.red()`, `.bold()` of a `Line`) color
/// text with no other of these names. The methods of an `Ink` have the same names as some of
/// `Stylize`, so the check names the trait, which no such call can go without.
const COLORS: [&str; 10] = [
    "Theme", "THEMES", "theme", "Style", "Color", "Modifier", "Span", "Line", "Stylize", "ratatui",
];

/// The folders of the layout: each file in them that is no test is a file of the layout, but for
/// the styled form of markdown and the files of `mixed_layouts`.
const LAYOUT_DIRS: [&str; 2] = [
    "crates/zendo-base/src/text/markdown",
    "src/core/agent/conversation/transcript",
];

/// The other files of the layout: the rows with no theme, the rows after the items of the thread
/// of the chat, which the root lays from the state of the app, the rows of a file of code, and the
/// parts of a line with chips. The styled form of each of the last two is its child `themed`.
const LAYOUT_FILES: [&str; 4] = [
    "crates/zendo-base/src/text/ink.rs",
    "src/core/app/after.rs",
    "crates/zendo-base/src/text/code.rs",
    "src/core/ui/thread_chips.rs",
];

/// The files of the layout of the transcript in `src/core/agent/conversation/transcript` start with this name;
/// the other files there hold the model of the threads.
const TRANSCRIPT_LAYOUT: &str = "lay";

/// The styled form of markdown: the wrappers that give the rows of the layout a theme.
const STYLED: &str = "crates/zendo-base/src/text/markdown/themed.rs";

/// The files that hold a layout and its styled form, the table `mixed_layouts` of
/// `tests/lists-baseline.toml`, and their styled functions: each other function and item of the
/// file names no color.
fn mixed() -> Vec<(String, Vec<String>)> {
    let entries = exceptions::list(LISTS, "mixed_layouts");
    entries
        .iter()
        .map(|e| (e.name.clone(), e.strings("functions")))
        .collect()
}

/// The names of colors in the code of `text`: no comment counts, and neither does the slot of a
/// theme for lines, `Hue::Line`, nor that variant of `Hue`.
fn colors(text: &str) -> Vec<String> {
    let code = text
        .lines()
        .map(|line| line.split("//").next().unwrap_or_default())
        .filter(|line| line.trim() != "Line,")
        .map(|line| line.replace("Hue::Line", "Hue::"));
    let words: Vec<String> = code
        .flat_map(|line| {
            line.split(|c: char| !c.is_alphanumeric() && c != '_')
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect();
    words
        .into_iter()
        .filter(|word| COLORS.contains(&word.as_str()))
        .collect()
}

/// The files of the layout.
fn layout() -> Vec<String> {
    let in_dir = |dir: &str| {
        let files = fs::read_dir(zendo_checks::at(dir))
            .unwrap()
            .map(|e| Path::new(dir).join(e.unwrap().file_name()))
            .map(|path| path.to_string_lossy().replace('\\', "/"));
        files
            .filter(|f| f.ends_with(".rs") && !f.ends_with("_tests.rs"))
            .collect::<Vec<_>>()
    };
    let transcript = |f: &String| {
        !f.starts_with("src/core/agent/conversation/transcript/")
            || f.starts_with(&format!(
                "src/core/agent/conversation/transcript/{TRANSCRIPT_LAYOUT}"
            ))
    };
    let found = LAYOUT_DIRS
        .iter()
        .flat_map(|dir| in_dir(dir))
        .filter(transcript);
    let mut files: Vec<String> = found
        .chain(LAYOUT_FILES.map(str::to_string))
        .filter(|f| f != STYLED && !mixed().iter().any(|m| m.0 == *f))
        .collect();
    files.sort();
    files
}

/// The lines of the styled functions of a file and of its `use` items: the lines that may name a
/// color.
#[derive(Default)]
struct Styled {
    names: Vec<String>,
    found: Vec<String>,
    lines: Vec<(usize, usize)>,
}

impl Styled {
    fn add(&mut self, name: &syn::Ident, item: &impl spanned::Spanned) {
        if let Some(name) = self.names.iter().find(|n| name == *n) {
            self.found.push(name.to_string());
            self.lines
                .push((item.span().start().line, item.span().end().line));
        }
    }
}

impl<'ast> Visit<'ast> for Styled {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.add(&f.sig.ident, f);
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.add(&f.sig.ident, f);
    }

    fn visit_item_use(&mut self, u: &'ast syn::ItemUse) {
        use syn::spanned::Spanned;
        self.lines
            .push((u.span().start().line, u.span().end().line));
    }
}

/// The names of colors in `text` outside the functions `styled` and the `use` items.
fn colors_outside(file: &str, text: &str, styled: &[&str]) -> Vec<String> {
    let mut seen = Styled {
        names: styled.iter().map(|s| (*s).to_string()).collect(),
        ..Styled::default()
    };
    seen.visit_file(&syn::parse_file(text).unwrap());
    let missing: Vec<&&str> = styled
        .iter()
        .filter(|n| !seen.found.iter().any(|f| f == *n))
        .collect();
    assert!(missing.is_empty(), "{file}: no function {missing:?}");
    let outside = |i: &usize| !seen.lines.iter().any(|(a, b)| (*a..=*b).contains(&(i + 1)));
    let rest: Vec<&str> = text
        .lines()
        .enumerate()
        .filter(|(i, _)| outside(i))
        .map(|(_, line)| line)
        .collect();
    colors(&rest.join("\n"))
}

// MODEL-7: a file of the layout names no theme, no style and no color. A new file in a folder of
// the layout is a file of the layout.
#[test]
fn the_files_of_the_layout_name_no_theme() {
    let files = layout();
    for known in [
        "crates/zendo-base/src/text/markdown/kept_render.rs",
        "crates/zendo-base/src/text/markdown/mod.rs",
        "src/core/agent/conversation/transcript/lay_chips.rs",
        "src/core/agent/conversation/transcript/lay_after.rs",
        "src/core/app/after.rs",
        "crates/zendo-base/src/text/ink.rs",
        "crates/zendo-base/src/text/code.rs",
        "src/core/ui/thread_chips.rs",
    ] {
        assert!(
            files.iter().any(|f| f == known),
            "{known} is a file of the layout: {files:?}"
        );
    }
    assert!(
        !files.iter().any(|f| f.ends_with("_tests.rs")
            || f == STYLED
            || f == "src/core/agent/conversation/transcript/thread.rs"),
        "{files:?}"
    );
    let found: Vec<String> = files
        .iter()
        .map(|file| {
            (
                file,
                colors(&fs::read_to_string(zendo_checks::at(Path::new(file))).unwrap()),
            )
        })
        .filter(|(_, names)| !names.is_empty())
        .map(|(file, names)| format!("{file}: {names:?}"))
        .collect();
    assert!(found.is_empty(), "the layout reads no theme: {found:#?}");
}

// MODEL-7: in a file that holds a layout and its styled form, only the styled functions and the
// `use` items name a theme, a style or a color: a new function is a function of the layout.
#[test]
fn the_functions_of_the_layout_name_no_theme() {
    for (file, styled) in mixed() {
        let styled: Vec<&str> = styled.iter().map(String::as_str).collect();
        let found = colors_outside(
            &file,
            &fs::read_to_string(zendo_checks::at(Path::new(&file))).unwrap(),
            &styled,
        );
        assert!(
            found.is_empty(),
            "{file}: only {styled:?} read a theme: {found:?}"
        );
    }
}

// MODEL-7: the check sees a theme in a function of the layout, a color of `Stylize` and the slot
// `Hue::Line` for what they are.
#[test]
fn the_check_sees_a_theme_in_each_form() {
    assert_eq!(
        colors("fn f() -> Line<'static> { use ratatui::style::Stylize; Line::raw(\"x\").red() }"),
        ["Line", "ratatui", "Stylize", "Line"]
    );
    assert_eq!(
        colors("let k = &crate::core::shared::theme::THEMES[0];"),
        ["theme", "THEMES"]
    );
    assert!(
        colors("    Line,\nlet i = Ink::of(Hue::Line).bold(); // a Theme\n/// a Style").is_empty()
    );
    let text = "use crate::core::shared::theme::Theme;\nfn render(t: &Theme) {}\nfn rows() {}\nfn new(t: &Theme) {}\n";
    assert_eq!(colors_outside("a.rs", text, &["render"]), ["Theme"]);
}
