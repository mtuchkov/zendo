//! The code that base and the core would take from outside their `src` (CORE-1, ADR 0049): the
//! checks of the source, as the check of the doc tests, read only the Rust files of `src`. So no
//! file of either crate pastes the tokens of a file with `include!`: also renamed in a `use`, as a
//! raw identifier, written in a `macro_rules!` or named by a metavariable of a macro. No `#[path]`
//! names a file outside the `src` of its crate or a file that is not `.rs`. `include_str!` and
//! `include_bytes!` stay: they carry data, no tokens.

use super::macro_tokens::{carrying, each_rule, fragments, is_bang, is_macro_rules};
use super::macro_tokens::{metavariable_end, unraw};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// A form of the tokens of a file that can take code from outside `src`.
enum Taken {
    /// `include!`.
    Include,
    /// `include` in a `use`, which can rename it.
    UseInclude,
    /// `include` in a `macro_rules!`, in any place: a call can pass the `!` after it.
    InMacro,
    /// A macro named by a metavariable, `$i!` of any fragment or `$i $b` with `$b:tt`, which a
    /// call can make `include!`.
    ByMetavariable,
    /// The path of an attribute `path = "…"`.
    Path(String),
}

/// The forms of `text`, the file `file` of the folder `src`, that take code from outside `src`:
/// each `include!`, also renamed in a `use` or named by a metavariable, and each `#[path = …]`
/// that names a file outside `src` or a file that is not `.rs`, also in a `cfg_attr`; each with
/// its line, from 1.
fn outside_src(src: &Path, file: &Path, text: &str) -> Vec<(usize, String)> {
    let Ok(tokens) = text.parse::<TokenStream>() else {
        return vec![(1, "a text that is no Rust tokens".to_string())];
    };
    let mut found = Vec::new();
    let folder = file.parent().unwrap_or(Path::new(""));
    in_tokens(tokens, &mut |line, taken| {
        let form = match taken {
            Taken::Include => "`include!`".to_string(),
            Taken::UseInclude => "`include` in a `use`".to_string(),
            Taken::InMacro => "`include` in a `macro_rules!`".to_string(),
            Taken::ByMetavariable => "a macro named by a metavariable".to_string(),
            Taken::Path(path) if !inside(src, &folder.join(&path)) => {
                format!("`#[path = {path:?}]`")
            }
            Taken::Path(path) if !path.ends_with(".rs") => {
                format!("`#[path = {path:?}]`, not a `.rs` file")
            }
            Taken::Path(_) => return,
        };
        found.push((line, form));
    });
    found.sort();
    found.dedup();
    found
}

/// Each `include!` of `tokens`, each `include` in a `use`, each macro named by a metavariable, and
/// each path of an attribute `path = "…"`, with the line of each, also in a group.
fn in_tokens(tokens: TokenStream, each: &mut impl FnMut(usize, Taken)) {
    let list: Vec<TokenTree> = tokens.into_iter().collect();
    for (at, tree) in list.iter().enumerate() {
        if let Some(end) = metavariable_end(&list, at)
            && is_bang(&list, end)
        {
            each(tree.span().start().line, Taken::ByMetavariable);
        }
        match (tree, list.get(at + 1), list.get(at + 2)) {
            (TokenTree::Ident(word), Some(TokenTree::Punct(bang)), _)
                if unraw(word) == "include" && bang.as_char() == '!' =>
            {
                each(word.span().start().line, Taken::Include);
            }
            (TokenTree::Ident(word), _, _) if unraw(word) == "use" => {
                let tree = list[at + 1..].iter().take_while(|t| !is_semicolon(t));
                tree.for_each(|t| includes(t, &mut |line| each(line, Taken::UseInclude)));
            }
            (TokenTree::Punct(hash), Some(TokenTree::Group(group)), _)
                if hash.as_char() == '#' && group.delimiter() == Delimiter::Bracket =>
            {
                paths(group.stream(), &mut |line, path| {
                    each(line, Taken::Path(path))
                });
            }
            (
                TokenTree::Punct(hash),
                Some(TokenTree::Punct(bang)),
                Some(TokenTree::Group(group)),
            ) if hash.as_char() == '#'
                && bang.as_char() == '!'
                && group.delimiter() == Delimiter::Bracket =>
            {
                paths(group.stream(), &mut |line, path| {
                    each(line, Taken::Path(path))
                });
            }
            _ => {}
        }
        if let TokenTree::Group(group) = tree {
            if at >= 3 && is_macro_rules(&list[at - 3..at]) {
                in_macro(group.stream(), each);
            }
            in_tokens(group.stream(), each);
        }
    }
}

