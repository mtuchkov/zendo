//! D-R1-2: the root keeps a copy of the facts that choose a receiver, and the copy follows each
//! change because each update of the docs, agent, sound and look pillars in the root goes through
//! `core/app/shown.rs`, which keeps what the pillar tells. The compiler holds the rule: each pillar
//! field of `App` is a `shown::Kept<T>`, whose inner value is private to `shown_kept.rs`; it gives
//! `&` through `Deref`, and has no `DerefMut` and no `Default`; and the core forbids unsafe code.
//! This check holds the two ways past it that the compiler does not see:
//!
//! - A new `Kept`: its one constructor is `keep_pillar` in `shown_kept.rs`. The tuple field is
//!   private to that module and its children; the compiler refuses `Kept(..)` elsewhere, and this
//!   check refuses, in every file of `core/app`, each use of the tuple constructor (`Kept(..)`,
//!   `Kept`, `Kept { 0: .. }`, `Self` in an impl of `Kept`) outside `keep_pillar`, each macro whose
//!   tokens name `Kept`, and each module of `shown_kept.rs` but its unit tests. Only `fn model` of
//!   `new.rs`, the start of the model, calls `keep_pillar`, once for each pillar, and no other code
//!   of `core/app` names it (a call, a path, a `use`, an alias), but its definition.
//! - Code on a kept pillar: each impl block whose type names `Kept` anywhere (`Kept<X>`,
//!   `&Kept<X>`, `Box<Kept<X>>`) is the one `impl<T> std::ops::Deref for Kept<T>`, or a block of
//!   forwards on a plain `Kept<X>`: `fn update` that gives its arguments, each a plain name, to the
//!   `update` of the pillar and does nothing else. No alias names `Kept`. A method of `Kept` that
//!   decided on a pillar would be a decision of the root that the graph of the app does not see (it
//!   gives the method to `Kept`).
//!
//! These syntax checks hold the forms that they name; the graph of the app holds the rest until it
//! goes (ADR 0050).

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

/// The lines of each `fn` named `name` at the top of `file`, from `fn` to its closing brace.
fn lines_of(file: &syn::File, name: &str) -> Vec<(usize, usize)> {
    let of = |item: &syn::Item| match item {
        syn::Item::Fn(f) if f.sig.ident == name => Some((
            f.sig.fn_token.span.start().line,
            f.block.brace_token.span.close().end().line,
        )),
        _ => None,
    };
    file.items.iter().filter_map(of).collect()
}

/// The names of the constructor in the file `name` of the root with the text `text` that break
/// the rule: in `new.rs` each one outside `fn model`, or a count other than one for each pillar;
/// in `shown_kept.rs`, where `Kept` and its constructor live, each one but the name of the
/// definition; in any other file each one. In every file, each use of the tuple constructor
/// (outside `keep_pillar` in `shown_kept.rs`) and each macro whose tokens name `Kept`; in
/// `shown_kept.rs`, each module but its unit tests.
fn builders_past_the_start(name: &str, text: &str) -> Vec<String> {
    let found = names(text);
    let file = syn::parse_file(text).expect("a file of the root parses");
    let (allowed, count) = match name {
        "new.rs" => (lines_of(&file, "model"), PILLARS),
        "shown_kept.rs" => (
            lines_of(&file, BUILDER)
                .into_iter()
                .map(|(a, _)| (a, a))
                .collect(),
            1,
        ),
        _ => (Vec::new(), 0),
    };
    let inside = |line: &usize| allowed.iter().any(|&(a, b)| (a..=b).contains(line));
    let mut bad: Vec<String> = found
        .iter()
        .filter(|line| !inside(line))
        .map(|line| format!("line {line}: `{BUILDER}` past the start"))
        .collect();
    if found.len() != count && bad.is_empty() {
        bad.push(format!("{} names of `{BUILDER}`, not {count}", found.len()));
    }
    let keeps = name == "shown_kept.rs";
    let allowed_build = if keeps {
        lines_of(&file, BUILDER)
    } else {
        Vec::new()
    };
    bad.extend(constructions(&file, &allowed_build));
    bad.extend(macros_naming_kept(&file));
    if keeps {
        bad.extend(modules_beside_the_tests(&file));
    }
    bad
}

