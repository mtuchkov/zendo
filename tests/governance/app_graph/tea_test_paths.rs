//! The TEA key of the paths of the tests into the core (plan of issue #188, decision D1): the unit
//! tests of `src/runtime` and the integration tests of `tests/` drive the app as the user does,
//! through the messages and the keys, and read the model through the queries (CORE-3). The rule
//! is the one of `tea_runtime_past_update`; phase 3 of the structural refactor drives the key to 0.

use std::fs;
use std::path::{Path, PathBuf};

use syn::visit::Visit;

use super::nodes::{Index, Source};
use super::tea_paths::{Found, Seam, collect, in_test, listed};
use super::{Graph, Item, top};
use crate::core_update::{self, cells};

/// The fix of an item of the key.
const FIX: &str = "send the message or press the key of the user, and read the model through a query that changes nothing (CORE-3)";

/// The names that the `use` items of an integration test bring from zendo, at any depth of the
/// file: each name with its path from `crate`, with no `crate`; a glob is the name `*` with its
/// module.
fn zendo_uses(file: &syn::File) -> Vec<(String, Option<Vec<String>>)> {
    #[derive(Default)]
    struct Uses(Vec<syn::Item>);
    impl<'ast> Visit<'ast> for Uses {
        fn visit_item_use(&mut self, used: &'ast syn::ItemUse) {
            let syn::UseTree::Path(root) = &used.tree else {
                return;
            };
            if root.ident == "zendo" {
                let mut root = root.clone();
                root.ident = syn::Ident::new("crate", root.ident.span());
                let mut used = used.clone();
                used.tree = syn::UseTree::Path(root);
                self.0.push(syn::Item::Use(used));
            }
        }
    }
    let mut uses = Uses::default();
    uses.visit_file(file);
    let file = syn::File {
        shebang: None,
        attrs: Vec::new(),
        items: uses.0,
    };
    cells::uses_of(&file, &[])
}

/// The node that a path of an integration test names: a path of `zendo`, or of a name or a glob
/// that a `use` of zendo brings. `crate`, `self` and `super` name the test program, not zendo.
fn in_program(
    index: &Index,
    uses: &[(String, Option<Vec<String>>)],
    path: &[String],
) -> Option<usize> {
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

/// CORE-3: the paths of the unit tests of `src/runtime` and of the integration tests of `tests/`
/// into the core past the seam, as `tea_runtime_past_update` counts them in the program of the
/// runtime, each distinct path of a file at its first line.
pub fn tests_past_update(graph: &Graph, index: &Index, seam: &Seam, tests: &[Source]) -> Vec<Item> {
    let mut found = Found::new();
    for test in tests.iter().filter(|t| top(&t.module) == "runtime") {
        let uses = cells::uses_of(&test.tree, &test.module);
        let resolve = |_: &[String], path: &[String]| in_test(index, test, &uses, path);
        collect(graph, seam, test, &resolve, &mut found);
    }
    for test in tests.iter().filter(|t| top(&t.module) == "tests") {
        let uses = zendo_uses(&test.tree);
        let resolve = |_: &[String], path: &[String]| in_program(index, &uses, path);
        collect(graph, seam, test, &resolve, &mut found);
    }
    listed(found, FIX)
}

/// The files of `dir` and of its folders that `keep` keeps, sorted.
pub fn files_in(dir: &Path, keep: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    fn walk(dir: &Path, keep: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
        for path in fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
            if path.is_dir() {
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
