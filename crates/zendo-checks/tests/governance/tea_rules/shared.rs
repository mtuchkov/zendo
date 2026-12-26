//! PILLAR-6: the shared types of base, `core/shared`, hold no model and decide nothing. A model is
//! a type with an `update`; a decision is a function whose result or `&mut` parameter names a
//! message, or whose body builds one. A message here is an enum of `shared` whose name ends with
//! `Cmd`, `Msg`, `Out`, `Cmds` or `Commands`: base is below the core, so it names no message of a
//! component (E0433), and a struct of `shared` with such a name is a record, as a post of the board
//! named `Msg`. A message by another name is an item itself: a `use … as` rename of one, a type
//! alias, an associated type (in an impl, or as the default of a trait) and the default of a
//! generic parameter that names one; so is a `const` or a `static` (an item, in an impl or in a
//! trait) whose type or value names one. The check ports both halves of
//! `graph_shared_models_and_decisions` of the graph of the app; the unit tests of base are no part
//! of it. These syntax checks hold the forms that they name; the graph holds the rest until it goes
//! (ADR 0050).

use super::{of_tests, sources, type_name};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use syn::visit;
use syn::visit::Visit;

/// The shared types of base: the file `shared.rs` and its folder.
const SHARED: &str = "crates/zendo-base/src/core/shared";

/// The ends of the names of a message and of a sink of messages.
const MESSAGES: [&str; 5] = ["Cmd", "Msg", "Out", "Cmds", "Commands"];

/// The texts of the files of `shared`, but the unit tests, each with its path.
fn texts() -> Vec<(PathBuf, String)> {
    let mut files = vec![PathBuf::from(format!("{SHARED}.rs"))];
    sources(Path::new(SHARED), &mut files);
    files.sort();
    let read = |path: PathBuf| {
        let text = fs::read_to_string(zendo_checks::at(&path)).unwrap();
        (path, text)
    };
    files.into_iter().map(read).collect()
}

/// The enums of `texts` whose names end as a message.
fn messages<'a>(texts: impl Iterator<Item = &'a str>) -> BTreeSet<String> {
    #[derive(Default)]
    struct Enums(BTreeSet<String>);
    impl<'ast> Visit<'ast> for Enums {
        fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
            let name = item.ident.to_string();
            if MESSAGES.iter().any(|end| name.ends_with(end)) {
                self.0.insert(name);
            }
        }
    }
    let mut enums = Enums::default();
    texts.for_each(|text| enums.visit_file(&syn::parse_file(text).expect("a shared file parses")));
    enums.0
}

/// The names of messages that a type or an expression names: a path to a variant
/// (`Cmd::Go`, `Self::Go` in an `impl` of a message), or a type (`Vec<Out>`, `Self`).
struct Names<'a> {
    messages: &'a BTreeSet<String>,
    /// The type of the `impl` around the function, when it is a message.
    self_message: bool,
    /// The count of `&mut` around the type that the visit is in.
    behind_mut: usize,
    /// Only a type behind a `&mut` counts: a parameter.
    only_mut: bool,
    found: bool,
}

impl Names<'_> {
    fn message(&self, name: &syn::Ident) -> bool {
        self.messages.contains(&name.to_string()) || (name == "Self" && self.self_message)
    }
}

impl<'ast> Visit<'ast> for Names<'_> {
    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        let mutable = usize::from(reference.mutability.is_some());
        self.behind_mut += mutable;
        visit::visit_type_reference(self, reference);
        self.behind_mut -= mutable;
    }

    fn visit_type_path(&mut self, ty: &'ast syn::TypePath) {
        let counts = !self.only_mut || self.behind_mut > 0;
        let named = ty.path.segments.iter().any(|s| self.message(&s.ident));
        self.found |= counts && named;
        visit::visit_type_path(self, ty);
    }

    // A pattern (`if let Cmd::Go = c`, an arm of a match) reads a message and builds none.
    fn visit_pat(&mut self, _pat: &'ast syn::Pat) {}

    fn visit_expr_path(&mut self, expr: &'ast syn::ExprPath) {
        let segments: Vec<&syn::PathSegment> = expr.path.segments.iter().collect();
        if let [.., enum_name, _variant] = segments.as_slice() {
            self.found |= self.message(&enum_name.ident);
        }
        visit::visit_expr_path(self, expr);
    }

    fn visit_expr_struct(&mut self, expr: &'ast syn::ExprStruct) {
        let segments: Vec<&syn::PathSegment> = expr.path.segments.iter().collect();
        if let [.., enum_name, _variant] = segments.as_slice() {
            self.found |= self.message(&enum_name.ident);
        }
        visit::visit_expr_struct(self, expr);
    }
}

/// The models and the decisions of one file of `shared`, with the messages of `shared`.
struct Found<'a> {
    messages: &'a BTreeSet<String>,
    self_message: bool,
    found: Vec<String>,
}

