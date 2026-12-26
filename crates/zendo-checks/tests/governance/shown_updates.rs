//! D-R1-2: the root keeps a copy of the facts that choose a receiver, and the copy follows each
//! change because each update of the docs, agent, sound and look pillars in the root goes through
//! `core/app/shown.rs`, which keeps what the pillar tells. The compiler holds the rule: each pillar
//! field of `App` is a `shown::Kept<T>`, whose inner value is private to `shown_kept.rs`; it gives
//! `&` through `Deref`, and has no `DerefMut` and no `Default`; and the core forbids unsafe code.
//! This check holds the two ways past it that the compiler does not see:
//!
//! - A new `Kept`: only `fn model` of `new.rs`, the start of the model, calls `shown::keep_pillar`,
//!   once for each pillar, and no other code of `core/app` names it (a call, a path, a `use`, an
//!   alias), but its definition in `shown.rs`.
//! - Code on a kept pillar: the impl blocks of `Kept` hold only `Deref`, `of` and the forwards
//!   `update`, each of which gives its arguments to the `update` of the pillar and does nothing
//!   else; no alias names `Kept`. A method of `Kept` that decided on a pillar would be a decision of
//!   the root that the graph of the app does not see (it gives the method to `Kept`).

use proc_macro2::{TokenStream, TokenTree};
use std::fs;
use std::mem;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use syn::visit;
use syn::visit::Visit;

/// The folder of the root.
const APP: &str = "crates/zendo-core/src/core/app";

/// The constructor of a kept pillar.
const BUILDER: &str = "keep_pillar";

/// The pillars that the root keeps: the calls of the constructor in `fn model`.
const PILLARS: usize = 4;

/// The files of the root, in any folder under it, that are no unit tests.
fn root_files(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(zendo_checks::at(dir)).unwrap().flatten();
    let paths = entries.map(|e| dir.join(e.file_name()));
    let mut found = Vec::new();
    for path in paths {
        let name = path.to_string_lossy().into_owned();
        if zendo_checks::at(&path).is_dir() {
            found.extend(root_files(&path));
        } else if name.ends_with(".rs") && !name.ends_with("_tests.rs") {
            found.push(path);
        }
    }
    found.sort();
    found
}

