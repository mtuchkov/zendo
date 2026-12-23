//! The pillars of the core (ADR 0045, docs/zendo/internals/pillars.md) as the checks of the
//! components see them. A pillar is a folder of `src/core` with a `mod.rs`, but the root (`app`,
//! `ui`) and `shared`. Each module that the `mod.rs` of a pillar declares with `pub` or a
//! restricted visibility other than `self` (`pub(in crate::core::media) mod music;`,
//! `pub(super)`, `pub(crate)`, `pub`) is a component of its own, named as its module; a module
//! with no visibility or with `pub(self)` (`mod asks;`) is a part of the group of the pillar, the
//! component named as the pillar. So the move of a component into its pillar keeps its name in
//! the graph and in the baselines. A child with a folder that has a `mod.rs` (`look` in
//! `screen`) is a group too, by the same rule: each module that its `mod.rs` declares visibly is
//! a component of its own (`fonts`, `picker`), the others are parts of the group. A pillar with no
//! group (Screen and input, ADR 0048 rule 3) is a component with no model.
//!
//! The convention: the `mod.rs` of a pillar declares each child component
//! `pub(in crate::core::<pillar>) mod x;`, what the term "Visible outside a pillar" of the
//! specification asks for an item that only the pillar uses, or wider where code outside the
//! pillar names it. rustc takes `pub(in crate::core::<pillar>)` there as private; the checks keep
//! it a component on purpose, as the mark of a child. `a_pillar_declares_each_component_visibly`
//! fails on a module with no visibility or with `pub(self)` that defines a model. A child sits
//! under the module of the group, so Rust lets it see the private items and fields of the group;
//! only the path check of COMP-2 (`component_neighbors` of `core_source`, where a path into the
//! pillar outside a child names the group, a parent) stops a child from using them.

use crate::core_update::{Models, of_tests, sources};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::iter;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use syn::visit::Visit;

/// The folders of `src/core` with a `mod.rs` that are no pillar.
const NO_PILLAR: [&str; 3] = ["app", "ui", "shared"];

/// Each group of the core with its child components, by its name: each pillar, and each child of a
/// group with a folder that has a `mod.rs` (`look` in `screen`).
pub fn children() -> &'static BTreeMap<String, BTreeSet<String>> {
    static CHILDREN: OnceLock<BTreeMap<String, BTreeSet<String>>> = OnceLock::new();
    CHILDREN.get_or_init(|| of_the_core(Path::new("src/core")))
}

/// True when `child` is a component of its own in the group `pillar`.
pub fn is_child(pillar: &str, child: &str) -> bool {
    children().get(pillar).is_some_and(|c| c.contains(child))
}

/// The component of a module of the core, given by its names after `core`: a child of a pillar
/// (`media`, `music`, `model` gives `music`) or of a group in it (`screen`, `look`, `fonts` gives
/// `fonts`), else its first name.
pub fn component_in_core(names: &[String]) -> Option<&str> {
    component_in(children(), names)
}

/// `component_in_core` with `pillars`, each group and its child components: the names go down
/// the groups while each next name is a child of the group before it.
pub fn component_in<'a>(
    pillars: &BTreeMap<String, BTreeSet<String>>,
    names: &'a [String],
) -> Option<&'a str> {
    let declares = |p: &String, c: &String| pillars.get(p).is_some_and(|kids| kids.contains(c));
    let (first, rest) = names.split_first()?;
    let down = rest.iter().scan(first, |group, name| {
        declares(group, name).then(|| {
            *group = name;
            name
        })
    });
    Some(down.last().unwrap_or(first))
}

/// The names after `core` of the module of the component `c`: the groups above it and `c` for a
/// child of a pillar (`media`, `music`; `screen`, `look`, `fonts`), else `c`.
pub fn module_of(c: &str) -> Vec<String> {
    module_in(children(), c)
}

/// `module_of` with `pillars`, each group and its child components.
pub fn module_in(pillars: &BTreeMap<String, BTreeSet<String>>, c: &str) -> Vec<String> {
    let group = pillars.iter().find(|(_, kids)| kids.contains(c));
    let above = group
        .map(|(g, _)| module_in(pillars, g))
        .unwrap_or_default();
    above.into_iter().chain([c.to_string()]).collect()
}

/// The groups of the folder `core` and the components that each declares.
fn of_the_core(core: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let declares = |dir: &PathBuf| declared(&mod_rs(dir));
    groups(core)
        .into_iter()
        .map(|(name, dir)| (name, declares(&dir)))
        .collect()
}

