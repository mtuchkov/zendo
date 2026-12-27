//! AGENTS.md, Code: a source file has at most 300 lines of code, a function at most 70, and unit
//! tests live in `*_tests.rs` files beside the code. A line of code is counted as clippy
//! `too_many_lines` counts it (ADR 0040, Decision bullet 1).

use std::path::{Path, PathBuf};
use std::{fs, iter};
use syn::visit;
use syn::visit::Visit;

const FILE_LINES: usize = 300;
const FN_LINES: usize = 70;

/// The Rust files of `dir`, a folder by its path from the root of the repository, by their paths
/// from the root; no unit tests.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(zendo_checks::at(dir)).unwrap().flatten() {
        let p = dir.join(e.file_name());
        if zendo_checks::at(&p).is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs")
            && !p.to_string_lossy().ends_with("_tests.rs")
        {
            out.push(p);
        }
    }
}

/// The lines of code of `text`, as clippy `too_many_lines` counts them: a line counts when it has
/// code outside comments; a `/*`, also in a string, opens a comment up to `*/`.
fn lines_of_code(text: &str) -> usize {
    let mut in_comment = false;
    text.lines()
        .filter(|line| has_code(line, &mut in_comment))
        .count()
}

/// Whether `line` has code outside comments; `in_comment` carries a `/*` comment to the next line.
fn has_code(mut line: &str, in_comment: &mut bool) -> bool {
    let mut code = false;
    loop {
        line = line.trim_start();
        if line.is_empty() {
            return code;
        }
        if *in_comment {
            let Some(end) = line.find("*/") else {
                return code;
            };
            line = &line[end + 2..];
            *in_comment = false;
            continue;
        }
        let block = line.find("/*").unwrap_or(line.len());
        let single = line.find("//").unwrap_or(line.len());
        code |= block > 0 && single > 0;
        if block >= single {
            return code;
        }
        line = &line[block + 2..];
        *in_comment = true;
    }
}

/// The text of `block` from the lines of its file: between its braces, or with them when `braces`
/// says so.
fn body(lines: &[&str], block: &syn::Block, braces: bool) -> String {
    let (open, close) = (
        block.brace_token.span.open().start(),
        block.brace_token.span.close().start(),
    );
    let (from, to) = if braces {
        (open.column, close.column + 1)
    } else {
        (open.column + 1, close.column)
    };
    let chars = |line: usize| lines[line - 1].chars();
    if open.line == close.line {
        return chars(open.line).skip(from).take(to - from).collect();
    }
    let first: String = chars(open.line).skip(from).collect();
    let last: String = chars(close.line).take(to).collect();
    let middle = lines[open.line..close.line - 1]
        .iter()
        .map(|line| (*line).to_string());
    iter::once(first)
        .chain(middle)
        .chain(iter::once(last))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The functions of a file, each with the lines of code of its body without its braces, as clippy
/// counts them (plan of issue #189, D2), and its modules with inline tests. clippy reads the body of
/// an `async fn` as a closure, and counts its braces too, unless an attribute such as
/// `#[tokio::main]` or `#[tokio::test]` makes it a function with a block first.
struct Fns<'a> {
    lines: Vec<&'a str>,
    found: Vec<(String, usize)>,
    inline_tests: Vec<String>,
}

impl Fns<'_> {
    fn count(&mut self, attrs: &[syn::Attribute], sig: &syn::Signature, block: &syn::Block) {
        let made_sync = attrs.iter().any(|a| {
            a.path()
                .segments
                .last()
                .is_some_and(|last| last.ident == "main" || last.ident == "test")
        });
        let text = body(&self.lines, block, sig.asyncness.is_some() && !made_sync);
        self.found
            .push((sig.ident.to_string(), lines_of_code(&text)));
    }
}

impl<'ast> Visit<'ast> for Fns<'_> {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.count(&f.attrs, &f.sig, &f.block);
        visit::visit_item_fn(self, f);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.count(&f.attrs, &f.sig, &f.block);
        visit::visit_impl_item_fn(self, f);
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if let Some(block) = &f.default {
            self.count(&f.attrs, &f.sig, block);
        }
        visit::visit_trait_item_fn(self, f);
    }
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        let test = m
            .attrs
            .iter()
            .any(|a| a.path().is_ident("cfg") && quote_of(a).contains("test"));
        if test && m.content.is_some() {
            self.inline_tests.push(m.ident.to_string());
        }
        visit::visit_item_mod(self, m);
    }
}

