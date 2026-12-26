//! The code that base and the core would take from outside their `src` (CORE-1, ADR 0049): the
//! checks of the source, as the check of the doc tests, read only the Rust files of `src`. So no
//! file of either crate pastes the tokens of a file with `include!`: also as a raw identifier or
//! renamed in a `use`. No `macro_rules!` holds `include`, and no macro call passes it, so no rule
//! gets it; and the structure of each rule denies the ways to write a `!` after a name that it
//! gets. No `#[path]` names a file outside the `src` of its crate or a file that is not `.rs`.
//! `include_str!` and `include_bytes!` stay: they carry data, no tokens.

use super::macro_tokens::unreadable;
use super::macro_tokens::{UNREADABLE, carrying, each_rule, fragments, group, is_bang};
use super::macro_tokens::{is_macro_rules, metavariable_end, nested_rules, repetition, unraw};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The form of a `!` after a metavariable or a repetition of a rule, which can call `include!`.
const BANG_AFTER: &str = "a `!` after a metavariable or a repetition";
/// The form of `include` in the arguments of a macro call, which can pass it to a rule.
const IN_CALL: &str = "`include` in the arguments of a macro";
/// The form of `$i $b (…)` with `$b:tt`, which a call can make `include ! (…)`.
const ARGUMENTS: &str = "a metavariable, a `tt` that can be `!`, then arguments";
/// The form of a repetition that holds a `tt`, which can end with `!`, before arguments.
const REPETITION: &str = "a repetition that holds a `tt`, then arguments";
/// The form of a repetition `$( … )!*`, whose separator is `!`.
const SEPARATOR: &str = "a `!` as the separator of a repetition";
/// The form of a repetition `$(! … )*`, which starts with `!`.
const STARTS: &str = "a `!` that starts a repetition";
/// The form of a macro that a rule defines.
const NESTED: &str = "a `macro_rules!` inside a rule";
/// The words before which a `!` is a negation, not the `!` of a macro call. A raw identifier
/// (`r#match`) is no keyword: before a `!` it names a macro.
const KEYWORDS: [&str; 6] = ["if", "while", "return", "match", "in", "break"];

