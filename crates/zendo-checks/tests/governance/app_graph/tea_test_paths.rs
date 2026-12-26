//! The TEA key of the calls of the tests into the core (plan of issue #188, decision D1 and
//! section 5): the unit tests of `src/runtime` and the integration tests of `tests/` drive the app
//! as the user does, through the messages and the keys, and read the model through the queries
//! (CORE-3). The key counts each call of a free function of the core past the seam of
//! `tea_runtime_past_update`; a type or a constant counts not. Phase 3 of the structural refactor
//! drives the key to 0.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::visit::{self, Visit};

use super::edges::Locals;
use super::nodes::{Index, Source, walk};
use super::tea_alone::in_test;
use super::tea_paths::{Count, Found, Resolve, Seam, collect, listed};
use super::{Graph, Item, top};
use crate::core_update::{self, cells};

/// The fix of an item of the key.
const FIX: &str = "send the message or press the key of the user, and read the model through a query that changes nothing (CORE-3)";

/// The names that a `use` brings, each with its path from `crate`, with no `crate`; a glob is the
/// name `*` with its module.
type Uses = Vec<(String, Option<Vec<String>>)>;

/// A `use` of zendo as the same `use` of `crate`; none for another `use`.
fn of_zendo(used: &syn::ItemUse) -> Option<syn::Item> {
    let syn::UseTree::Path(root) = &used.tree else {
        return None;
    };
    (root.ident == "zendo").then(|| {
        let mut root = root.clone();
        root.ident = syn::Ident::new("crate", root.ident.span());
        let mut used = used.clone();
        used.tree = syn::UseTree::Path(root);
        syn::Item::Use(used)
    })
}