/// Each `include` of the body `body` of a `macro_rules!`, in any place, and each `$i $b` of a
/// transcriber where the matcher binds `$b` as a `tt`, which can be the `!` of a call; `$i` of an
/// `expr` names no macro.
fn in_macro(body: TokenStream, each: &mut impl FnMut(usize, Taken)) {
    let trees = body.clone().into_iter();
    trees.for_each(|t| includes(&t, &mut |line| each(line, Taken::InMacro)));
    each_rule(body, |matcher, transcriber| {
        named_by_tt(transcriber, &fragments(matcher), each);
    });
}

/// Each metavariable of `transcriber` that can name a macro (an `ident`, a `tt`, a `path`, or a
/// repetition of one) followed by a `tt` of `bound`, also in a group.
fn named_by_tt(
    transcriber: TokenStream,
    bound: &[(String, String)],
    each: &mut impl FnMut(usize, Taken),
) {
    let list: Vec<TokenTree> = transcriber.into_iter().collect();
    for (at, tree) in list.iter().enumerate() {
        if let Some(end) = carrying(&list, at, bound, &["ident", "tt", "path"])
            && carrying(&list, end, bound, &["tt"]).is_some()
        {
            each(tree.span().start().line, Taken::ByMetavariable);
        }
        if let TokenTree::Group(group) = tree {
            named_by_tt(group.stream(), bound, each);
        }
    }
}

/// Whether `tree` is a `;`.
fn is_semicolon(tree: &TokenTree) -> bool {
    matches!(tree, TokenTree::Punct(p) if p.as_char() == ';')
}

/// The line of each identifier `include` of `tree`, also in a group.
fn includes(tree: &TokenTree, each: &mut impl FnMut(usize)) {
    match tree {
        TokenTree::Ident(word) if unraw(word) == "include" => each(word.span().start().line),
        TokenTree::Group(group) => group.stream().into_iter().for_each(|t| includes(&t, each)),
        _ => {}
    }
}

/// The value of each `path = "…"` of the tokens of an attribute, also in a `cfg_attr`.
fn paths(attribute: TokenStream, each: &mut impl FnMut(usize, String)) {
    let list: Vec<TokenTree> = attribute.into_iter().collect();
    for (at, tree) in list.iter().enumerate() {
        if let (TokenTree::Ident(word), Some(TokenTree::Punct(eq)), Some(TokenTree::Literal(text))) =
            (tree, list.get(at + 1), list.get(at + 2))
            && unraw(word) == "path"
            && eq.as_char() == '='
        {
            let value = syn::parse_str::<syn::LitStr>(&text.to_string());
            each(
                word.span().start().line,
                value.map_or_else(|_| text.to_string(), |v| v.value()),
            );
        }
        if let TokenTree::Group(group) = tree {
            paths(group.stream(), each);
        }
    }
}

