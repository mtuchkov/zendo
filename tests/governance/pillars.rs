//! The pillars of the core (ADR 0045, docs/zendo/internals/pillars.md) as the checks of the
//! components see them. A pillar is a folder of `src/core` with a `mod.rs`, but the root (`app`,
//! `ui`) and `shared`. Each module that the `mod.rs` of a pillar declares with a visibility
//! (`pub mod music;`, `pub(super) mod copies;`) is a component of its own, named as its module; a
//! private module (`mod asks;`) is a part of the group of the pillar, the component named as the
//! pillar. So the move of a component into its pillar keeps its name in the graph and in the
//! baselines.

use crate::core_update::of_tests;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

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

/// The modules that `file` declares with a visibility, but a module of the unit tests.
fn declared(file: &syn::File) -> BTreeSet<String> {
    let visible = |item: &syn::Item| match item {
        syn::Item::Mod(m)
            if !matches!(m.vis, syn::Visibility::Inherited) && !of_tests(&m.attrs) =>
        {
            Some(m.ident.to_string())
        }
        _ => None,
    };
    file.items.iter().filter_map(visible).collect()
}

// COMP-1: the checks name a child of a pillar by its module alone, so no two components of the
// core have one name: no child of a pillar is named as a module of `src/core` or as a child of
// another pillar.
#[test]
fn each_child_of_a_pillar_has_a_name_of_its_own() {
    let top: BTreeSet<String> = fs::read_dir("src/core")
        .unwrap()
        .flatten()
        .filter_map(|e| Some(e.path().file_stem()?.to_string_lossy().into_owned()))
        .collect();
    let mut seen = BTreeSet::new();
    let twice: Vec<&String> = children()
        .values()
        .flatten()
        .filter(|child| top.contains(*child) || !seen.insert(*child))
        .collect();
    assert!(
        twice.is_empty(),
        "these children of a pillar have the name of another module of the core: {twice:?}"
    );
}