/// Each macro of `file`, a `macro_rules!` or a call, whose tokens name `Kept`: the syntax tree does
/// not show what it builds, so the macro is an item itself.
fn macros_naming_kept(file: &syn::File) -> Vec<String> {
    fn names_kept(tokens: TokenStream) -> bool {
        tokens.into_iter().any(|token| match token {
            TokenTree::Ident(ident) => ident == "Kept",
            TokenTree::Group(group) => names_kept(group.stream()),
            _ => false,
        })
    }
    #[derive(Default)]
    struct Found(Vec<String>);
    impl<'ast> Visit<'ast> for Found {
        fn visit_macro(&mut self, mac: &'ast syn::Macro) {
            if names_kept(mac.tokens.clone()) {
                let line = mac.bang_token.span.start().line;
                self.0.push(format!("line {line}: a macro names `Kept`"));
            }
            visit::visit_macro(self, mac);
        }
    }
    let mut found = Found::default();
    found.visit_file(file);
    found.0
}

/// Each module that `shown_kept.rs` declares but its unit tests: a child module sees the private
/// field of `Kept`, so it could build one past `keep_pillar`.
fn modules_beside_the_tests(file: &syn::File) -> Vec<String> {
    let test = |m: &syn::ItemMod| {
        m.attrs.iter().any(|attr| {
            attr.path().is_ident("cfg")
                && attr
                    .meta
                    .require_list()
                    .is_ok_and(|list| list.tokens.to_string().replace(' ', "") == "test")
        })
    };
    let of = |item: &syn::Item| match item {
        syn::Item::Mod(m) if !test(m) => Some(format!("mod {}: a child of `Kept`", m.ident)),
        _ => None,
    };
    file.items.iter().filter_map(of).collect()
}

/// The uses of the tuple constructor of `Kept` in `file` outside the lines `allowed`: a call or a
/// path `Kept(..)`, `Kept`, a struct expression `Kept { 0: .. }`, and `Self` in each of these forms
/// inside an impl block whose type names `Kept`. Read in every file of the root: in `shown_kept.rs`
/// and its children the field is not private to any of them.
fn constructions(file: &syn::File, allowed: &[(usize, usize)]) -> Vec<String> {
    struct Found<'a> {
        allowed: &'a [(usize, usize)],
        in_kept: bool,
        found: Vec<String>,
    }
    impl Found<'_> {
        fn path(&mut self, path: &syn::Path) {
            let last = path.segments.last().map(|s| s.ident.to_string());
            let names = last.as_deref() == Some("Kept") || (self.in_kept && path.is_ident("Self"));
            let line = path
                .segments
                .first()
                .map_or(0, |s| s.ident.span().start().line);
            let inside = self.allowed.iter().any(|&(a, b)| (a..=b).contains(&line));
            if names && !inside {
                self.found
                    .push(format!("line {line}: `Kept` built past `{BUILDER}`"));
            }
        }
    }
    impl<'ast> Visit<'ast> for Found<'_> {
        fn visit_item_impl(&mut self, block: &'ast syn::ItemImpl) {
            let outer = mem::replace(&mut self.in_kept, names_kept(&block.self_ty));
            visit::visit_item_impl(self, block);
            self.in_kept = outer;
        }
        fn visit_expr_path(&mut self, expr: &'ast syn::ExprPath) {
            self.path(&expr.path);
            visit::visit_expr_path(self, expr);
        }
        fn visit_expr_struct(&mut self, expr: &'ast syn::ExprStruct) {
            self.path(&expr.path);
            visit::visit_expr_struct(self, expr);
        }
    }
    let mut found = Found {
        allowed,
        in_kept: false,
        found: Vec::new(),
    };
    found.visit_file(file);
    found.found
}

