//! MODEL-7: the layout of the transcript and of markdown reads no theme. The files of the layout
//! name no type that holds a color, and in a file that also holds the styled form of a render,
//! the functions of the layout name none: a new theme styles the same rows and wraps nothing again.

use std::path::Path;
use syn::visit::Visit;

/// The names that bring a color of a theme into code.
const COLORS: [&str; 6] = ["Theme", "THEMES", "Style", "Color", "Modifier", "Span"];

/// The files of the layout: the rows with no theme, the layout of markdown, and the layout of the
/// items of a chat thread.
const LAYOUT: [&str; 14] = [
    "src/text/ink.rs",
    "src/text/markdown/mod.rs",
    "src/text/markdown/blocks.rs",
    "src/text/markdown/code.rs",
    "src/text/markdown/fence.rs",
    "src/text/markdown/inline.rs",
    "src/text/markdown/split.rs",
    "src/text/markdown/starts.rs",
    "src/text/markdown/table.rs",
    "src/text/markdown/wrap.rs",
    "src/core/transcript/lay.rs",
    "src/core/transcript/lay_chips.rs",
    "src/core/transcript/lay_questions.rs",
    "src/core/transcript/lay_steps.rs",
];

/// The functions of the layout in the files that also hold a styled form.
const LAYOUT_FNS: [(&str, &[&str]); 2] = [
    ("src/core/ui/thread_chips.rs", &["with_labels"]),
    ("src/text/code.rs", &["inked", "rows", "kinds_of", "spans"]),
];

/// The names of colors in the code lines of `text`: no comment line counts.
fn colors(text: &str) -> Vec<String> {
    let code = text.lines().filter(|line| !line.trim_start().starts_with("//"));
    let words = code.flat_map(|line| line.split(|c: char| !c.is_alphanumeric() && c != '_'));
    words.filter(|word| COLORS.contains(word)).map(str::to_string).collect()
}

/// The lines of each function of a file, by its name.
#[derive(Default)]
struct Fns(Vec<(String, usize, usize)>);

impl Fns {
    fn add(&mut self, sig: &syn::Signature, block: &syn::Block) {
        use syn::spanned::Spanned;
        self.0.push((sig.ident.to_string(), sig.span().start().line, block.span().end().line));
    }
}

impl<'ast> Visit<'ast> for Fns {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.add(&f.sig, &f.block);
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.add(&f.sig, &f.block);
    }
}

// MODEL-7: a file of the layout names no theme, no style and no color.
#[test]
fn the_files_of_the_layout_name_no_theme() {
    let found: Vec<String> = LAYOUT.iter().map(|file| (file, colors(&std::fs::read_to_string(Path::new(file)).unwrap()))).filter(|(_, names)| !names.is_empty()).map(|(file, names)| format!("{file}: {names:?}")).collect();
    assert!(found.is_empty(), "the layout reads no theme: {found:#?}");
}

// MODEL-7: beside the styled form of a render, each function of the layout names no theme, no
// style and no color.
#[test]
fn the_functions_of_the_layout_name_no_theme() {
    for (file, names) in LAYOUT_FNS {
        let text = std::fs::read_to_string(Path::new(file)).unwrap();
        let mut fns = Fns::default();
        fns.visit_file(&syn::parse_file(&text).unwrap());
        let lines: Vec<&str> = text.lines().collect();
        for name in names {
            let (_, start, end) = fns.0.iter().find(|f| f.0 == *name).unwrap_or_else(|| panic!("{file}: no function {name}"));
            let found = colors(&lines[start - 1..*end].join("\n"));
            assert!(found.is_empty(), "{file}: fn {name} reads no theme: {found:?}");
        }
    }
}