/// Whether `path`, relative and without `..` past its start, stays in the folder `src`.
fn inside(src: &Path, path: &Path) -> bool {
    let mut parts: Vec<Component> = Vec::new();
    for part in path.components() {
        match part {
            Component::Normal(_) => parts.push(part),
            Component::CurDir => {}
            Component::ParentDir if parts.pop().is_some() => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    parts.iter().collect::<PathBuf>().starts_with(src)
}

/// The Rust files of `dir`, the unit tests too.
pub(super) fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(zendo_checks::at(dir)).unwrap().flatten() {
        let path = dir.join(entry.file_name());
        if zendo_checks::at(&path).is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

// CORE-1, ADR 0049: no file of base or of the core, its unit tests too, takes code from outside
// its `src`, where the checks of the source do not read it.
#[test]
fn base_and_the_core_take_no_code_from_outside_src() {
    let found: Vec<String> = ["crates/zendo-base/src", "crates/zendo-core/src"]
        .iter()
        .flat_map(|src| {
            let mut sources = Vec::new();
            files(Path::new(src), &mut sources);
            sources.into_iter().flat_map(move |file| {
                let text = fs::read_to_string(zendo_checks::at(&file)).unwrap();
                outside_src(Path::new(src), &file, &text)
                    .into_iter()
                    .map(move |(line, form)| format!("{}:{line}: {form}", file.display()))
            })
        })
        .collect();
    assert!(
        found.is_empty(),
        "base or the core takes code from outside its src, which the checks of the source do not read: paste no file with `include!`, rename it in no `use`, name no macro by a metavariable, and keep each `#[path]` on a `.rs` file in the src of its crate; `include_str!` and `include_bytes!` may carry data (CORE-1, ADR 0049): {found:#?}"
    );
}

// CORE-1, ADR 0049: each `include!`, also by a path, and each `#[path]` out of `src`, also through
// `..`, in a `cfg_attr`, in a module or absolute, is found; so are (the plants E, F and G of the
// critic of R1) `include` in a `use`, which can rename it, a macro named by a metavariable, which
// a call can name `include`, and a `#[path]` to a file that is not `.rs`, which no check reads;
// and (the plants h1 to h4 of the critic of the fixes) each of them with a raw identifier
// (`r#include`, `r#path`), `include` in any place of a `macro_rules!` (`include $b` with `h3!(!)`),
// and `$i $b` with `$b:tt`, which a call can make `include !`. A callback `$cb!(1)` is found too,
// on purpose: a call could name it `include`. `include_str!`, `include_bytes!`, a `#[path]` to a
// `.rs` file in `src`, `include` as a name outside a macro, `$a $o $b` of `expr` fragments, and
// `include!` in a string or a comment are not.
#[test]
fn an_include_or_a_path_out_of_src_is_found() {
    let text = "\
include!(\"outside.rs\");
const S: &str = core::include!(concat!(env!(\"OUT\"), \"/x.rs\"));
#[path = \"../../outside.rs\"]
mod up;
mod inner {
    #[cfg_attr(test, path = \"/abs/x.rs\")]
    mod abs;
}
#[path = r\"../keys/../../x.rs\"]
mod raw;
const K: &str = include_str!(\"../../keymap.toml\");
const B: &[u8] = include_bytes!(\"../../font.bin\");
#[path = \"resolve.rs\"]
mod resolve;
#[path = \"../text/x.rs\"]
mod sibling;
const T: &str = \"include!(x)\";
// include!(\"x.rs\");
fn include() {}
#[doc = \"path = \\\"../../x.rs\\\"\"]
fn documented() {}
use core::include as inc;
inc!(\"../../x.rs\");
macro_rules! f { ($i:ident) => { $i!(\"../../x.rs\"); } }
f!(include);
#[path = \"x.txt\"]
mod g;
pub use std::{fs, include};
macro_rules! h { ($($i:ident)*) => { $($i)* !(\"x.rs\") } }
use crate::shared::find_rules::Rule;
struct Modes { include: Rule }
fn of(m: &Modes) -> bool { m.include.is_empty() && $a != $b }
r#include!(\"../../x.rs\");
use core::r#include as inc2;
#[r#path = \"h4.txt\"]
pub mod h4;
macro_rules! h3 { ($b:tt) => { include $b (\"../../x.rs\"); } }
h3!(!);
macro_rules! h5 { ($i:ident, $b:tt) => { $i $b (\"x.rs\") } }
h5!(include, !);
macro_rules! cb { ($cb:ident) => { $cb!(1) } }
macro_rules! op { ($a:expr, $o:tt, $b:expr) => { $a $o $b } }
macro_rules! first { ($a:expr) => { $a[0] } }
";
    let src = Path::new("crates/zendo-base/src");
    let found = outside_src(src, &src.join("keys/act.rs"), text);
    let want = [
        (1, "`include!`"),
        (2, "`include!`"),
        (3, "`#[path = \"../../outside.rs\"]`"),
        (6, "`#[path = \"/abs/x.rs\"]`"),
        (9, "`#[path = \"../keys/../../x.rs\"]`"),
        (22, "`include` in a `use`"),
        (24, "a macro named by a metavariable"),
        (26, "`#[path = \"x.txt\"]`, not a `.rs` file"),
        (28, "`include` in a `use`"),
        (29, "a macro named by a metavariable"),
        (33, "`include!`"),
        (34, "`include` in a `use`"),
        (35, "`#[path = \"h4.txt\"]`, not a `.rs` file"),
        (37, "`include` in a `macro_rules!`"),
        (39, "a macro named by a metavariable"),
        (41, "a macro named by a metavariable"),
    ];
    assert_eq!(found, want.map(|(line, form)| (line, form.to_string())));
}