/// True for a type that names `Kept` anywhere: `Kept<X>`, `&Kept<X>`, `Box<Kept<X>>`, `(Kept<X>,)`.
fn names_kept(ty: &syn::Type) -> bool {
    struct Named(bool);
    impl<'ast> Visit<'ast> for Named {
        fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
            self.0 |= segment.ident == "Kept";
            visit::visit_path_segment(self, segment);
        }
    }
    let mut named = Named(false);
    named.visit_type(ty);
    named.0
}

/// The one type argument of a plain path `Kept<X>`, or none for any other type.
fn kept_of(ty: &syn::Type) -> Option<&syn::Type> {
    let syn::Type::Path(p) = ty else {
        return None;
    };
    let last = p.path.segments.last().filter(|s| s.ident == "Kept")?;
    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    match args.args.iter().collect::<Vec<_>>().as_slice() {
        [syn::GenericArgument::Type(inner)] => Some(inner),
        _ => None,
    }
}

/// The name that an argument or a parameter gives: a plain identifier, or none for any other
/// pattern or expression (`_`, `ref x`, a call, a literal).
fn plain_pat(pat: &syn::Pat) -> Option<String> {
    match pat {
        syn::Pat::Ident(i) if i.by_ref.is_none() && i.subpat.is_none() => Some(i.ident.to_string()),
        _ => None,
    }
}

/// True for the expression `self.0.update(a, b, …)` with the arguments `args`, in their order,
/// each a plain name.
fn forwards(expr: &syn::Expr, args: &[Option<String>]) -> bool {
    let syn::Expr::MethodCall(call) = expr else {
        return false;
    };
    let inner = matches!(&*call.receiver, syn::Expr::Field(f)
        if matches!(&f.member, syn::Member::Unnamed(i) if i.index == 0)
            && matches!(&*f.base, syn::Expr::Path(p) if p.path.is_ident("self")));
    let given: Vec<Option<String>> = call
        .args
        .iter()
        .map(|a| match a {
            syn::Expr::Path(p) if p.qself.is_none() => p.path.get_ident().map(ToString::to_string),
            _ => None,
        })
        .collect();
    let plain = args.iter().all(Option::is_some);
    inner && plain && call.method == "update" && given == args
}

/// True for a forward of a kept pillar: `fn update` whose body only gives its arguments to the
/// `update` of the pillar.
fn a_forward(f: &syn::ImplItemFn) -> bool {
    let args: Vec<Option<String>> = f
        .sig
        .inputs
        .iter()
        .filter_map(|input| match input {
            syn::FnArg::Typed(t) => Some(plain_pat(&t.pat)),
            syn::FnArg::Receiver(_) => None,
        })
        .collect();
    let body = match f.block.stmts.as_slice() {
        [syn::Stmt::Expr(expr, None)] => forwards(expr, &args),
        _ => false,
    };
    f.sig.ident == "update" && body
}

/// True for the one `Deref` of `Kept`: `impl<T> Deref for Kept<T>`, with `std::ops::Deref` by its
/// path or by a `use` of the file (`std_deref`), and only `Target` and `deref` in it.
fn the_deref(block: &syn::ItemImpl, std_deref: bool) -> bool {
    let Some((None, path, _)) = &block.trait_ else {
        return false;
    };
    let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    let deref = names == ["std", "ops", "Deref"] || (names == ["Deref"] && std_deref);
    let params: Vec<&syn::GenericParam> = block.generics.params.iter().collect();
    let generic = match (params.as_slice(), kept_of(&block.self_ty)) {
        ([syn::GenericParam::Type(t)], Some(syn::Type::Path(arg))) => arg.path.is_ident(&t.ident),
        _ => false,
    };
    let item = |item: &syn::ImplItem| match item {
        syn::ImplItem::Type(t) => t.ident == "Target",
        syn::ImplItem::Fn(f) => f.sig.ident == "deref",
        _ => false,
    };
    deref && generic && block.generics.where_clause.is_none() && block.items.iter().all(item)
}

