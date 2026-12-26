//! The pillars of the core (ADR 0045, docs/zendo/internals/pillars.md) as the graph of the app
//! sees them. A pillar is a folder of `src/core` with a `mod.rs`, but the root (`app`,
//! `ui`) and `shared`. Each module that the `mod.rs` of a pillar declares with `pub` or a
//! restricted visibility other than `self` (`pub(in crate::core::media) mod music;`,
//! `pub(super)`, `pub(crate)`, `pub`) and that defines a model (a type with an `update` in any file
//! of the group, MODEL-1) is a component of its own, named as its module; any other module (`mod
//! asks;`, or a visible module with no model) is a part of the group of the pillar, the component
//! named as the pillar. So the move of a component into its pillar keeps its name in the graph and
//! in the baselines. A child with a folder that has children of its own is a group too, by the same
//! rule, in either layout: `x/mod.rs` (`look` in `screen`: `fonts`, `picker`) or `x.rs` beside `x/`
//! (`library` in `docs`: `peek`; `nav`, `tabs`, `chat_input`). A pillar with no group (Screen and
//! input, Machine setup, ADR 0048 rule 3) is no component: its `mod.rs` only declares modules
//! (`only_declares`).
//!
//! The convention: the `mod.rs` of a pillar declares each child component
//! `pub(in crate::core::<pillar>) mod x;`, what the term "Visible outside a pillar" of the
//! specification asks for an item that only the pillar uses, or wider where code outside the
//! pillar names it. rustc takes `pub(in crate::core::<pillar>)` there as private; the graph keeps
//! it a component on purpose, as the mark of a child. A module with no visibility or with
//! `pub(self)` that defines a model is a part of the group for the graph: no check holds the
//! convention (a known limit of ADR 0050). A child sits under the module of the group, so Rust lets
//! it see the private items and fields of the group; review holds that a child does not use them
//! (COMP-2, ADR 0050).

use super::rust_files::{Models, of_tests, sources};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::{iter, slice};
use syn::visit::Visit;

/// The folders of `src/core` with a `mod.rs` that are no pillar.
const NO_PILLAR: [&str; 3] = ["app", "ui", "shared"];

/// Each group of the core with its child components, by its name: each pillar, and each child of a
/// group with children of its own, in either layout (`look` in `screen`, `library` in `docs`).
pub fn children() -> &'static BTreeMap<String, BTreeSet<String>> {
    static CHILDREN: OnceLock<BTreeMap<String, BTreeSet<String>>> = OnceLock::new();
    CHILDREN.get_or_init(|| of_the_core(Path::new("src/core")).unwrap_or_else(|e| panic!("{e}")))
}

/// The folders of `src/runtime` with a `mod.rs` that are no pillar.
const NO_RUNTIME_PILLAR: [&str; 1] = ["platform"];

/// The pillars of each layer, `core` and `runtime`, by their folder names: each folder of the layer
/// with a `mod.rs`, but the root and `shared` of the core and the platform of the runtime. The
/// folder is the place: no list names the pillar of a module (ADR 0045).
pub fn pillars() -> &'static BTreeMap<&'static str, BTreeSet<String>> {
    static PILLARS: OnceLock<BTreeMap<&'static str, BTreeSet<String>>> = OnceLock::new();
    PILLARS.get_or_init(|| {
        BTreeMap::from([
            ("core", folders(Path::new("src/core"), &NO_PILLAR)),
            (
                "runtime",
                folders(Path::new("src/runtime"), &NO_RUNTIME_PILLAR),
            ),
        ])
    })
}

/// The folders of `layer` with a `mod.rs`, but those of `no`: the one rule of a pillar folder, for
/// the pillars of each layer and for the groups of the core.
fn folders(layer: &Path, no: &[&str]) -> BTreeSet<String> {
    let entries = fs::read_dir(zendo_checks::at(layer)).expect("a layer of src is a folder");
    let dirs = entries.flatten().map(|entry| layer.join(entry.file_name()));
    let dirs = dirs.filter(|dir| zendo_checks::at(dir.join("mod.rs")).is_file());
    let names = dirs.map(|dir| {
        dir.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    });
    names.filter(|name| !no.contains(&name.as_str())).collect()
}