/// A form of the tokens of a file that can take code from outside `src`.
enum Taken {
    /// `include!`.
    Include,
    /// `include` in a `use`, which can rename it.
    UseInclude,
    /// `include` in a `macro_rules!`, in any place: a call can pass the `!` after it.
    InMacro,
    /// `include` in the arguments of a macro call, which can pass it to a rule.
    InCall,
    /// A form of the structure of a rule that can write `include!` from what the rule gets.
    Shape(&'static str),
    /// The path of an attribute `path = "…"`.
    Path(String),
}

/// The forms of `text`, the file `file` of the folder `src`, that take code from outside `src`:
/// each `include!`, also renamed in a `use` or named by a metavariable, and each `#[path = …]`
/// that names a file outside `src` or a file that is not `.rs`, also in a `cfg_attr`; each with
/// its line, from 1.
pub(super) fn outside_src(src: &Path, file: &Path, text: &str) -> Vec<(usize, String)> {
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
            Taken::InCall => IN_CALL.to_string(),
            Taken::Shape(form) => form.to_string(),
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
            (
                TokenTree::Ident(word),
                Some(TokenTree::Punct(bang)),
                Some(args @ TokenTree::Group(_)),
            ) if bang.as_char() == '!' && !KEYWORDS.contains(&word.to_string().as_str()) => {
                includes(args, &mut |line| each(line, Taken::InCall));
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

/// Each `include` of the body `body` of a `macro_rules!`, in any place, and the forms of the
/// structure of each rule (`shape`), with each `macro_rules!` inside a rule.
fn in_macro(body: TokenStream, each: &mut impl FnMut(usize, Taken)) {
    let trees = body.clone().into_iter();
    trees.for_each(|t| includes(&t, &mut |line| each(line, Taken::InMacro)));
    each_rule(body, |matcher, transcriber| {
        nested_rules(transcriber.clone(), &mut |line| {
            each(line, Taken::Shape(NESTED))
        });
        shape(transcriber, &fragments(matcher), each);
    });
}

/// The forms of `transcriber`, also in a group, that can write a `!` after a name that the rule
/// gets: a `!` after a metavariable or a repetition of any fragment, as the separator of a
/// repetition or at its start; and `$i $b` with `$b:tt`, or a repetition that holds a `tt` (which
/// can end with `$i $b`), before arguments, a group, a `tt` or a repetition, where `$i` can name a
/// macro (an `ident`, a `tt` or a `path`); and a repetition whose separator the check cannot read,
/// which the other rules do not see. An `expr` after the `!` is no arguments (rustc wants `(`, `[`
/// or `{`), so `$a $o $b` of expressions passes.
fn shape(
    transcriber: TokenStream,
    bound: &[(String, String)],
    each: &mut impl FnMut(usize, Taken),
) {
    let list: Vec<TokenTree> = transcriber.into_iter().collect();
    let tt = |at: usize| carrying(&list, at, bound, &["tt"]);
    let before_arguments =
        |end: usize| group(&list, end) || tt(end).is_some() || repetition(&list, end).is_some();
    for (at, tree) in list.iter().enumerate() {
        let line = tree.span().start().line;
        if metavariable_end(&list, at).is_some_and(|end| is_bang(&list, end)) {
            each(line, Taken::Shape(BANG_AFTER));
        }
        if let Some(rep) = repetition(&list, at) {
            let bang = |t: &TokenTree| matches!(t, TokenTree::Punct(p) if p.as_char() == '!');
            if rep.separator.as_ref().is_some_and(bang) {
                each(line, Taken::Shape(SEPARATOR));
            }
            if is_bang(&rep.tokens, 0) {
                each(line, Taken::Shape(STARTS));
            }
        }
        if carrying(&list, at, bound, &["ident", "tt", "path"])
            .and_then(tt)
            .is_some_and(before_arguments)
        {
            each(line, Taken::Shape(ARGUMENTS));
        }
        if repetition(&list, at).is_some() && tt(at).is_some_and(before_arguments) {
            each(line, Taken::Shape(REPETITION));
        }
        if unreadable(&list, at) {
            each(line, Taken::Shape(UNREADABLE));
        }
        if let TokenTree::Group(inner) = tree {
            shape(inner.stream(), bound, each);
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
// critic of R1) `include` in a `use`, which can rename it, a `!` after a metavariable, and
// `include` in the arguments of a call, which together name `include`, and a `#[path]` to a file
// that is not `.rs`, which no check reads; and (the plants h1, h2 and h4 of the critic of the
// fixes) each of them with a raw identifier (`r#include`, `r#path`). `include_str!`,
// `include_bytes!`, a `#[path]` to a `.rs` file in `src`, `include` as a name outside a macro and
// its calls, and `include!` in a string or a comment are not.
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
        (24, BANG_AFTER),
        (25, IN_CALL),
        (26, "`#[path = \"x.txt\"]`, not a `.rs` file"),
        (28, "`include` in a `use`"),
        (29, BANG_AFTER),
        (33, "`include!`"),
        (34, "`include` in a `use`"),
        (35, "`#[path = \"h4.txt\"]`, not a `.rs` file"),
    ];
    assert_eq!(found, want.map(|(line, form)| (line, form.to_string())));
}

// CORE-1, ADR 0049 (the plant h3 of the critic of the fixes, P2 to P4 of the second critic): no
// rule gets `include` and no rule can write a `!` after a name that it gets. `include` in any place
// of a `macro_rules!` is found, and in the arguments of a macro call, also as a field
// (`m.include`). By the structure of a rule: a `!` after a metavariable or a repetition (a callback
// `$cb!(1)` too), as the separator of a repetition or at its start, a `macro_rules!` inside a rule,
// and `$i $b` with `$b:tt`, or a repetition that holds a `tt`, before arguments, which a call
// needs after its `!` (K1 to K3 of the third critic: `$($i $b)? (…)`, `$($i $b);* (…)`,
// `$($i $b)? $g`). A macro with a raw keyword name (`r#match!`) is a call. `struct $n $f`,
// `$a $o $b` of `expr` fragments (rustc wants `(`, `[` or `{` after a `!`), `$a[0]` and
// `if !(…)` are not.
#[test]
fn a_rule_that_can_get_or_write_include_is_found() {
    let text = "\
macro_rules! h3 { ($b:tt) => { include $b (\"../../x.rs\"); } }
h3!(!);
macro_rules! h5 { ($i:ident, $b:tt) => { $i $b (\"x.rs\") } }
h5!(include, !);
macro_rules! cb { ($cb:ident) => { $cb!(1) } }
macro_rules! op { ($a:expr, $o:tt, $b:expr) => { $a $o $b } }
macro_rules! first { ($a:expr) => { $a[0] } }
macro_rules! p2 { ($i:ident $($a:literal)*) => { $i $(! ($a))* ; } }
p2!(include \"../x.rs\");
macro_rules! p3 { ($($i:tt)*) => { $($i)!* ; } }
p3!(include (\"../x.rs\"));
macro_rules! o4 { ($n:ident) => { macro_rules! $n { ($i:ident, $b:tt) => { $i $b (\"x\"); } } } }
macro_rules! st { ($n:ident $f:tt) => { pub struct $n $f } }
assert!(m.include.is_empty());
macro_rules! r#match { ($($i:ident, $b:tt)?) => { $($i $b)? (\"x\"); } }
r#match!(include, !);
macro_rules! r#if { ($($i:ident, $b:tt);*) => { $($i $b);* (\"x\"); } }
r#if!(include, !);
macro_rules! r#while { ($($i:ident, $b:tt)? ; $g:tt) => { $($i $b)? $g; } }
fn f(m: &Modes) { if !(m.include.is_empty()) {} }
";
    let src = Path::new("crates/zendo-base/src");
    let found = outside_src(src, &src.join("keys/act.rs"), text);
    let want = [
        (1, "`include` in a `macro_rules!`"),
        (3, ARGUMENTS),
        (4, IN_CALL),
        (5, BANG_AFTER),
        (8, STARTS),
        (9, IN_CALL),
        (10, SEPARATOR),
        (11, IN_CALL),
        (12, NESTED),
        (12, ARGUMENTS),
        (14, IN_CALL),
        (15, REPETITION),
        (16, IN_CALL),
        (17, REPETITION),
        (18, IN_CALL),
        (19, REPETITION),
    ];
    assert_eq!(found, want.map(|(line, form)| (line, form.to_string())));
}

// CORE-1, ADR 0049 (N12 of the fourth critic of the fixes, the plants Z6 to Z8): a repetition of a
// rule whose separator is several tokens (`=>`, `::`, `&&`, `..`, `*=`, a lifetime) is denied as a
// form of its own: the rules on a `!` that starts a repetition, on a `!` as its separator and on a
// repetition that holds a `tt` before arguments cannot read it. A repetition with a separator of one
// token (`$($t),*`) is read, and not found.
#[test]
fn a_repetition_that_the_check_cannot_read_is_denied() {
    let text = "\
macro_rules! z6 { ($($i:ident, $b:tt)=>*) => { $($i $b)=>* (\"plant_z6.txt\"); } }
macro_rules! z7 { ($i:ident $($a:literal)=>*) => { $i $(! ($a))=>* ; } }
macro_rules! z8 { ($h:tt $x:tt $($t:literal)=>*) => { $h $(! [doc = $t])=>* } }
macro_rules! l { ($($i:ident, $b:tt)'a*) => { $($i $b)'a* (\"x\"); } }
macro_rules! c { ($($i:ident)::*) => { $($i)::* !(\"x\"); } }
macro_rules! a { ($($i:ident)&&*) => { $($i)&&* !(\"x\"); } }
macro_rules! d { ($($i:ident, $b:tt)..*) => { $($i $b)..* (\"x\"); } }
macro_rules! s { ($($i:ident)*=*) => { $($i)*=* !(\"x\"); } }
macro_rules! ok { ($($t:ident),*) => { f($($t),*); } }
";
    let src = Path::new("crates/zendo-base/src");
    let found = outside_src(src, &src.join("keys/act.rs"), text);
    let want = (1..=8).map(|line| (line, UNREADABLE.to_string()));
    assert_eq!(found, want.collect::<Vec<_>>());
}