/// The code of a kept pillar in an impl block whose type names `Kept` that is neither the one
/// `Deref` nor a block of forwards `update` on a plain `Kept<X>`.
fn more_than_forwards(block: &syn::ItemImpl, std_deref: bool) -> Vec<String> {
    if the_deref(block, std_deref) {
        return Vec::new();
    }
    let forwards_only = block.trait_.is_none()
        && block.generics.params.is_empty()
        && kept_of(&block.self_ty).is_some();
    let name = |item: &syn::ImplItem| match item {
        syn::ImplItem::Fn(f) => format!("fn {}", f.sig.ident),
        syn::ImplItem::Type(t) => format!("type {}", t.ident),
        _ => "an item".to_string(),
    };
    let allowed = |item: &syn::ImplItem| matches!(item, syn::ImplItem::Fn(f) if a_forward(f));
    let items = block.items.iter();
    let bad: Vec<String> = items
        .filter(|i| !forwards_only || !allowed(i))
        .map(name)
        .collect();
    if bad.is_empty() && !forwards_only {
        return vec!["an impl".to_string()];
    }
    bad
}

/// What the file `text` holds on a kept pillar past the forwards: code in an impl block whose
/// type names `Kept`, an alias of a type that names `Kept`, or a `use` that renames it.
fn code_on_a_kept_pillar(text: &str) -> Vec<String> {
    #[derive(Default)]
    struct Found(Vec<String>, bool, bool);
    impl<'ast> Visit<'ast> for Found {
        fn visit_item_impl(&mut self, block: &'ast syn::ItemImpl) {
            if names_kept(&block.self_ty) {
                let more = more_than_forwards(block, self.2);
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
    let file = syn::parse_file(text).expect("a file of the root parses");
    let mut found = Found(Vec::new(), false, std_deref(&file));
    found.visit_file(&file);
    found.0
}

/// True when the file brings `std::ops::Deref` by a `use` and declares no trait `Deref` of its own.
fn std_deref(file: &syn::File) -> bool {
    let brings = file.items.iter().any(|item| {
        matches!(item, syn::Item::Use(u) if use_names(&u.tree).iter().any(|n| n == "std::ops::Deref"))
    });
    let own = file
        .items
        .iter()
        .any(|item| matches!(item, syn::Item::Trait(t) if t.ident == "Deref"));
    brings && !own
}

/// The paths that a `use` tree brings without a rename, each joined with `::`.
fn use_names(tree: &syn::UseTree) -> Vec<String> {
    match tree {
        syn::UseTree::Path(p) => use_names(&p.tree)
            .into_iter()
            .map(|rest| format!("{}::{rest}", p.ident))
            .collect(),
        syn::UseTree::Name(n) => vec![n.ident.to_string()],
        syn::UseTree::Group(g) => g.items.iter().flat_map(use_names).collect(),
        _ => Vec::new(),
    }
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
    let def = "pub(in crate::core::app) fn keep_pillar<T>(value: T) -> Kept<T> { Kept(value) }\n";
    assert!(builders_past_the_start("shown_kept.rs", def).is_empty());
    assert!(
        !builders_past_the_start("shown.rs", def).is_empty(),
        "a second definition"
    );
    let reexport = "pub(in crate::core::app) use kept::{Kept, keep_pillar};\n";
    assert_eq!(
        builders_past_the_start("shown.rs", reexport).len(),
        1,
        "a re-export"
    );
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
            builders_past_the_start("shown_kept.rs", &format!("{def}{other}")).len(),
            1
        );
    }
}

// D-R1-2 (S5c, Kmacro, Kchild of the critics of R1 part H): `Kept` built past `keep_pillar` in
// `shown_kept.rs`, by a call, a path, a struct expression or `Self`, by a macro whose tokens name
// it, or in a child module, is found; the module of the unit tests is not.
#[test]
fn a_second_constructor_of_kept_is_found() {
    let def = "pub(in crate::core::app) fn keep_pillar<T>(value: T) -> Kept<T> { Kept(value) }\n";
    for second in [
        "pub(in crate::core::app) fn fresh_docs(d: docs::Docs) -> Kept<docs::Docs> { Kept(d) }",
        "fn fresh(d: Docs) -> Option<Kept<Docs>> { Some(d).map(Kept) }",
        "fn fresh(d: Docs) -> Kept<Docs> { Kept { 0: d } }",
        "impl Kept<Docs> { fn fresh(d: Docs) -> Self { Self(d) } }",
    ] {
        let both = format!("{def}{second}\n");
        assert_eq!(
            builders_past_the_start("shown_kept.rs", &both).len(),
            1,
            "S5c: {second}"
        );
    }
    let kmacro = "macro_rules! fresh { ($d:expr) => { Kept($d) }; }\nfn f(d: Docs) -> Kept<Docs> { fresh!(d) }\n";
    assert_eq!(
        builders_past_the_start("shown_kept.rs", &format!("{def}{kmacro}")).len(),
        1,
        "Kmacro"
    );
    let kchild = "#[path = \"shown_fresh.rs\"]\npub(in crate::core::app) mod fresh;\n";
    assert_eq!(
        builders_past_the_start("shown_kept.rs", &format!("{def}{kchild}")).len(),
        1,
        "Kchild"
    );
    let tests = "#[cfg(test)]\n#[path = \"shown_kept_tests.rs\"]\nmod tests;\n";
    assert!(builders_past_the_start("shown_kept.rs", &format!("{def}{tests}")).is_empty());
    let fresh = "use super::Kept;\nfn fresh_docs(d: Docs) -> Kept<Docs> { Kept(d) }\n";
    assert_eq!(
        builders_past_the_start("shown_fresh.rs", fresh).len(),
        1,
        "Kchild: its file"
    );
    let elsewhere = "fn f(m: &str) -> bool { m.is_empty() || vec![Kept(1)].is_empty() }\n";
    assert_eq!(
        builders_past_the_start("new_loaded.rs", elsewhere).len(),
        1,
        "a macro elsewhere"
    );
}

// D-R1-2 (F1 of the wrap-up critic of R1 part F, H1-1 and H1-2 of its critic): the impl blocks of
// `Kept` of today pass; a decision on a pillar in a method of `Kept` (D3a, D3b, D3c), a forward
// that does more or gives an expression for a `_` parameter (K1), a trait of another kind, also
// for `&Kept` (K3), a trait of its own named `Deref` (K2b), a generic block of methods, and an alias
// of `Kept` are found.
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
        "impl<T> Kept<T> { fn peek(&self) {} }".to_string(),
        "impl Kept<docs::Docs> { fn update(&mut self, _: docs::Msg, at: At) -> Vec<docs::Out> { \
         self.0.update(docs::Msg::MoveRefused(if self.0.writing() { \"a\" } else { \"b\" }.into()), at) } }"
            .to_string(),
        "impl Kept<docs::Docs> { fn update(&mut self, (msg): docs::Msg, at: At) -> Vec<docs::Out> { \
         self.0.update(msg, at) } }"
            .to_string(),
        "trait Typed { fn typed(self) -> Option<docs::Msg>; }\nimpl Typed for &shown::Kept<docs::Docs> { \
         fn typed(self) -> Option<docs::Msg> { if self.writing() { return None; } Some(docs::Msg::Go) } }"
            .to_string(),
        "trait Deref { fn deref(&self) -> Option<docs::Msg>; }\nimpl Deref for shown::Kept<docs::Docs> { \
         fn deref(&self) -> Option<docs::Msg> { if self.writing() { None } else { Some(docs::Msg::Go) } } }"
            .to_string(),
        "use std::ops::Deref;\ntrait Deref {}\nimpl<T> Deref for Kept<T> { type Target = T; \
         fn deref(&self) -> &T { &self.0 } }"
            .to_string(),
        "impl<T> Deref for Kept<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }".to_string(),
        "impl Decide for Kept<docs::Docs> { fn decide(&self) -> docs::Msg { docs::Msg::Go } }"
            .to_string(),
        "type KeptDocs = shown::Kept<docs::Docs>;".to_string(),
        "use super::shown::Kept as Held;".to_string(),
    ] {
        assert!(!code_on_a_kept_pillar(&plant).is_empty(), "{plant}");
    }
}