/// The pillar of a module, given by its path from `crate`: `core::docs::tree` and
/// `runtime::docs::find` give `docs`; the root, `shared`, the platform and the other top modules
/// of `src/` give none.
pub fn pillar_of(module: &[String]) -> Option<&str> {
    let [layer, folder, ..] = module else {
        return None;
    };
    let ours = pillars().get(layer.as_str())?;
    ours.contains(folder).then_some(folder.as_str())
}

/// True for a module of the platform of the runtime (`runtime::platform` and the modules in it).
pub fn in_platform(module: &[String]) -> bool {
    matches!(module, [layer, folder, ..] if layer == "runtime" && folder == "platform")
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

/// The groups of the folder `core` and the components that each declares. The graph names a group
/// and a child by its module alone, so an error names two groups with one name, a name that is a
/// child of more than one group, the name of a group that is a child outside the folder of its
/// parent (also a child named as its own group or as a group above it), and a child named as a
/// module of the root of `core`.
fn of_the_core(core: &Path) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let found: Vec<(String, PathBuf, BTreeSet<String>)> = groups(core)
        .into_iter()
        .map(|(name, dir)| {
            let kids = kids_of(&dir);
            (name, dir, kids)
        })
        .collect();
    let folders = found
        .iter()
        .try_fold(BTreeMap::new(), |mut folders, (name, dir, _)| match folders
            .insert(name.as_str(), dir)
        {
            Some(other) => Err(format!(
                "two groups have the name `{name}`: {} and {}",
                other.display(),
                dir.display()
            )),
            None => Ok(folders),
        })?;
    let kids: Vec<(&String, &PathBuf)> = found
        .iter()
        .flat_map(|(_, dir, kids)| kids.iter().map(move |kid| (kid, dir)))
        .collect();
    groups_in_place(&kids, &folders)?;
    one_group_each(&kids)?;
    no_root_names(core, &kids)?;
    Ok(found
        .into_iter()
        .map(|(name, _, kids)| (name, kids))
        .collect())
}

/// An error for a child in `kids`, a group too, with the name of a module that the `mod.rs` of
/// `core` declares (`app`, `ui`, `ending`): the graph would take the one for the other. A child
/// named as a pillar fails `groups_in_place` before.
fn no_root_names(core: &Path, kids: &[(&String, &PathBuf)]) -> Result<(), String> {
    let root = fs::read_to_string(zendo_checks::at(core.join("mod.rs"))).unwrap_or_default();
    let root = syn::parse_file(&root).expect("the mod.rs of the core parses");
    let names: BTreeSet<String> = declared(&root).into_iter().chain(parts(&root)).collect();
    let clash = kids.iter().find(|(kid, _)| names.contains(*kid));
    clash.map_or(Ok(()), |(kid, dir)| {
        Err(format!(
            "the child `{kid}` of {} has the name of a module of the root of {}",
            dir.display(),
            core.display()
        ))
    })
}

/// An error for a name that is a child of more than one group, of the folders in `kids`.
fn one_group_each(kids: &[(&String, &PathBuf)]) -> Result<(), String> {
    let mut seen: BTreeMap<&String, &PathBuf> = BTreeMap::new();
    kids.iter()
        .try_for_each(|(kid, dir)| match seen.insert(kid, dir) {
            Some(other) => Err(format!(
                "`{kid}` is a child of more than one group: {} and {}",
                other.display(),
                dir.display()
            )),
            None => Ok(()),
        })
}

/// An error for a child of the folder `dir` in `kids` with the name of a group whose folder is not
/// `dir/<name>`: a pillar, a group elsewhere, its own group or a group above it.
fn groups_in_place(
    kids: &[(&String, &PathBuf)],
    folders: &BTreeMap<&str, &PathBuf>,
) -> Result<(), String> {
    let misplaced = kids.iter().find_map(|(kid, dir)| {
        let group = folders.get(kid.as_str())?;
        (dir.join(kid.as_str()) != **group).then_some((kid, dir, group))
    });
    misplaced.map_or(Ok(()), |(kid, dir, group)| {
        Err(format!(
            "the child `{kid}` of {} has the name of the group {}, which is no child of that \
             folder",
            dir.display(),
            group.display()
        ))
    })
}