/// The `use` items of zendo in the functions and the blocks of `item`; none for a module or a
/// `use`, which the walk gives with their module.
fn inner_uses(item: &syn::Item) -> Vec<syn::Item> {
    #[derive(Default)]
    struct Inner(Vec<syn::Item>);
    impl<'ast> Visit<'ast> for Inner {
        fn visit_item_use(&mut self, used: &'ast syn::ItemUse) {
            self.0.extend(of_zendo(used));
        }
        fn visit_item_mod(&mut self, _: &'ast syn::ItemMod) {}
    }
    let mut inner = Inner::default();
    if !matches!(item, syn::Item::Mod(_) | syn::Item::Use(_)) {
        inner.visit_item(item);
    }
    inner.0
}

/// The `use` items of zendo of each module of the integration test `test`, by the module.
fn module_uses(test: &Source) -> BTreeMap<Vec<String>, Vec<syn::Item>> {
    let mut found: BTreeMap<Vec<String>, Vec<syn::Item>> = BTreeMap::new();
    walk(&test.tree.items, &test.module, &mut |item, module| {
        if let syn::Item::Use(used) = item {
            let uses = found.entry(module.to_vec()).or_default();
            uses.extend(of_zendo(used));
        }
    });
    found
}

/// The names that `items`, `use` items of `crate`, bring.
fn names(items: Vec<syn::Item>) -> Uses {
    let file = syn::File {
        shebang: None,
        attrs: Vec::new(),
        items,
    };
    cells::uses_of(&file, &[])
}

/// The functions that the macros of `item` call by a name alone, `f(…)`, each with its line; a
/// method (`.f(…)`), a part of a path (`a::f(…)`) and a local name are none. A module gives none:
/// the walk gives its items.
pub fn macro_calls(item: &syn::Item) -> Vec<(Vec<String>, usize)> {
    #[derive(Default)]
    struct Calls(Vec<(Vec<String>, usize)>);
    impl<'ast> Visit<'ast> for Calls {
        fn visit_macro(&mut self, mac: &'ast syn::Macro) {
            calls_in(mac.tokens.clone(), &mut self.0);
            visit::visit_macro(self, mac);
        }
    }
    if matches!(item, syn::Item::Mod(_)) {
        return Vec::new();
    }
    let (mut calls, mut locals) = (Calls::default(), Locals::default());
    calls.visit_item(item);
    locals.visit_item(item);
    calls.0.retain(|(path, _)| !locals.0.contains(&path[0]));
    calls.0
}

/// Into `out`: the names alone in `stream` and its groups that a group in parentheses follows.
fn calls_in(stream: TokenStream, out: &mut Vec<(Vec<String>, usize)>) {
    let trees: Vec<TokenTree> = stream.into_iter().collect();
    let joined = |i: usize| {
        let before = i.checked_sub(1).and_then(|b| trees.get(b));
        matches!(before, Some(TokenTree::Punct(p)) if matches!(p.as_char(), '.' | ':'))
    };
    let called = |i: usize| {
        let after = trees.get(i + 1);
        matches!(after, Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis)
    };
    for (i, tree) in trees.iter().enumerate() {
        match tree {
            TokenTree::Group(group) => calls_in(group.stream(), out),
            TokenTree::Ident(name)
                if called(i) && !joined(i) && name.to_string().starts_with(char::is_lowercase) =>
            {
                out.push((vec![name.to_string()], name.span().start().line));
            }
            _ => {}
        }
    }
}

/// The name of the item that `path` ends with: the last name of the path, or for a name alone the
/// name that its `use` brings, also behind a `use … as`.
fn named(uses: &Uses, path: &[String]) -> String {
    let used = match path {
        [name] => uses.iter().find(|(n, _)| n == name),
        _ => None,
    };
    let full = used.and_then(|(_, full)| full.as_ref()?.last());
    full.or(path.last()).cloned().unwrap_or_default()
}

/// The node that a path of an integration test names: a path of `zendo`, or of a name or a glob
/// that a `use` of zendo brings. `crate`, `self` and `super` name the test program, not zendo.
fn in_program(index: &Index, uses: &Uses, path: &[String]) -> Option<usize> {
    let from = |module: &[String], rest: &[String]| {
        let full = ["crate"].iter().map(|s| s.to_string());
        let full: Vec<String> = full
            .chain(module.iter().cloned())
            .chain(rest.iter().cloned())
            .collect();
        index.resolve(&[], &full, None)
    };
    let first = path.first()?;
    if first == "zendo" {
        return index.resolve(&[], path, None);
    }
    match uses.iter().find(|(name, _)| name == first) {
        Some((_, full)) => from(full.as_ref()?, &path[1..]),
        None => uses
            .iter()
            .filter(|(name, _)| name == "*")
            .find_map(|(_, module)| from(module.as_ref()?, path)),
    }
}

/// CORE-3: the calls of the unit tests of `src/runtime` and of the integration tests of `tests/`
/// of free functions of the core past the seam, each distinct function of a file at its first
/// line. A `use` of an integration test holds in its module, or in its function.
pub fn tests_past_update(graph: &Graph, index: &Index, seam: &Seam, tests: &[Source]) -> Vec<Item> {
    let mut found = Found::new();
    for test in tests.iter().filter(|t| top(&t.module) == "runtime") {
        let uses = cells::uses_of(&test.tree, &test.module);
        let scope = |_: &syn::Item, _: &[String]| -> Box<Resolve<'_>> {
            Box::new(|path| Some((in_test(index, test, &uses, path)?, named(&uses, path))))
        };
        collect(graph, seam, Count::Calls, test, &scope, &mut found);
    }
    for test in tests.iter().filter(|t| top(&t.module) == "tests") {
        let modules = module_uses(test);
        let scope = |item: &syn::Item, module: &[String]| -> Box<Resolve<'_>> {
            let mut items = modules.get(module).cloned().unwrap_or_default();
            items.extend(inner_uses(item));
            let uses = names(items);
            Box::new(move |path| Some((in_program(index, &uses, path)?, named(&uses, path))))
        };
        collect(graph, seam, Count::Calls, test, &scope, &mut found);
    }
    listed(found, "call", FIX)
}

/// The files of `dir` and of its folders that `keep` keeps, sorted.
pub fn files_in(dir: &Path, keep: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    fn walk(dir: &Path, keep: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
        for path in fs::read_dir(zendo_checks::at(dir))
            .unwrap()
            .flatten()
            .map(|e| dir.join(e.file_name()))
        {
            if zendo_checks::at(&path).is_dir() {
                walk(&path, keep, out);
            } else if keep(&path) {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, keep, &mut files);
    files.sort();
    files
}

/// The integration test `file` of `tests/`, with its module from `tests`: `tests/chat/send.rs`
/// is `tests::chat::send`.
pub fn integration(file: &Path) -> Source {
    let parts = file.with_extension("");
    let module = parts.iter().map(|part| part.to_string_lossy().into_owned());
    Source {
        file: file.display().to_string(),
        module: module.filter(|part| part != "mod").collect(),
        tree: core_update::parse(file),
    }
}