impl Found<'_> {
    fn names(&self, only_mut: bool) -> Names<'_> {
        Names {
            messages: self.messages,
            self_message: self.self_message,
            behind_mut: 0,
            only_mut,
            found: false,
        }
    }

    /// A model (`fn update`) or a decision: a result or a `&mut` parameter that names a message, or
    /// a body that builds one.
    fn function(&mut self, sig: &syn::Signature, block: Option<&syn::Block>) {
        let name = sig.ident.to_string();
        if name == "update" {
            self.found.push("fn update: a model".to_string());
            return;
        }
        let mut gives = self.names(false);
        if let syn::ReturnType::Type(_, ty) = &sig.output {
            gives.visit_type(ty);
        }
        let mut takes = self.names(true);
        sig.inputs
            .iter()
            .for_each(|input| takes.visit_fn_arg(input));
        let mut builds = self.names(false);
        block.into_iter().for_each(|b| builds.visit_block(b));
        if gives.found || takes.found || builds.found {
            self.found.push(format!("fn {name}: a decision"));
        }
    }
}

impl Found<'_> {
    /// A `const` or a `static` named `name` whose type `ty` or value `value` names a message.
    fn constant(
        &mut self,
        attrs: &[syn::Attribute],
        name: &syn::Ident,
        ty: &syn::Type,
        value: Option<&syn::Expr>,
    ) {
        let mut names = self.names(false);
        names.visit_type(ty);
        value.into_iter().for_each(|expr| names.visit_expr(expr));
        if names.found && !of_tests(attrs) {
            self.found
                .push(format!("const {name}: a message outside a function"));
        }
    }
}

impl<'ast> Visit<'ast> for Found<'_> {
    // A message under another name would pass for no message: a rename or an alias of one is an
    // item itself (`use self::Cmd as Ask;`, `type Ask = Cmd;`, `type Asks = Vec<Cmd>;`), and so is
    // an associated type that names one (`type Ask = Cmd;` in an impl, or as the default of a trait).
    fn visit_use_rename(&mut self, rename: &'ast syn::UseRename) {
        if self.messages.contains(&rename.ident.to_string()) {
            let (from, to) = (&rename.ident, &rename.rename);
            self.found
                .push(format!("use {from} as {to}: a message by another name"));
        }
    }

    fn visit_item_type(&mut self, alias: &'ast syn::ItemType) {
        let mut names = self.names(false);
        names.visit_type(&alias.ty);
        if names.found && !of_tests(&alias.attrs) {
            let name = &alias.ident;
            self.found
                .push(format!("type {name}: a message by another name"));
        }
    }

    fn visit_impl_item_type(&mut self, alias: &'ast syn::ImplItemType) {
        let mut names = self.names(false);
        names.visit_type(&alias.ty);
        if names.found && !of_tests(&alias.attrs) {
            let name = &alias.ident;
            self.found
                .push(format!("type {name}: a message by another name"));
        }
    }

    fn visit_trait_item_type(&mut self, alias: &'ast syn::TraitItemType) {
        let mut names = self.names(false);
        if let Some((_, ty)) = &alias.default {
            names.visit_type(ty);
        }
        if names.found && !of_tests(&alias.attrs) {
            let name = &alias.ident;
            self.found
                .push(format!("type {name}: a message by another name"));
        }
    }

    // A `const` or a `static` whose type or value names a message gives or builds one outside a
    // function: an item (`const LOOK: fn(..) -> Option<Cmd> = ..`).
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.constant(&item.attrs, &item.ident, &item.ty, Some(&item.expr));
    }

    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        self.constant(&item.attrs, &item.ident, &item.ty, Some(&item.expr));
    }

    fn visit_impl_item_const(&mut self, item: &'ast syn::ImplItemConst) {
        self.constant(&item.attrs, &item.ident, &item.ty, Some(&item.expr));
    }

    fn visit_trait_item_const(&mut self, item: &'ast syn::TraitItemConst) {
        let value = item.default.as_ref().map(|(_, expr)| expr);
        self.constant(&item.attrs, &item.ident, &item.ty, value);
    }

    // A generic parameter whose default names a message (`struct Ask<A = Cmd>`) is a message by
    // another name.
    fn visit_type_param(&mut self, param: &'ast syn::TypeParam) {
        let mut names = self.names(false);
        if let Some(ty) = &param.default {
            names.visit_type(ty);
        }
        if names.found {
            let name = &param.ident;
            self.found
                .push(format!("<{name} = ..>: a message by another name"));
        }
        visit::visit_type_param(self, param);
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !of_tests(&item.attrs) {
            visit::visit_item_mod(self, item);
        }
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if of_tests(&item.attrs) {
            return;
        }
        let outer = self.self_message;
        let name = type_name(&item.self_ty).unwrap_or_default();
        self.self_message = self.messages.contains(&name);
        visit::visit_item_impl(self, item);
        self.self_message = outer;
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        if !of_tests(&item.attrs) {
            self.function(&item.sig, Some(&item.block));
        }
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        if !of_tests(&item.attrs) {
            self.function(&item.sig, Some(&item.block));
        }
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        if !of_tests(&item.attrs) {
            self.function(&item.sig, item.default.as_ref());
        }
    }
}