/// The groups of the folder `core`, each with its folder: the pillars, and in each group each
/// child with a folder that has a `mod.rs`.
fn groups(core: &Path) -> Vec<(String, PathBuf)> {
    let entries = fs::read_dir(core).expect("src/core is a folder");
    let pillars = entries.flatten().map(|entry| entry.path()).filter(|dir| {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        dir.join("mod.rs").is_file() && !NO_PILLAR.contains(&name.as_ref())
    });
    pillars
        .flat_map(|dir| {
            let name = dir.file_name().unwrap_or_default().to_string_lossy();
            group_and_inner(name.into_owned(), dir)
        })
        .collect()
}

/// The group `name` in the folder `dir`, and the groups among its children.
fn group_and_inner(name: String, dir: PathBuf) -> Vec<(String, PathBuf)> {
    let inner = declared(&mod_rs(&dir))
        .into_iter()
        .map(|kid| (dir.join(&kid), kid))
        .filter(|(folder, _)| folder.join("mod.rs").is_file())
        .flat_map(|(folder, kid)| group_and_inner(kid, folder));
    iter::once((name, dir.clone())).chain(inner).collect()
}

/// The parsed `mod.rs` of the folder `dir`.
fn mod_rs(dir: &Path) -> syn::File {
    let text = fs::read_to_string(dir.join("mod.rs")).unwrap();
    syn::parse_file(&text).unwrap()
}

/// The modules that `file` declares as child components (`outside`), but a module of the unit
/// tests.
pub fn declared(file: &syn::File) -> BTreeSet<String> {
    modules(file, true)
}

/// The modules that `file` declares as parts of its group (no visibility or `pub(self)`), but a
/// module of the unit tests.
pub fn parts(file: &syn::File) -> BTreeSet<String> {
    modules(file, false)
}

/// The modules that `file` declares, but a module of the unit tests: the child components
/// (`outside`), or the others.
fn modules(file: &syn::File, visible: bool) -> BTreeSet<String> {
    let of = |item: &syn::Item| match item {
        syn::Item::Mod(m) if outside(&m.vis) == visible && !of_tests(&m.attrs) => {
            Some(m.ident.to_string())
        }
        _ => None,
    };
    file.items.iter().filter_map(of).collect()
}

/// True for the visibility of a child component: `pub`, or restricted to a path other than
/// `self`; `pub(in crate::core::<pillar>)` counts though rustc takes it as private in the `mod.rs`
/// of the pillar.
fn outside(vis: &syn::Visibility) -> bool {
    match vis {
        syn::Visibility::Inherited => false,
        syn::Visibility::Restricted(r) => !r.path.is_ident("self"),
        syn::Visibility::Public(_) => true,
    }
}

/// The modules of each group of a pillar with no visibility or `pub(self)` that define a model (a
/// type with an `update`, MODEL-1), with the `mod.rs` that declares them.
fn hidden_components(core: &Path) -> Vec<String> {
    groups(core)
        .into_iter()
        .flat_map(|(_, dir)| {
            let private = parts(&mod_rs(&dir));
            private
                .into_iter()
                .filter(|m| defines_a_model(&dir, m))
                .map(|m| format!("{}: mod {m}", dir.join("mod.rs").display()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// True when the files of the module `m` of the folder `dir` define a type that has an `update`.
fn defines_a_model(dir: &Path, m: &str) -> bool {
    let mut files = vec![dir.join(format!("{m}.rs"))];
    if dir.join(m).is_dir() {
        sources(&dir.join(m), &mut files);
    }
    let trees: Vec<syn::File> = files
        .iter()
        .filter_map(|f| fs::read_to_string(f).ok())
        .filter_map(|text| syn::parse_file(&text).ok())
        .collect();
    let mut models = Models::default();
    trees.iter().for_each(|tree| models.visit_file(tree));
    let defined = |tree: &syn::File| -> Vec<String> {
        let name = |item: &syn::Item| match item {
            syn::Item::Struct(s) => Some(s.ident.to_string()),
            syn::Item::Enum(e) => Some(e.ident.to_string()),
            _ => None,
        };
        tree.items.iter().filter_map(name).collect()
    };
    trees
        .iter()
        .flat_map(defined)
        .any(|t| models.found.contains(&t))
}

#[path = "pillars_tests.rs"]
mod tests;