/// The lines of each name of the constructor in the tokens of `text`: in code and in a macro
/// call, not in a comment.
fn names(text: &str) -> Vec<usize> {
    fn walk(tokens: TokenStream, out: &mut Vec<usize>) {
        for token in tokens {
            match token {
                TokenTree::Ident(ident) if ident == BUILDER => out.push(ident.span().start().line),
                TokenTree::Group(group) => walk(group.stream(), out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(
        TokenStream::from_str(text).expect("a file of the root parses"),
        &mut out,
    );
    out
}

/// The lines of the free function `name` of `file`, from `fn` to its closing brace.
fn lines_of(file: &syn::File, name: &str) -> Option<(usize, usize)> {
    file.items.iter().find_map(|item| match item {
        syn::Item::Fn(f) if f.sig.ident == name => Some((
            f.sig.fn_token.span.start().line,
            f.block.brace_token.span.close().end().line,
        )),
        _ => None,
    })
}

/// The names of the constructor in the file `name` of the root with the text `text` that break
/// the rule: in `new.rs` each one outside `fn model`, or a count other than one for each pillar;
/// in `shown.rs` each one but the definition; in any other file each one.
fn builders_past_the_start(name: &str, text: &str) -> Vec<String> {
    let found = names(text);
    let file = syn::parse_file(text).expect("a file of the root parses");
    let (allowed, count) = match name {
        "new.rs" => (lines_of(&file, "model"), PILLARS),
        "shown.rs" => (lines_of(&file, BUILDER).map(|(a, _)| (a, a)), 1),
        _ => (None, 0),
    };
    let inside = |line: &usize| allowed.is_some_and(|(a, b)| (a..=b).contains(line));
    let mut bad: Vec<String> = found
        .iter()
        .filter(|line| !inside(line))
        .map(|line| format!("line {line}: `{BUILDER}` past the start"))
        .collect();
    if found.len() != count && bad.is_empty() {
        bad.push(format!("{} names of `{BUILDER}`, not {count}", found.len()));
    }
    bad
}

/// True for a type whose last name is `Kept`, with any arguments.
fn kept(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Kept"))
}

/// True for the expression `self.0.update(a, b, …)` with the arguments `args`, in their order.
fn forwards(expr: &syn::Expr, args: &[String]) -> bool {
    let syn::Expr::MethodCall(call) = expr else {
        return false;
    };
    let inner = matches!(&*call.receiver, syn::Expr::Field(f)
        if matches!(&f.member, syn::Member::Unnamed(i) if i.index == 0)
            && matches!(&*f.base, syn::Expr::Path(p) if p.path.is_ident("self")));
    let given: Vec<String> = call
        .args
        .iter()
        .map(|a| match a {
            syn::Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
            _ => None,
        })
        .map(Option::unwrap_or_default)
        .collect();
    inner && call.method == "update" && given == args
}

/// True for a forward of a kept pillar: `fn update` whose body only gives its arguments to the
/// `update` of the pillar.
fn a_forward(f: &syn::ImplItemFn) -> bool {
    let args: Vec<String> = f
        .sig
        .inputs
        .iter()
        .filter_map(|input| match input {
            syn::FnArg::Typed(t) => match &*t.pat {
                syn::Pat::Ident(i) => Some(i.ident.to_string()),
                _ => Some(String::new()),
            },
            syn::FnArg::Receiver(_) => None,
        })
        .collect();
    let body = match f.block.stmts.as_slice() {
        [syn::Stmt::Expr(expr, None)] => forwards(expr, &args),
        _ => false,
    };
    f.sig.ident == "update" && body
}

/// The code of a kept pillar in an impl block of `Kept` that is none of `Deref`, `of` and the
/// forwards `update`.
fn more_than_forwards(block: &syn::ItemImpl) -> Vec<String> {
    let deref = block
        .trait_
        .as_ref()
        .map(|(_, path, _)| path.segments.last().is_some_and(|s| s.ident == "Deref"));
    let generic = !block.generics.params.is_empty();
    let allowed = |item: &syn::ImplItem| match (deref, item) {
        (Some(true), syn::ImplItem::Type(t)) => t.ident == "Target",
        (Some(true), syn::ImplItem::Fn(f)) => f.sig.ident == "deref",
        (None, syn::ImplItem::Fn(f)) if generic => f.sig.ident == "of",
        (None, syn::ImplItem::Fn(f)) => a_forward(f),
        _ => false,
    };
    let name = |item: &syn::ImplItem| match item {
        syn::ImplItem::Fn(f) => format!("fn {}", f.sig.ident),
        syn::ImplItem::Type(t) => format!("type {}", t.ident),
        _ => "an item".to_string(),
    };
    block
        .items
        .iter()
        .filter(|item| !allowed(item))
        .map(name)
        .collect()
}

/// What the file `text` holds on a kept pillar past the forwards: code in an impl block of
/// `Kept`, an alias of a type that names `Kept`, or a `use` that renames it.
fn code_on_a_kept_pillar(text: &str) -> Vec<String> {
    #[derive(Default)]
    struct Found(Vec<String>, bool);
    impl<'ast> Visit<'ast> for Found {
        fn visit_item_impl(&mut self, block: &'ast syn::ItemImpl) {
            if kept(&block.self_ty) {
                let more = more_than_forwards(block);
                self.0
                    .extend(more.into_iter().map(|m| format!("{m} on a kept pillar")));
            }
            visit::visit_item_impl(self, block);
        }
        fn visit_item_type(&mut self, alias: &'ast syn::ItemType) {
            let outer = mem::replace(&mut self.1, false);
            visit::visit_type(self, &alias.ty);
            if self.1 {
                self.0.push(format!("type {} names `Kept`", alias.ident));
            }
            self.1 = outer;
        }
        fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
            self.1 |= segment.ident == "Kept";
            visit::visit_path_segment(self, segment);
        }
        fn visit_use_rename(&mut self, rename: &'ast syn::UseRename) {
            if rename.ident == "Kept" {
                self.0
                    .push(format!("`Kept` renamed as `{}`", rename.rename));
            }
        }
    }
    let mut found = Found::default();
    found.visit_file(&syn::parse_file(text).expect("a file of the root parses"));
    found.0
}

/// Each break of the two rules in the files of the root, with its file.
fn breaks() -> Vec<String> {
    root_files(Path::new(APP))
        .iter()
        .flat_map(|path| {
            let text = fs::read_to_string(zendo_checks::at(path)).unwrap();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let mut found = builders_past_the_start(&name, &text);
            found.extend(code_on_a_kept_pillar(&text));
            found
                .into_iter()
                .map(move |f| format!("{}: {f}", path.display()))
        })
        .collect()
}

// D-R1-2: only the start of the model builds a kept pillar, and the impl blocks of `Kept` hold no
// code on a pillar but the forwards of its update.
#[test]
fn only_the_start_builds_a_kept_pillar() {
    assert!(
        root_files(Path::new(APP)).len() > 100,
        "the files of the root"
    );
    let found = breaks();
    assert!(found.is_empty(), "kept pillars past the rule: {found:#?}");
}

/// `fn model` of a start with the constructor called `calls` times, for the tests.
fn a_start(calls: usize, rest: &str) -> String {
    let fields = (0..calls)
        .map(|n| format!("p{n}: shown::keep_pillar(P{n}::new()),"))
        .collect::<String>();
    format!("fn model() -> App {{\n    App {{ {fields} }}\n}}\n{rest}")
}

// D-R1-2 (F2 of the wrap-up critic of R1 part F): a call, a path, a `use` and an alias of the
// constructor past `fn model` are found, in `new.rs` too, and so are a fifth call in `fn model`
// and a call in a macro; a comment is not.
#[test]
fn each_name_of_the_constructor_past_the_start_is_found() {
    assert!(builders_past_the_start("new.rs", &a_start(4, "")).is_empty());
    assert!(
        builders_past_the_start("new.rs", &a_start(4, "// shown::keep_pillar(d)\n")).is_empty()
    );
    let s1 = "fn fresh_docs(d: Docs) -> shown::Kept<Docs> { shown::keep_pillar(d) }\n";
    assert_eq!(
        builders_past_the_start("new.rs", &a_start(4, s1)).len(),
        1,
        "S1"
    );
    assert_eq!(
        builders_past_the_start("new.rs", &a_start(5, "")).len(),
        1,
        "a fifth"
    );
    let def =
        "pub(in crate::core::app) fn keep_pillar<T>(value: T) -> Kept<T> { Kept::of(value) }\n";
    assert!(builders_past_the_start("shown.rs", def).is_empty());
    for other in [
        "fn f(app: &mut App, d: Docs) { app.docs = shown::keep_pillar(d); }",
        "use crate::core::app::shown::keep_pillar as k;",
        "fn f() { let make = shown::keep_pillar::<Docs>; }",
        "fn f() { let v = vec![shown::keep_pillar(d)]; }",
    ] {
        assert_eq!(
            builders_past_the_start("new_loaded.rs", other).len(),
            1,
            "{other}"
        );
        assert_eq!(
            builders_past_the_start("shown.rs", &format!("{def}{other}")).len(),
            1
        );
    }
}

// D-R1-2 (F1 of the wrap-up critic of R1 part F): the impl blocks of `Kept` of today pass; a
// decision on a pillar in a method of `Kept` (D3a, D3b, D3c), a forward that does more, a trait of
// another kind, and an alias of `Kept` are found.
#[test]
fn code_on_a_kept_pillar_past_the_forwards_is_found() {
    let today = fs::read_to_string(zendo_checks::at(format!("{APP}/shown_kept.rs"))).unwrap();
    assert!(code_on_a_kept_pillar(&today).is_empty());
    let decide = |body: &str| {
        format!("impl Kept<docs::Docs> {{ fn typed(&self) -> Option<docs::Msg> {{ {body} }} }}")
    };
    for plant in [
        decide("if self.0.writing() { return None; } Some(docs::Msg::Go)"),
        decide("if self.writing() { return None; } Some(docs::Msg::Go)"),
        decide("if (**self).writing() { return None; } Some(docs::Msg::Go)"),
        "impl Kept<docs::Docs> { fn update(&mut self, msg: docs::Msg, at: At) -> Vec<docs::Out> { \
         if self.0.writing() { return vec![]; } self.0.update(msg, at) } }"
            .to_string(),
        "impl Kept<docs::Docs> { fn update(&mut self, msg: docs::Msg, at: At) -> Vec<docs::Out> { \
         self.0.update(docs::Msg::Go, at) } }"
            .to_string(),
        "impl<T> Kept<T> { fn of(value: T) -> Kept<T> { Kept(value) } fn peek(&self) {} }"
            .to_string(),
        "impl Decide for Kept<docs::Docs> { fn decide(&self) -> docs::Msg { docs::Msg::Go } }"
            .to_string(),
        "type KeptDocs = shown::Kept<docs::Docs>;".to_string(),
        "use super::shown::Kept as Held;".to_string(),
    ] {
        assert_eq!(code_on_a_kept_pillar(&plant).len(), 1, "{plant}");
    }
}