/// The models and the decisions of `text`, a file of `shared`, with the messages of `shared`.
fn models_and_decisions(text: &str, messages: &BTreeSet<String>) -> Vec<String> {
    let mut found = Found {
        messages,
        self_message: false,
        found: Vec::new(),
    };
    found.visit_file(&syn::parse_file(text).expect("a shared file parses"));
    found.found
}

// PILLAR-6: `shared` holds no model and decides nothing (`graph_shared_models_and_decisions`).
#[test]
fn shared_holds_no_model() {
    let texts = texts();
    assert!(texts.len() > 50, "the files of shared: {}", texts.len());
    let messages = messages(texts.iter().map(|(_, text)| text.as_str()));
    assert!(
        messages.contains("Cmd") && messages.contains("Out"),
        "{messages:?}"
    );
    let found: Vec<String> = texts
        .iter()
        .flat_map(|(path, text)| {
            let items = models_and_decisions(text, &messages);
            items
                .into_iter()
                .map(move |item| format!("{}: {item}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "a model or a decision in shared: {found:#?}"
    );
}

// PILLAR-6: a model (`fn update`, a method or a free function) and a decision (a result or a `&mut`
// parameter that names a message of `shared`, or a body that builds one, a struct variant too) and
// a rename, an alias or an associated type of a message are items; a plain record,
// a function that gives no message, a match on a message, a struct of `shared` named `Msg`, and a
// unit test are none.
#[test]
fn a_model_and_a_decision_of_shared_are_found() {
    let shared = "pub enum Cmd { Go, Stop, Look { p: u8 } }\npub enum Out { Done }\n\
                  pub struct Msg { pub text: String }\n";
    let items = |text: &str| {
        let file = format!("{shared}{text}");
        models_and_decisions(&file, &messages([file.as_str()].into_iter()))
    };
    for none in [
        "pub struct Plain { pub n: u8 }\npub fn size(p: &Plain) -> u8 { p.n }",
        "pub fn stops(c: &Cmd) -> bool { matches!(c, Cmd::Stop) }",
        "pub fn is_go(c: &Cmd) -> bool { if let Cmd::Go = c { true } else { false } }",
        "pub fn post(text: String) -> Msg { Msg { text } }",
        "use std::path::PathBuf as Place;\ntype Bytes = Vec<u8>;\ntype Post = Msg;",
        "pub const WIDTH: u16 = 80;\npub struct Pair<A = u8>(pub A);",
        "#[cfg(test)]\nmod tests { fn go() -> super::Cmd { super::Cmd::Go } }",
    ] {
        assert!(items(none).is_empty(), "{none}: {:?}", items(none));
    }
    for one in [
        "pub fn tell(p: u8) -> u8 { drop(Cmd::Look { p }); p }",
        "use self::Cmd as Ask;",
        "type Ask = Cmd;",
        "pub type Asks = Vec<Cmd>;",
        "pub trait Asker { type Ask; }\npub struct Looker;\nimpl Asker for Looker { type Ask = Cmd; }",
        "pub trait Asker { type Ask = Out; }",
        "pub const LOOK: fn(u8, bool) -> Option<Cmd> = |p, l| l.then_some(Cmd::Look { p });",
        "pub static GO: Cmd = Cmd::Go;",
        "pub struct Looker;\nimpl Looker { pub const LOOK: Option<Cmd> = None; }",
        "pub trait Asker { const GO: Out = Out::Done; }",
        "pub struct Ask<A = Cmd>(pub A);",
        "pub struct Counter { n: u8 }\nimpl Counter { pub fn update(&mut self) { self.n += 1; } }",
        "pub struct Counter { n: u8 }\npub fn update(c: &mut Counter) { c.n += 1; }",
        "pub fn ask() -> Cmd { Cmd::Go }",
        "pub fn ask() -> Option<Vec<Out>> { None }",
        "pub fn ask(out: &mut Vec<Out>) { drop(out); }",
        "pub fn tell(n: u8) -> u8 { drop(Cmd::Go); n }",
        "pub fn tell(n: u8) -> u8 { drop(crate::core::shared::Cmd::Go); n }",
        "impl Cmd { pub fn go() -> Self { Self::Go } }",
        "pub trait Ask { fn ask(&self) -> Cmd { Cmd::Go } }",
    ] {
        assert_eq!(items(one).len(), 1, "{one}: {:?}", items(one));
    }
}
