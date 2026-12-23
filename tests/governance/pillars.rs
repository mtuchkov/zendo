//! The pillars of the core (ADR 0045, docs/zendo/internals/pillars.md) as the checks of the
//! components see them. A pillar is a folder of `src/core` with a `mod.rs`, but the root (`app`,
//! `ui`) and `shared`. Each module that the `mod.rs` of a pillar declares visible outside it
//! (`pub mod music;`, `pub(super) mod copies;`, `pub(crate)`, `pub(in <path>)`) is a component of
//! its own, named as its module; a private module (`mod asks;`, and `pub(self) mod`, which rustc
//! takes as private) is a part of the group of the pillar, the component named as the pillar. So
//! the move of a component into its pillar keeps its name in the graph and in the baselines.
//!
//! The convention: the `mod.rs` of a pillar declares each child component `pub(super)` or wider;
//! `a_pillar_declares_each_component_visibly` fails on a private module that defines a model. A
//! child sits under the module of the group, so Rust lets it see the private items and fields of
//! the group; only the path check of COMP-2 (`component_neighbors` of `core_source`, where a path
//! into the pillar outside a child names the group, a parent) stops a child from using them.

use crate::core_update::{Models, of_tests, sources};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use syn::visit::Visit;

/// The folders of `src/core` with a `mod.rs` that are no pillar.
const NO_PILLAR: [&str; 3] = ["app", "ui", "shared"];

/// Each pillar of the core with its child components.
pub fn children() -> &'static BTreeMap<String, BTreeSet<String>> {
    static CHILDREN: OnceLock<BTreeMap<String, BTreeSet<String>>> = OnceLock::new();
    CHILDREN.get_or_init(|| of_the_core(Path::new("src/core")))
}

/// True when `child` is a component of its own in the pillar `pillar`.
pub fn is_child(pillar: &str, child: &str) -> bool {
    children().get(pillar).is_some_and(|c| c.contains(child))
}

/// The component of a module of the core, given by its names after `core`: a child of a pillar
/// (`media`, `music`, `model` gives `music`), else its first name.
pub fn component_in_core(names: &[String]) -> Option<&str> {
    match names {
        [pillar, child, ..] if is_child(pillar, child) => Some(child),
        [first, ..] => Some(first),
        [] => None,
    }
}

/// The names after `core` of the module of the component `c`: the pillar and `c` for a child of
/// a pillar (`media`, `music`), else `c`.
pub fn module_of(c: &str) -> Vec<String> {
    let pillar = children().iter().find(|(_, kids)| kids.contains(c));
    let pillar = pillar.map(|(p, _)| p.clone());
    pillar.into_iter().chain([c.to_string()]).collect()
}

/// The pillars of the folder `core` and the components that each declares.
fn of_the_core(core: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let entries = fs::read_dir(core).expect("src/core is a folder");
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|dir| dir.join("mod.rs").is_file())
        .filter_map(|dir| {
            let name = dir.file_name()?.to_string_lossy().into_owned();
            (!NO_PILLAR.contains(&name.as_str())).then(|| {
                let text = fs::read_to_string(dir.join("mod.rs")).unwrap();
                (name, declared(&syn::parse_file(&text).unwrap()))
            })
        })
        .collect()
}

/// The modules that `file` declares visible outside it, but a module of the unit tests.
pub fn declared(file: &syn::File) -> BTreeSet<String> {
    modules(file, true)
}

/// The modules that `file` declares, but a module of the unit tests: the visible ones, or the
/// private ones.
fn modules(file: &syn::File, visible: bool) -> BTreeSet<String> {
    let of = |item: &syn::Item| match item {
        syn::Item::Mod(m) if outside(&m.vis) == visible && !of_tests(&m.attrs) => {
            Some(m.ident.to_string())
        }
        _ => None,
    };
    file.items.iter().filter_map(of).collect()
}

/// True for a visibility that reaches outside the module: not private, not `pub(self)` and not
/// `pub(in self)`.
fn outside(vis: &syn::Visibility) -> bool {
    match vis {
        syn::Visibility::Inherited => false,
        syn::Visibility::Restricted(r) => !r.path.is_ident("self"),
        syn::Visibility::Public(_) => true,
    }
}

/// The private modules of each pillar that define a model (a type with an `update`, MODEL-1), with
/// the `mod.rs` that declares them.
fn hidden_components(core: &Path) -> Vec<String> {
    let pillars = fs::read_dir(core).expect("src/core is a folder").flatten();
    let pillars = pillars.map(|entry| entry.path()).filter(|dir| {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        dir.join("mod.rs").is_file() && !NO_PILLAR.contains(&name.as_ref())
    });
    pillars
        .flat_map(|dir| {
            let text = fs::read_to_string(dir.join("mod.rs")).unwrap();
            let private = modules(&syn::parse_file(&text).unwrap(), false);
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