fn quote_of(a: &syn::Attribute) -> String {
    match &a.meta {
        syn::Meta::List(l) => l.tokens.to_string(),
        _ => String::new(),
    }
}

/// The functions of the source `text` and the modules with inline tests.
fn functions(text: &str) -> syn::Result<Fns<'_>> {
    let ast = syn::parse_file(text)?;
    let mut fns = Fns {
        lines: text.lines().collect(),
        found: Vec::new(),
        inline_tests: Vec::new(),
    };
    fns.visit_file(&ast);
    Ok(fns)
}

/// The functions of the source `text`, each with the lines of code of its body.
fn function_lines(text: &str) -> Vec<(String, usize)> {
    functions(text).unwrap().found
}

/// What a file of `src` breaks: its size, a long function, inline tests.
fn problems(rel: &str, text: &str) -> Vec<String> {
    let n = lines_of_code(text);
    let size = (n > FILE_LINES).then(|| format!("{rel}: {n} lines of code"));
    let fns = functions(text).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let long = fns
        .found
        .into_iter()
        .filter(|(_, n)| *n > FN_LINES)
        .map(|(name, n)| format!("{rel}: fn {name} has {n} lines of code"));
    let inline = fns
        .inline_tests
        .into_iter()
        .map(|name| format!("{rel}: mod {name} has its tests inline"));
    size.into_iter().chain(long).chain(inline).collect()
}

#[test]
fn code_files_and_functions_stay_small() {
    // `src` of each crate of the workspace: the root package and each crate of `crates/`.
    let mut files = Vec::new();
    zendo_checks::folders("src")
        .iter()
        .for_each(|folder| sources(folder, &mut files));
    files.sort();
    let bad: Vec<String> = files
        .iter()
        .flat_map(|p| {
            problems(
                &p.display().to_string(),
                &fs::read_to_string(zendo_checks::at(p)).unwrap(),
            )
        })
        .collect();
    assert!(
        bad.is_empty(),
        "files over {FILE_LINES} lines of code, functions over {FN_LINES} lines of code, inline tests:\n{}",
        bad.join("\n")
    );
}

// ADR 0040, Decision bullet 1: a line of code is a line with code outside comments, as clippy
// `too_many_lines` counts it; a `/*`, also in a string, opens a comment up to `*/`. Blank lines and
// comment lines do not count.
#[test]
fn a_text_counts_its_lines_of_code() {
    let text = "use std::fs;\n\n// a comment\n/// a doc comment\nfn f() {\n    let x = 1; // after code\n    /* a block\n       on two lines */\n    /* closed */ let y = 2;\n\n    let s = \"/*\";\n    still in the comment */\n}\n";
    assert_eq!(
        lines_of_code(text),
        6,
        "use, fn, let x, let y, let s and the last brace: no comment line and no blank line"
    );
}

// ADR 0040, plan of issue #189, D2: a function counts the lines of code of its body without its
// braces, as clippy: a signature that rustfmt wraps onto several lines does not count.
#[test]
fn a_function_counts_its_body_without_the_signature() {
    let text = "fn wrapped(\n    first: &str,\n    second: &str,\n) -> usize {\n    // why\n    let n = first.len();\n\n    n + second.len()\n}\n";
    assert_eq!(function_lines(text), [("wrapped".to_string(), 2)]);
    // clippy reads the body of an `async fn` as a closure, with its braces.
    let text = "async fn later(\n    first: &str,\n) -> usize {\n    first.len()\n}\n";
    assert_eq!(function_lines(text), [("later".to_string(), 3)]);
    // `#[tokio::main]` makes it a function with a block before clippy reads it.
    let text = "#[tokio::main]\nasync fn main() {\n    run().await\n}\n";
    assert_eq!(function_lines(text), [("main".to_string(), 1)]);
    // A default method of a trait counts; a method with no body does not.
    let text = "trait Shape {\n    fn area(&self) -> f64;\n    fn twice(&self) -> f64 {\n        // why\n        self.area() * 2.0\n    }\n}\n";
    assert_eq!(function_lines(text), [("twice".to_string(), 1)]);
}