/// The groups of the folder `core`, each with its folder: the pillars, and in each group each
/// child with a folder that has child components of its own, in either layout (`x/mod.rs`, or
/// `x.rs` beside `x/`).
fn groups(core: &Path) -> Vec<(String, PathBuf)> {
    folders(core, &NO_PILLAR)
        .into_iter()
        .flat_map(|name| {
            let dir = core.join(&name);
            group_and_inner(name, dir)
        })
        .collect()
}

/// The group `name` in the folder `dir`, and the groups among its children.
fn group_and_inner(name: String, dir: PathBuf) -> Vec<(String, PathBuf)> {
    let inner = kids_of(&dir)
        .into_iter()
        .map(|kid| (dir.join(&kid), kid))
        .filter(|(folder, _)| {
            zendo_checks::at(folder).is_dir() && zendo_checks::at(main_file(folder)).is_file()
        })
        .filter(|(folder, _)| !kids_of(folder).is_empty())
        .flat_map(|(folder, kid)| group_and_inner(kid, folder));
    iter::once((name, dir.clone())).chain(inner).collect()
}

/// The file that declares the modules of the group in the folder `dir`: `dir/mod.rs`, or the file
/// `dir.rs` beside the folder.
pub fn main_file(dir: &Path) -> PathBuf {
    let mod_rs = dir.join("mod.rs");
    if zendo_checks::at(&mod_rs).is_file() {
        mod_rs
    } else {
        dir.with_extension("rs")
    }
}

/// The child components of the group in the folder `dir`: the modules that its main file declares
/// visibly (`declared`) and that define a model, a type with an `update` in any file of the group
/// (MODEL-1). A visible module with no model is a part of the group.
fn kids_of(dir: &Path) -> BTreeSet<String> {
    let main = main_file(dir);
    let mut all = vec![main.clone()];
    sources(dir, &mut all);
    let models = models_of(&trees(&all));
    let holds = |m: &String| defined(&trees(&module_files(dir, m))).any(|t| models.contains(&t));
    let declared = trees(slice::from_ref(&main))
        .first()
        .map(declared)
        .unwrap_or_default();
    declared.into_iter().filter(holds).collect()
}

/// True for a file that only declares and re-exports modules, as the `mod.rs` of a pillar with no
/// group (ADR 0048 rule 3): a component whose files all do so is no component. An inline module
/// (`mod x { … }`) holds code, so it is no declaration.
pub fn only_declares(tree: &syn::File) -> bool {
    let declares = |item: &syn::Item| {
        matches!(
            item,
            syn::Item::Mod(syn::ItemMod { content: None, .. }) | syn::Item::Use(_)
        )
    };
    tree.items.iter().all(declares)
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

/// The files of the module `m` of the folder `dir`: `m.rs` and the files of `m/`.
fn module_files(dir: &Path, m: &str) -> Vec<PathBuf> {
    let mut files = vec![dir.join(format!("{m}.rs"))];
    if zendo_checks::at(dir.join(m)).is_dir() {
        sources(&dir.join(m), &mut files);
    }
    files
}

/// The parsed files of `files` that exist.
fn trees(files: &[PathBuf]) -> Vec<syn::File> {
    files
        .iter()
        .filter_map(|f| fs::read_to_string(zendo_checks::at(f)).ok())
        .filter_map(|text| syn::parse_file(&text).ok())
        .collect()
}

/// The types that have an `update` in `trees` (MODEL-1).
fn models_of(trees: &[syn::File]) -> BTreeSet<String> {
    let mut models = Models::default();
    trees.iter().for_each(|tree| models.visit_file(tree));
    models.found.into_iter().collect()
}

/// The structs and enums that `trees` define at their top.
fn defined(trees: &[syn::File]) -> impl Iterator<Item = String> + '_ {
    let name = |item: &syn::Item| match item {
        syn::Item::Struct(s) => Some(s.ident.to_string()),
        syn::Item::Enum(e) => Some(e.ident.to_string()),
        _ => None,
    };
    trees
        .iter()
        .flat_map(move |tree| tree.items.iter().filter_map(name))
}

#[path = "pillars_tests.rs"]
mod tests;
