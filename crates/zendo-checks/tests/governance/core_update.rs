//! MODEL-3: only `update` changes the model of a component of the core. A function with any
//! `pub` that gets or gives a `&mut` to a model of a component, other than its `update` (a method
//! of the model or a free function of its module with that name), and a field of a model that is
//! not private, let code outside the component change it. Their number is the
//! baseline `model_changers` of tests/core-baseline.toml during the move (ADR 0028); it only goes
//! down.

use std::path::{Path, PathBuf};

use crate::app_graph;
use crate::core_source::paths;
use crate::pillars;
use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, iter};
use syn::ext::IdentExt;
use syn::visit;
use syn::visit::Visit;
use zendo_test_support::test_folder;

#[path = "core_update/cells.rs"]
pub(crate) mod cells;
#[path = "core_update/doors.rs"]
mod doors;
#[path = "core_update/root.rs"]
mod root;

/// The models inside the model of a component that count as models of their own, though no
/// `update` names them: the laid rows of a thread and the limit of their memory (review W52X-8).
/// `Thread` is not in the list: the view and the tests read its 12 fields that are not private,
/// and tests call its `push` (13 more changers; plan S13a, step 3).
const INNER_MODELS: [&str; 2] = ["Laid", "Memory"];

/// The modules of the core that are no component: the parents and the shared types. A pillar
/// group (`agent`) or a child of a pillar (`jobs`) of the list stays out too.
const NOT_COMPONENTS: [&str; 5] = ["mod", "agent", "docs", "jobs", "shared"];

pub(crate) fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(zendo_checks::at(dir)).unwrap().flatten() {
        let path = dir.join(entry.file_name());
        if zendo_checks::at(&path).is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs")
            && !path.to_string_lossy().ends_with("_tests.rs")
        {
            out.push(path);
        }
    }
}

/// Each component of the core with its module after `core` and its files, the main file first:
/// `src/core/<name>.rs` and the files of its folder, and the components of the pillars.
fn components() -> Vec<(Vec<String>, Vec<PathBuf>)> {
    let core = Path::new("src/core");
    let mut names: Vec<String> = fs::read_dir(zendo_checks::at(core))
        .unwrap()
        .flatten()
        .map(|entry| core.join(entry.file_name()))
        .filter(|path| path.extension().is_some_and(|x| x == "rs"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .filter(|name| !name.ends_with("_tests") && !NOT_COMPONENTS.contains(&name.as_str()))
        .collect();
    names.sort();
    // A file that a component includes with `#[path]` is a part of it, not a component of its
    // own.
    let included = |name: &String| {
        names.iter().any(|other| {
            other != name
                && fs::read_to_string(zendo_checks::at(core.join(format!("{other}.rs"))))
                    .unwrap()
                    .contains(&format!("#[path = \"{name}.rs\"]"))
        })
    };
    let parts: Vec<String> = names
        .iter()
        .filter(|name| included(name))
        .cloned()
        .collect();
    names
        .iter()
        .filter(|name| !parts.contains(name))
        .map(|name| {
            let mut files = vec![core.join(format!("{name}.rs"))];
            files.extend(
                parts
                    .iter()
                    .filter(|part| {
                        fs::read_to_string(zendo_checks::at(core.join(format!("{name}.rs"))))
                            .unwrap()
                            .contains(&format!("#[path = \"{part}.rs\"]"))
                    })
                    .map(|part| core.join(format!("{part}.rs"))),
            );
            if zendo_checks::at(core.join(name)).is_dir() {
                sources(&core.join(name), &mut files);
            }
            (vec![name.clone()], files)
        })
        .chain(of_the_pillars(core))
        .collect()
}

/// The components of the pillars (`crate::pillars`): each group, its main file (`x/mod.rs`, or
/// `x.rs` beside `x/`) and the files of its private modules, and each child that is no group, its
/// file, the files that it includes with `#[path]` and the files of its folder; but the parents of
/// `NOT_COMPONENTS` and a pillar with no group, whose files only declare modules
/// (`pillars::only_declares`). A group in a pillar (`look` in `screen`) is a group of its own.
fn of_the_pillars(core: &Path) -> Vec<(Vec<String>, Vec<PathBuf>)> {
    let groups = pillars::children();
    groups
        .iter()
        .flat_map(|(g, kids)| {
            let module = pillars::module_of(g);
            let folder = module.iter().fold(core.to_path_buf(), |at, m| at.join(m));
            let children: Vec<_> = kids.iter().map(|c| child(&module, &folder, c)).collect();
            let mut all = Vec::new();
            sources(&folder, &mut all);
            let main = pillars::main_file(&folder);
            let of_a_child = |f: &PathBuf| children.iter().any(|(_, files)| files.contains(f));
            let parts = all.into_iter().filter(|f| f != &main && !of_a_child(f));
            let group = (module, iter::once(main.clone()).chain(parts).collect());
            let of_a_group = |m: &Vec<String>| m.last().is_some_and(|c| groups.contains_key(c));
            iter::once(group).chain(children.into_iter().filter(move |(m, _)| !of_a_group(m)))
        })
        .filter(|(module, files)| {
            let declares_only = files.iter().all(|f| pillars::only_declares(&parse(f)));
            !declares_only
                && !module
                    .last()
                    .is_some_and(|m| NOT_COMPONENTS.contains(&m.as_str()))
        })
        .collect()
}

/// The child `c` of the group of the module `group` in `folder`: its module, and its file or the
/// `mod.rs` of its folder first, then the files that it includes with `#[path]` beside it (`at.rs`
/// of `composer`), then the files of its folder.
fn child(group: &[String], folder: &Path, c: &str) -> (Vec<String>, Vec<PathBuf>) {
    let inner = folder.join(c);
    let file = folder.join(format!("{c}.rs"));
    let main = if zendo_checks::at(&file).is_file() {
        file
    } else {
        inner.join("mod.rs")
    };
    let mut inside = Vec::new();
    if zendo_checks::at(&inner).is_dir() {
        sources(&inner, &mut inside);
    }
    inside.retain(|f| f != &main);
    let module = group.iter().cloned().chain([c.to_string()]).collect();
    (
        module,
        [vec![main.clone()], included(&main), inside].concat(),
    )
}

/// The files that `file` includes with `#[path = "…"]` from its folder, and the files that these
/// include, but the unit tests (`*_tests.rs`).
fn included(file: &Path) -> Vec<PathBuf> {
    let text = fs::read_to_string(zendo_checks::at(file)).unwrap_or_default();
    let dir = file.parent().unwrap_or(Path::new("."));
    let named = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("#[path = \""))
        .filter_map(|rest| rest.split_once('"').map(|(name, _)| dir.join(name)))
        .filter(|path| {
            zendo_checks::at(path).is_file() && !path.to_string_lossy().ends_with("_tests.rs")
        });
    named
        .flat_map(|path| iter::once(path.clone()).chain(included(&path)))
        .collect()
}

/// An item that exists only in the tests (`#[cfg(test)]`), or also under the feature `testing` of
/// a crate, which only a dev-dependency turns on (`#[cfg(any(test, feature = "testing"))]`, ADR
/// 0049): it is no way into a model of the program (MODEL-3, COMP-11; plan 8.3).
pub(crate) fn of_tests(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr.meta.require_list().is_ok_and(|list| {
                let args = list.tokens.to_string().replace(' ', "");
                args == "test" || args == "any(test,feature=\"testing\")"
            })
    })
}

pub(crate) fn parse(file: &Path) -> syn::File {
    syn::parse_file(&fs::read_to_string(zendo_checks::at(file)).unwrap()).unwrap()
}

pub(crate) fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(named) => named
            .path
            .segments
            .last()
            .map(|segment| segment.ident.unraw().to_string()),
        _ => None,
    }
}

/// The model in a parameter of a free `update`: `Option<Hold>` and `Box<Hold>` hold `Hold`.
fn model_name(ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(named) = ty else {
        return None;
    };
    let last = named.path.segments.last()?;
    let inner = match &last.arguments {
        syn::PathArguments::AngleBracketed(args)
            if ["Option", "Box"].contains(&last.ident.to_string().as_str()) =>
        {
            args.args.iter().find_map(|a| {
                if let syn::GenericArgument::Type(t) = a {
                    Some(t)
                } else {
                    None
                }
            })
        }
        _ => None,
    };
    inner.map_or_else(|| type_name(ty), model_name)
}

/// True if a parameter of the function is a message: its type is `Msg` or ends with `Msg`, with
/// or without a reference.
fn takes_a_message(signature: &syn::Signature) -> bool {
    let name = |ty: &syn::Type| match ty {
        syn::Type::Reference(reference) => type_name(&reference.elem),
        other => type_name(other),
    };
    signature.inputs.iter().any(|input| matches!(input, syn::FnArg::Typed(typed) if name(&typed.ty).is_some_and(|name| name.ends_with("Msg"))))
}

/// The models of the files: each type that has a method `update`.
#[derive(Default)]
pub(crate) struct Models {
    pub(crate) found: Vec<String>,
}

impl<'ast> Visit<'ast> for Models {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let has_update = item.items.iter().any(
            |inner| matches!(inner, syn::ImplItem::Fn(function) if function.sig.ident == "update"),
        );
        self.found
            .extend(type_name(&item.self_ty).filter(|_| item.trait_.is_none() && has_update));
    }

    // A free `update(model: &mut Model, msg)` names its model in its first parameter.
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        let first = function
            .sig
            .inputs
            .first()
            .filter(|_| function.sig.ident == "update");
        if let Some(syn::FnArg::Typed(typed)) = first
            && let syn::Type::Reference(reference) = &*typed.ty
            && reference.mutability.is_some()
        {
            self.found.extend(model_name(&reference.elem));
        }
    }
}

/// True if a type gives a `&mut` to a model, alone or inside a different type: `&mut Board`,
/// `Option<&mut Board>`, `&mut [Tile]`.
struct ToAModel<'m> {
    models: &'m [String],
    /// `Self` is a model in the `impl` of a model, and can be one in a trait.
    self_is_a_model: bool,
    behind_mut: usize,
    found: bool,
}

impl<'ast> Visit<'ast> for ToAModel<'_> {
    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        let mutable = usize::from(reference.mutability.is_some());
        self.behind_mut += mutable;
        visit::visit_type_reference(self, reference);
        self.behind_mut -= mutable;
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let name = path
            .segments
            .last()
            .map(|segment| segment.ident.unraw().to_string())
            .unwrap_or_default();
        let is_a_model = self.models.contains(&name) || (name == "Self" && self.self_is_a_model);
        self.found |= self.behind_mut > 0 && is_a_model;
        visit::visit_path(self, path);
    }
}

/// The functions and the fields of a component that let code outside its file change a model.
struct Changers<'m> {
    models: &'m [String],
    found: Vec<String>,
    /// A method of a trait can be called where the trait is seen, with no `pub` of its own.
    in_a_trait: bool,
    /// In the own `impl` of a model: the place of `update`.
    in_a_model: bool,
    /// In any `impl` block.
    in_an_impl: bool,
    /// The file is in the folder of its component: its parent module is in the component.
    in_folder: bool,
    /// The module of the component: only code under it is inside the component.
    home: Vec<String>,
    /// The files of the home hold root functions, which are the code outside: a `pub(in <home>)`
    /// reaches them (S13B-3).
    open_home: bool,
    self_is_a_model: bool,
}

impl Changers<'_> {
    fn changes_a_model(&self, signature: &syn::Signature) -> bool {
        let mut to_a_model = ToAModel {
            models: self.models,
            self_is_a_model: self.self_is_a_model,
            behind_mut: 0,
            found: false,
        };
        for input in &signature.inputs {
            match input {
                syn::FnArg::Receiver(receiver) => to_a_model.visit_type(&receiver.ty),
                syn::FnArg::Typed(typed) => to_a_model.visit_type(&typed.ty),
            }
        }
        // A `&mut` to a model that the function gives back opens the model as well.
        if let syn::ReturnType::Type(_, ty) = &signature.output {
            to_a_model.visit_type(ty);
        }
        to_a_model.found
    }

    /// The visibility lets code outside the component reach it: any `pub` but `pub(super)` in
    /// a file of the folder of the component, whose parent module is the component itself, and
    /// `pub(in <home>)` when the home holds root functions.
    fn outside(&self, visibility: &syn::Visibility) -> bool {
        match visibility {
            syn::Visibility::Inherited => false,
            syn::Visibility::Restricted(r)
                if self.in_folder && (r.path.is_ident("super") || r.path.is_ident("self")) =>
            {
                false
            }
            // `pub(in crate::core::<component>)`: only the component sees it, unless the root
            // functions of its files see it too.
            syn::Visibility::Restricted(r) => {
                let path: Vec<String> = r
                    .path
                    .segments
                    .iter()
                    .map(|segment| segment.ident.to_string())
                    .collect();
                !path.starts_with(&self.home) || (self.open_home && path == self.home)
            }
            _ => true,
        }
    }

    fn check(&mut self, visibility: &syn::Visibility, signature: &syn::Signature) {
        let reachable = self.in_a_trait || self.outside(visibility);
        // The `update` of a model, as a method or as a free function of its component: the name
        // is the convention, and a function with any other name counts, whatever it takes. A
        // free `update` takes the message of the model as well (S13C-6).
        let is_the_update = signature.ident == "update"
            && (self.in_a_model || (!self.in_an_impl && takes_a_message(signature)));
        if reachable && !is_the_update && self.changes_a_model(signature) {
            self.found.push(format!("fn {}", signature.ident));
        }
    }
}

impl<'ast> Visit<'ast> for Changers<'_> {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let of_a_model = type_name(&item.self_ty).is_some_and(|name| self.models.contains(&name));
        let outer = (
            self.in_a_trait,
            self.in_a_model,
            self.self_is_a_model,
            self.in_an_impl,
        );
        (
            self.in_a_trait,
            self.in_a_model,
            self.self_is_a_model,
            self.in_an_impl,
        ) = (
            item.trait_.is_some(),
            item.trait_.is_none() && of_a_model,
            of_a_model,
            true,
        );
        visit::visit_item_impl(self, item);
        (
            self.in_a_trait,
            self.in_a_model,
            self.self_is_a_model,
            self.in_an_impl,
        ) = outer;
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        let outer = (self.in_a_trait, self.self_is_a_model);
        (self.in_a_trait, self.self_is_a_model) = (true, true);
        visit::visit_item_trait(self, item);
        (self.in_a_trait, self.self_is_a_model) = outer;
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        if !of_tests(&function.attrs) {
            self.check(&function.vis, &function.sig);
        }
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        if !of_tests(&function.attrs) {
            self.check(&function.vis, &function.sig);
        }
    }

    fn visit_trait_item_fn(&mut self, function: &'ast syn::TraitItemFn) {
        self.check(&syn::Visibility::Inherited, &function.sig);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let open: Vec<&syn::Field> = item
            .fields
            .iter()
            .filter(|field| self.outside(&field.vis))
            .collect();
        if self.models.iter().any(|model| item.ident == model) {
            self.found.extend(
                open.iter()
                    .map(|_| format!("a field of {} that is not private", item.ident)),
            );
        }
    }
}

/// The functions and the fields in `file` that let code outside its component change a model.
fn changers_of(
    file: &Path,
    models: &[String],
    (home, open_home): (Vec<String>, bool),
    in_folder: bool,
) -> Vec<String> {
    let mut changers = Changers {
        models,
        found: Vec::new(),
        in_a_trait: false,
        in_a_model: false,
        in_an_impl: false,
        in_folder,
        home,
        open_home,
        self_is_a_model: false,
    };
    changers.visit_file(&parse(file));
    changers.found
}

// MODEL-3: the check of the changers sees each child of a pillar as a component, with its home
// under the pillar and its folder (#363).
#[test]
fn the_children_of_a_pillar_are_components_of_their_own() {
    let all = components();
    let of = |module: &[&str]| {
        let module: Vec<String> = module.iter().map(|m| m.to_string()).collect();
        all.iter()
            .find(|(m, _)| *m == module)
            .map(|(_, files)| files.clone())
    };
    let music = of(&["media", "music"]).expect("the music is a component");
    assert_eq!(music[0], Path::new("src/core/media/music.rs"));
    assert!(music.contains(&Path::new("src/core/media/music/model.rs").to_path_buf()));
    let attention = of(&["media", "attention"]).expect("the attention is a component");
    assert_eq!(attention, [Path::new("src/core/media/attention.rs")]);
    let group = of(&["media"]).expect("the group of the pillar is a component");
    assert_eq!(group, [Path::new("src/core/media/mod.rs")]);
}

// MODEL-3 (#363): a group in a pillar (`look` in `screen`) is a component with its `mod.rs`, and
// each of its children is a component with its own file; a pillar with no group is no component:
// its `mod.rs` only declares modules (ADR 0048 rule 3).
#[test]
fn the_children_of_a_group_in_a_pillar_are_components_of_their_own() {
    let all = components();
    let of = |module: &[&str]| {
        let module: Vec<String> = module.iter().map(|m| m.to_string()).collect();
        all.iter()
            .find(|(m, _)| *m == module)
            .map(|(_, files)| files.clone())
    };
    let fonts = of(&["screen", "look", "fonts"]).expect("the fonts are a component");
    assert_eq!(fonts, [Path::new("src/core/screen/look/fonts.rs")]);
    let picker = of(&["screen", "look", "picker"]).expect("the picker is a component");
    assert_eq!(picker, [Path::new("src/core/screen/look/picker.rs")]);
    let look = of(&["screen", "look"]).expect("the look is a component");
    assert_eq!(look, [Path::new("src/core/screen/look/mod.rs")]);
    let rekey = of(&["screen", "rekey"]).expect("the rekey is a component");
    assert_eq!(rekey[0], Path::new("src/core/screen/rekey.rs"));
    assert!(rekey.contains(&Path::new("src/core/screen/rekey/view.rs").to_path_buf()));
    assert_eq!(
        of(&["screen"]),
        None,
        "a pillar with no group is no component"
    );
    let modules = all
        .iter()
        .filter(|(m, _)| m.last().is_some_and(|l| l == "look"));
    assert_eq!(modules.count(), 1, "the look is one component");
}

// MODEL-3 (#363): each question of the Machine setup pillar is a component with its own file; the
// pillar has no group, so it is no component (ADR 0048 rule 3).
#[test]
fn the_questions_of_the_machine_pillar_are_components_of_their_own() {
    let all = components();
    let of = |module: &[&str]| {
        let module: Vec<String> = module.iter().map(|m| m.to_string()).collect();
        all.iter()
            .find(|(m, _)| *m == module)
            .map(|(_, files)| files.clone())
    };
    for question in ["codex_trust", "syntax_ask", "version", "watch_limit"] {
        let file = format!("src/core/machine/{question}.rs");
        assert_eq!(
            of(&["machine", question]),
            Some(vec![Path::new(&file).to_path_buf()]),
            "{question} is a component"
        );
    }
    assert_eq!(
        of(&["machine"]),
        None,
        "a pillar with no group is no component"
    );
}

// MODEL-3 (#363): a parent of `NOT_COMPONENTS` stays out of the components after its move into a
// pillar: the group `agent` and its child `jobs`; the other children of the pillar are components,
// with the files of their folders.
#[test]
fn a_parent_in_a_pillar_stays_out_of_the_components() {
    let all = components();
    let module = |names: &[&str]| names.iter().map(|m| m.to_string()).collect::<Vec<_>>();
    assert!(
        all.iter().all(|(m, _)| *m != module(&["agent"])),
        "the group is a parent"
    );
    assert!(
        all.iter().all(|(m, _)| *m != module(&["agent", "jobs"])),
        "the jobs are a parent"
    );
    let transcript = all
        .iter()
        .find(|(m, _)| *m == module(&["agent", "conversation", "transcript"]));
    let (_, files) = transcript.expect("the transcript is a component");
    assert_eq!(
        files[0],
        Path::new("src/core/agent/conversation/transcript.rs")
    );
    assert!(
        files.contains(&Path::new("src/core/agent/conversation/transcript/tools.rs").to_path_buf())
    );
}

#[test]
fn only_update_changes_the_model() {
    let mut found: Vec<(String, Vec<String>)> = Vec::new();
    let mut of_the_components: Vec<String> = Vec::new();
    // A file that a module includes is inside it, and `pub(super)` or `pub(in <home>)` there stays
    // in the module: but not when the module holds root functions, which are the code outside
    // (S13B-3).
    let inside = |files: &[PathBuf]| {
        !files.iter().any(|file| {
            !root::root_functions(&fs::read_to_string(zendo_checks::at(file)).unwrap()).is_empty()
        })
    };
    for (module, files) in components() {
        let mut models = Models::default();
        files
            .iter()
            .for_each(|file| models.visit_file(&parse(file)));
        let inner = root::changed_in(&files)
            .into_iter()
            .filter(|name| INNER_MODELS.contains(&name.as_str()) && !models.found.contains(name));
        models.found.extend(inner.collect::<Vec<_>>());
        let home = ["crate", "core"].into_iter().map(str::to_string);
        let home = (home.chain(module).collect::<Vec<_>>(), !inside(&files));
        found.extend(files.iter().map(|file| {
            (
                file.display().to_string(),
                changers_of(file, &models.found, home.clone(), file != &files[0]),
            )
        }));
        of_the_components.extend(models.found);
    }
    // The models of the root (`src/core/app`) are no components of their own
    // files: the root functions around them are the code outside.
    let models: Vec<String> = root::models()
        .into_iter()
        .chain(of_the_components)
        .collect();
    let of_the_root = root::modules().into_iter().flat_map(|(home, files)| {
        let inside = inside(&files);
        files
            .into_iter()
            .enumerate()
            .map(move |(n, file)| ((home.clone(), !inside), n > 0 && inside, file))
    });
    found.extend(of_the_root.map(|(home, in_folder, file)| {
        (
            file.display().to_string(),
            changers_of(&file, &models, home, in_folder),
        )
    }));
    found.retain(|(_, what)| !what.is_empty());
    let text = fs::read_to_string(zendo_checks::at("tests/core-baseline.toml")).unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table["model_changers"].as_integer().unwrap()).unwrap();
    let total: usize = found.iter().map(|(_, what)| what.len()).sum();
    let list: Vec<String> = found
        .iter()
        .map(|(path, what)| format!("{:4} {path}: {}", what.len(), what.join(", ")))
        .collect();
    assert_eq!(
        total,
        baseline,
        "`model_changers` in tests/core-baseline.toml is {baseline}, the code has {total}:\n{}",
        list.join("\n")
    );
}

// MODEL-3 (#363): a child of a group has the files that it includes with `#[path]`, and theirs,
// but its unit tests: so the model of `composer` is the type whose `update` sits in them.
#[test]
fn a_child_has_the_files_that_it_includes() {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-included-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let files = [
        (
            "c.rs",
            "#[path = \"part.rs\"]\nmod part;\n#[cfg(test)]\n#[path = \"c_tests.rs\"]\nmod tests;\n",
        ),
        ("part.rs", "#[path = \"deep.rs\"]\nmod deep;\n"),
        ("deep.rs", ""),
        ("c_tests.rs", ""),
    ];
    for (name, text) in files {
        fs::write(dir.join(name), text).unwrap();
    }
    let found = included(&dir.join("c.rs"));
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(found, [dir.join("part.rs"), dir.join("deep.rs")]);
    let composer: Vec<PathBuf> = components()
        .into_iter()
        .find(|(module, _)| module.last().is_some_and(|m| m == "composer"))
        .map(|(_, files)| files)
        .unwrap_or_default();
    let folder = Path::new("src/core/agent/conversation/chat_input");
    for name in ["at.rs", "composer_msg.rs", "composer_edit.rs", "window.rs"] {
        assert!(
            composer.contains(&folder.join(name)),
            "{name}: {composer:?}"
        );
    }
    assert!(
        composer
            .iter()
            .all(|f| !f.to_string_lossy().ends_with("_tests.rs"))
    );
}

/// The module after `core` of the component `c`: `app` for the root.
fn module_of_component(c: &str) -> Vec<String> {
    if c == "root" {
        vec!["app".to_string()]
    } else {
        pillars::module_of(c)
    }
}

/// The files of the component of the module `module` under `core`, as `child` gives them: its
/// file `x.rs` or `x/mod.rs`, the files that it includes with `#[path]`, and the files of its
/// folder `x/`. In the layout `x.rs` + `x/`, the folder that holds `x.rs` holds the files of its
/// siblings too, and they are no file of the component.
fn files_of(core: &Path, module: &[String]) -> Vec<PathBuf> {
    let Some((c, group)) = module.split_last() else {
        return Vec::new();
    };
    let folder = group.iter().fold(core.to_path_buf(), |at, m| at.join(m));
    child(group, &folder, c).1
}

// COMP-11 (#363, review F-1 of the door parents): the doors of a parent are read in the files of
// its component alone. In the layout `library.rs` + `library/`, the folder of the component holds
// its siblings too, and a struct of the same name in a sibling (`find::list::Library`) opens no
// door of the model `Library`.
#[test]
fn a_type_of_the_same_name_in_a_sibling_is_no_door() {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-door-sibling-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    let files = [
        (
            "docs/library.rs",
            "pub(crate) mod ops;\npub struct Library { open: bool }\nimpl Library { pub fn update(&mut self, msg: Msg) {} }\n",
        ),
        (
            "docs/library/ops.rs",
            "impl super::Library { pub(super) fn moved(&mut self) {} }\n",
        ),
        ("docs/find.rs", "mod list;\npub struct Find;\n"),
        (
            "docs/find/list.rs",
            "pub(super) struct Library { pub(super) recent: u8 }\nimpl Library { pub(super) fn take(&mut self) {} }\n",
        ),
    ];
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let module = ["docs".to_string(), "library".to_string()];
    let found = doors::of_these(files_of(&dir, &module), "Library");
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        found,
        [format!(
            "{}: fn moved",
            dir.join("docs/library/ops.rs").display()
        )]
    );
}

#[test]
fn the_parents_open_no_door_into_their_children() {
    // COMP-11: a parent changes a child only with a message to its `update`. The root is a parent
    // too: a field of `App` that is not private lets the view, the runtime and a test reach a
    // child. The fields of a parent that are not private, and its functions that are not private
    // and give a `&mut` or take `&mut self`, other than `update`, are the baseline `parent_doors`
    // of tests/core-baseline.toml; it only goes down.
    // The parents come from the groups and the holders of the graph of the app (#363): each model
    // that holds a model of another component. The files of the component of each parent are
    // read (`files_of`): an `impl` of a parent can be in any file of its module tree (S13C-1),
    // and a type of the same name in a sibling component (`find::list::Library`) is no parent.
    let graph = app_graph::app();
    let found: Vec<String> = app_graph::parent_models(&graph)
        .iter()
        .flat_map(|(component, parent)| {
            doors::of_these(
                files_of(Path::new("src/core"), &module_of_component(component)),
                parent,
            )
        })
        .collect();
    let text = fs::read_to_string(zendo_checks::at("tests/core-baseline.toml")).unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table["parent_doors"].as_integer().unwrap()).unwrap();
    assert_eq!(
        found.len(),
        baseline,
        "`parent_doors` in tests/core-baseline.toml is {baseline}, the code has {}:\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn a_function_of_a_model_with_another_name_than_update_is_a_changer() {
    // MODEL-3 (S13B-2): a message as the only parameter exempts no function; the name `update`
    // does, on the model and as a free function of its module.
    let code = "pub struct Pointer; pub enum Msg {} impl Pointer { pub fn update(&mut self, _m: Msg) {} pub fn m8_sneak(&mut self, _m: Msg) {} pub fn tree_update(&mut self, _m: Msg) {} fn own(&mut self) {} } pub fn update(_p: &mut Pointer, _m: Msg) {}";
    let models = vec!["Pointer".to_string()];
    let mut changers = Changers {
        models: &models,
        found: Vec::new(),
        in_a_trait: false,
        in_a_model: false,
        in_an_impl: false,
        in_folder: false,
        home: vec![
            "crate".into(),
            "core".into(),
            "app".into(),
            "pointer".into(),
        ],
        open_home: false,
        self_is_a_model: false,
    };
    changers.visit_file(&syn::parse_file(code).unwrap());
    assert_eq!(changers.found, ["fn m8_sneak", "fn tree_update"]);
}

#[test]
fn a_function_of_the_unit_tests_is_no_changer_and_no_door() {
    // MODEL-3, COMP-11 (plan 8.3): a function that exists only in the unit tests of the crate is
    // no way into a model of the program; the same function in the program is one.
    let code = "pub struct Pointer; impl Pointer { #[cfg(test)] pub fn in_test(&mut self) {} pub fn sneak(&mut self) {} }";
    let models = vec!["Pointer".to_string()];
    let mut changers = Changers {
        models: &models,
        found: Vec::new(),
        in_a_trait: false,
        in_a_model: false,
        in_an_impl: false,
        in_folder: false,
        home: vec![
            "crate".into(),
            "core".into(),
            "app".into(),
            "pointer".into(),
        ],
        open_home: false,
        self_is_a_model: false,
    };
    changers.visit_file(&syn::parse_file(code).unwrap());
    assert_eq!(changers.found, ["fn sneak"]);
    let code = "pub struct Agent; impl Agent { #[cfg(test)] pub fn in_test(&mut self) {} pub fn sneak(&mut self) {} }";
    assert_eq!(
        doors::of(&syn::parse_file(code).unwrap(), "Agent"),
        ["fn sneak"]
    );
}

#[test]
fn a_free_update_with_no_message_is_a_changer() {
    // MODEL-3 (S13C-6): the mutation of the review, a second `update` beside `Pointer::update`
    // that takes the model and no message.
    let code = "pub struct Pointer; impl Pointer { pub fn update(&mut self, _m: Msg) {} } pub fn update(p: &mut Pointer) {} pub mod tree { pub fn update(p: &mut super::Pointer, m: &TreeMsg) {} }";
    let models = vec!["Pointer".to_string()];
    let mut changers = Changers {
        models: &models,
        found: Vec::new(),
        in_a_trait: false,
        in_a_model: false,
        in_an_impl: false,
        in_folder: false,
        home: vec![
            "crate".into(),
            "core".into(),
            "app".into(),
            "pointer".into(),
        ],
        open_home: false,
        self_is_a_model: false,
    };
    changers.visit_file(&syn::parse_file(code).unwrap());
    assert_eq!(changers.found, ["fn update"]);
}

#[test]
fn a_pub_in_a_home_with_root_functions_is_a_changer() {
    // MODEL-3 (S13B-3, the boyscout review of #171, B-2): `pub(in <home>)` reaches the root
    // functions of the home when its files hold any; a deeper module keeps the function inside.
    let code = "pub struct Find; impl Find { pub(in crate::core::app::find) fn sort(&mut self) {} pub(in crate::core::app::find::model) fn again(&mut self) {} }";
    let models = vec!["Find".to_string()];
    let found = |open_home: bool| {
        let mut changers = Changers {
            models: &models,
            found: Vec::new(),
            in_a_trait: false,
            in_a_model: false,
            in_an_impl: false,
            in_folder: false,
            home: vec!["crate".into(), "core".into(), "app".into(), "find".into()],
            open_home,
            self_is_a_model: false,
        };
        changers.visit_file(&syn::parse_file(code).unwrap());
        changers.found
    };
    assert_eq!(found(true), ["fn sort"]);
    assert!(found(false).is_empty());
}

#[test]
fn the_models_of_the_core_hold_no_cell() {
    // MODEL-3 (S13B-4): a `Cell` or a `RefCell` in a model changes through `&self`, where no
    // counter of `&mut` sees it. The ones of the core outside the view are the baseline
    // `model_cells` of tests/core-baseline.toml; it only goes down.
    let found = cells::of_the_core();
    let text = fs::read_to_string(zendo_checks::at("tests/core-baseline.toml")).unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table["model_cells"].as_integer().unwrap()).unwrap();
    assert_eq!(
        found.len(),
        baseline,
        "`model_cells` in tests/core-baseline.toml is {baseline}, the code has {}:\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn a_file_of_a_model_of_the_root_holds_no_root_function() {
    // MODEL-3, COMP-2 (S13B-3): the private fields of a model are open to the module that
    // declares it and to the modules under it. A function that takes `&mut App` there can change
    // the model past its `update`, and no counter sees it: no such function is there.
    let found = root::beside_a_model();
    assert!(
        found.is_empty(),
        "a root function in the module of a model of the root:\n{}",
        found.join("\n")
    );
}

/// The fields of a struct of the core that keep a `Ticket` outside a `Latest`, as `file: Struct.field`.
fn tickets_outside_a_latest(file: &Path) -> Vec<String> {
    struct Fields<'a>(&'a Path, Vec<String>);
    impl<'ast> Visit<'ast> for Fields<'_> {
        fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
            for field in item
                .fields
                .iter()
                .filter(|field| item.ident != "Latest" && names_a_ticket(&field.ty))
            {
                let name = field.ident.as_ref().map_or("_".into(), ToString::to_string);
                self.1
                    .push(format!("{}: {}.{name}", self.0.display(), item.ident));
            }
        }
    }
    let name = zendo_checks::in_app_src(file);
    let mut fields = Fields(&name, Vec::new());
    fields.visit_file(&parse(file));
    fields.1
}

#[test]
fn each_answer_of_a_command_goes_into_a_latest() {
    // TICKET-2 (S81-74): a field that the answer of a command fills is a `Latest`, which takes
    // only the answer of its latest request. A struct that keeps a `Ticket` outside a `Latest` is
    // here by name, with its reason; the tree keeps no ticket: its scans are matched by
    // `pending` and `watched` (TICKET-1).
    let named = [
        (
            "src/core/shared/editor_io.rs: Annotated.ticket",
            "an answer of the annotations carries the ticket of its ask; the `Latest` of the writer checks it",
        ),
        (
            "src/core/docs/editing/editor/writer_notes.rs: Asks.asked",
            "the ask that waits beside its `Latest<()>`, with the version of the text it is for",
        ),
        (
            "src/core/docs/storage/loads.rs: Loads._",
            "the load that waited when each write was asked: no answer goes into it, it names the load whose answer a write makes old",
        ),
    ];
    let mut files = Vec::new();
    for core in zendo_checks::app_folders("src/core") {
        sources(&core, &mut files);
    }
    files.sort();
    let found: Vec<String> = files
        .iter()
        .filter(|file| !file.to_string_lossy().ends_with("_tests.rs"))
        .flat_map(|file| tickets_outside_a_latest(file))
        .collect();
    let listed: Vec<String> = named
        .iter()
        .map(|(field, _)| (*field).to_string())
        .collect();
    assert_eq!(
        found, listed,
        "a field with a `Ticket` outside a `Latest` needs its reason in this list"
    );
}

/// The messages that the runtime sends to the core: each `Msg::Name` in each file of
/// `src/runtime` that is not a test, that names a variant of `Msg` of the core (S81-120). A new
/// file of the runtime is read by default.
fn answers_of_the_runtime() -> Vec<String> {
    let variants: Vec<String> = parse(Path::new("src/core/app/msg.rs"))
        .items
        .iter()
        .filter_map(|item| {
            if let syn::Item::Enum(e) = item {
                Some(e)
            } else {
                None
            }
        })
        .filter(|e| e.ident == "Msg")
        .flat_map(|e| e.variants.iter().map(|v| v.ident.to_string()))
        .collect();
    let mut files = Vec::new();
    sources(Path::new("src/runtime"), &mut files);
    // `zendo::core::docs::library::Msg::` is no `Msg::`: the char before the name ends a word.
    let named = |text: &str| -> Vec<String> {
        text.match_indices("Msg::")
            .filter(|(at, _)| {
                !text[..*at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            })
            .filter_map(|(at, _)| {
                text[at + 5..]
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .next()
                    .map(str::to_string)
            })
            .collect()
    };
    // The runtime builds the message of a group of the root with its constructor (#304, #187).
    let built = |name: String| match name.as_str() {
        "docs" => "Docs".to_string(),
        "agent" => "Agent".to_string(),
        "code" => "Code".to_string(),
        "leaving" => "Leaving".to_string(),
        "look" => "Look".to_string(),
        "sound" => "Sound".to_string(),
        _ => name,
    };
    let mut names: Vec<String> = files
        .iter()
        .flat_map(|file| named(&fs::read_to_string(zendo_checks::at(file)).unwrap()))
        .map(built)
        .filter(|name| variants.contains(name))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Finds a `Ticket` in a type.
struct TicketIn(bool);

impl<'ast> Visit<'ast> for TicketIn {
    fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
        // A `Latest<…>` holds its own ticket: the type inside it does not count.
        if segment.ident == "Latest" {
            return;
        }
        self.0 |= segment.ident == "Ticket";
        visit::visit_path_segment(self, segment);
    }
}

/// Whether the type `ty` names a `Ticket` itself, outside a `Latest`.
fn names_a_ticket(ty: &syn::Type) -> bool {
    let mut found = TicketIn(false);
    found.visit_type(ty);
    found.0
}

/// The names of the types of the core that the type `ty` names: a name alone, which `msg.rs`
/// takes from the core, or the path of a type of `crate::core` without `crate`; `Box<Why>` names
/// `Box` and `Why`, `crate::core::media::music::Msg` names `core::media::music::Msg`, and
/// `crate::docs::grep::Out` names none. A path that starts with a name of a `use` item of the
/// file, `uses`, starts with the path of that item: `link_open::News` with
/// `use crate::core::docs::link_open;` names `core::docs::link_open::News` (issue #304).
fn type_names(ty: &syn::Type, uses: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    struct Names<'a>(Vec<String>, &'a BTreeMap<String, Vec<String>>);
    impl<'ast> Visit<'ast> for Names<'_> {
        fn visit_type_path(&mut self, path: &'ast syn::TypePath) {
            let mut segments: Vec<String> = path
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            if let Some(used) = self.1.get(&segments[0]).filter(|_| segments.len() > 1) {
                segments = used.iter().chain(&segments[1..]).cloned().collect();
            }
            match segments.split_first() {
                Some((_, [])) => self.0.extend(segments.last().cloned()),
                Some((first, rest))
                    if first == "crate" && rest.first().is_some_and(|s| s == "core") =>
                {
                    self.0.push(rest.join("::"))
                }
                _ => {}
            }
            visit::visit_type_path(self, path);
        }
    }
    let mut names = Names(Vec::new(), uses);
    names.visit_type(ty);
    names.0
}

/// The path of each name that a `use` item at the top of `file` brings.
fn uses_of(file: &syn::File) -> BTreeMap<String, Vec<String>> {
    fn walk(
        prefix: &mut Vec<String>,
        tree: &syn::UseTree,
        out: &mut BTreeMap<String, Vec<String>>,
    ) {
        let path = |prefix: &[String], name: &syn::Ident| {
            prefix
                .iter()
                .cloned()
                .chain((name != "self").then(|| name.to_string()))
                .collect::<Vec<_>>()
        };
        match tree {
            syn::UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                walk(prefix, &p.tree, out);
                prefix.pop();
            }
            syn::UseTree::Name(n) => {
                let full = path(prefix, &n.ident);
                out.insert(full.last().cloned().unwrap_or_default(), full);
            }
            syn::UseTree::Rename(r) => {
                out.insert(r.rename.to_string(), path(prefix, &r.ident));
            }
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| walk(prefix, item, out)),
            syn::UseTree::Glob(_) => {}
        }
    }
    let mut out = BTreeMap::new();
    for item in &file.items {
        if let syn::Item::Use(used) = item {
            walk(&mut Vec::new(), &used.tree, &mut out);
        }
    }
    out
}

/// A struct or an enum of the core: its module (`core::app::cmd`), its name, and, when it holds a
/// `Ticket` in a field, its parts: for an enum each of its variants and whether the variant holds
/// one, for a struct none.
struct Defined {
    module: String,
    name: String,
    parts: Option<Vec<(String, bool)>>,
}

/// The module of the source file `file` of `src`, without `crate`: `src/core/app/cmd.rs` is
/// `core::app::cmd`, `src/core/media/mod.rs` is `core::media`, and a file that a sibling mounts with
/// `#[path]` is the module that the sibling declares (`src/core/app/fork_io.rs` is
/// `core::app::forks::io`).
fn module_of(file: &Path) -> String {
    let module = paths::module_of(file);
    module
        .iter()
        .skip(1)
        .cloned()
        .collect::<Vec<_>>()
        .join("::")
}

/// The structs and the enums of the files of the core, in the order of their paths.
fn types_of_the_core() -> Vec<Defined> {
    let mut files = Vec::new();
    for core in zendo_checks::app_folders("src/core") {
        sources(&core, &mut files);
    }
    files.sort();
    let holds = |fields: &syn::Fields| fields.iter().any(|f| names_a_ticket(&f.ty));
    let mut types = Vec::new();
    for file in &files {
        let module = module_of(file);
        for item in parse(file).items {
            let (name, parts) = match item {
                syn::Item::Struct(s) => (s.ident.to_string(), holds(&s.fields).then(Vec::new)),
                syn::Item::Enum(e) => {
                    let parts: Vec<(String, bool)> = e
                        .variants
                        .iter()
                        .map(|v| (v.ident.to_string(), holds(&v.fields)))
                        .collect();
                    (
                        e.ident.to_string(),
                        parts.iter().any(|(_, holds)| *holds).then_some(parts),
                    )
                }
                _ => continue,
            };
            types.push(Defined {
                module: module.clone(),
                name,
                parts,
            });
        }
    }
    types
}

/// The type that the name `name` of `type_names` names, and its parts when it holds a ticket.
/// A path names the type of its own module, or else the one type of that name in a module under
/// it, which the module gives on (`crate::core::app::Why` is the `Why` of `core::app::cmd`, and a
/// group can give on a type of its child). Where more than one module under it defines the name,
/// only those of the component of the path count (`crate::core::codenav::Msg` is the `Msg` of the
/// group, not the `Msg` of its child `nav`); where none of them is of that component, all count. A
/// name alone names the one type of that name that holds a ticket. Two candidates fail: the check
/// does not guess.
fn ticket_parts<'a>(
    types: &'a [Defined],
    name: &str,
) -> Option<(&'a str, &'a Vec<(String, bool)>)> {
    ticket_parts_in(types, name, pillars::children())
}

/// `ticket_parts` with `kids`, each group and its child components (`pillars::children`).
fn ticket_parts_in<'a>(
    types: &'a [Defined],
    name: &str,
    kids: &BTreeMap<String, BTreeSet<String>>,
) -> Option<(&'a str, &'a Vec<(String, bool)>)> {
    let (module, bare) = name
        .rsplit_once("::")
        .map_or((None, name), |(module, bare)| (Some(module), bare));
    let named = types.iter().filter(|t| t.name == bare);
    let found: Vec<&Defined> = match module {
        None => named.filter(|t| t.parts.is_some()).collect(),
        Some(m) => {
            let (own, under): (Vec<&Defined>, Vec<&Defined>) = named
                .filter(|t| {
                    t.module == m
                        || t.module
                            .strip_prefix(m)
                            .is_some_and(|rest| rest.starts_with("::"))
                })
                .partition(|t| t.module == m);
            let mine = |t: &&Defined| component_of(&t.module, kids) == component_of(m, kids);
            match (own.is_empty(), under.len()) {
                (true, 2..) => {
                    let of_mine: Vec<&Defined> = under.iter().copied().filter(mine).collect();
                    if of_mine.is_empty() { under } else { of_mine }
                }
                (true, _) => under,
                (false, _) => own,
            }
        }
    };
    let modules: Vec<&str> = found.iter().map(|t| t.module.as_str()).collect();
    assert!(
        found.len() <= 1,
        "`{name}` names a type in more than one module of the core: {modules:?}"
    );
    found
        .first()
        .and_then(|t| t.parts.as_ref().map(|parts| (t.name.as_str(), parts)))
}

/// The component of the module `module` of the core, with `kids`, each group and its child
/// components (`core::codenav::nav::hover` is `nav`).
fn component_of(module: &str, kids: &BTreeMap<String, BTreeSet<String>>) -> Option<String> {
    let names: Vec<String> = module.split("::").skip(1).map(String::from).collect();
    pillars::component_in(kids, &names).map(String::from)
}

/// The parts of each variant of `Msg` that carry no ticket, by the name of the variant: none for
/// a variant with a ticket in a field, also inside the type of a field, as `Why::Peek` in
/// `WasRead`; `Variant(Type::Part)` for each part with no ticket of a field whose enum has other
/// parts with one; the variant alone for a variant with no ticket (TICKET-1, TICKET-2).
fn parts_without_a_ticket() -> BTreeMap<String, Vec<String>> {
    parts_of(
        &parse(Path::new("src/core/app/msg.rs")),
        &types_of_the_core(),
    )
}

/// `parts_without_a_ticket` of the `Msg` of `file`, with the types of the core `types`.
fn parts_of(file: &syn::File, types: &[Defined]) -> BTreeMap<String, Vec<String>> {
    let uses = uses_of(file);
    let variants = file
        .items
        .iter()
        .filter_map(|item| {
            if let syn::Item::Enum(e) = item {
                Some(e)
            } else {
                None
            }
        })
        .filter(|e| e.ident == "Msg")
        .flat_map(|e| e.variants.iter());
    variants
        .map(|v| {
            let name = v.ident.to_string();
            let direct = v
                .fields
                .iter()
                .any(|f| f.ident.as_ref().is_some_and(|i| i == "ticket") || names_a_ticket(&f.ty));
            let inner: Vec<(&str, &Vec<(String, bool)>)> = v
                .fields
                .iter()
                .flat_map(|f| type_names(&f.ty, &uses))
                .filter_map(|t| ticket_parts(types, &t))
                .collect();
            let parts = match () {
                () if direct || inner.iter().any(|(_, parts)| parts.is_empty()) => Vec::new(),
                () if inner.is_empty() => vec![name.clone()],
                () => inner
                    .iter()
                    .flat_map(|(ty, parts)| {
                        parts
                            .iter()
                            .filter(|(_, holds)| !holds)
                            .map(|(part, _)| format!("{name}({ty}::{part})"))
                            .collect::<Vec<_>>()
                    })
                    .collect(),
            };
            (name, parts)
        })
        .collect()
}

#[test]
fn a_path_of_the_core_names_the_type_of_its_own_module() {
    // TICKET-1, COMP-5: a variant that wraps the message of a child names it with its path, and
    // each component calls its message `Msg`: `crate::core::media::music::Msg` is the `Msg` of the
    // music, not a `Msg` of another component that holds a ticket. A path names a type of its
    // module or of a module under it, as `crate::core::app::Why` names the `Why` of
    // `core::app::cmd`.
    let types = types_of_the_core();
    let parts = |ty: syn::Type| {
        type_names(&ty, &BTreeMap::new())
            .iter()
            .filter_map(|name| ticket_parts(&types, name))
            .count()
    };
    assert_eq!(
        parts(syn::parse_quote!(crate::core::media::music::Msg)),
        0,
        "the music has no message with a ticket"
    );
    assert_eq!(
        parts(syn::parse_quote!(
            crate::core::docs::editing::tabs::whose::Msg
        )),
        1,
        "the message of the colors of the tabs, a module of `tabs`, holds a ticket"
    );
    assert_eq!(
        parts(syn::parse_quote!(crate::core::app::Why)),
        1,
        "`Why` is in a module under `core::app`"
    );
    assert_eq!(
        parts(syn::parse_quote!(Box<Why>)),
        1,
        "a name alone, which `msg.rs` takes from the core"
    );
    let uses = BTreeMap::from([(
        "link_open".to_string(),
        ["crate", "core", "docs", "link_open"]
            .map(String::from)
            .to_vec(),
    )]);
    assert_eq!(
        type_names(&syn::parse_quote!(link_open::News), &uses),
        ["core::docs::link_open::News"],
        "a path from the name of a `use` (issue #304)"
    );
    assert!(
        types
            .iter()
            .any(|t| t.module == "core::app::forks::io" && t.name == "Then"),
        "a file that a sibling mounts with `#[path]` is the module that the sibling declares"
    );
}

/// A type of the module `module` named `name`, with a ticket or without one.
fn defined(module: &str, name: &str, ticket: bool) -> Defined {
    Defined {
        module: module.into(),
        name: name.into(),
        parts: ticket.then(|| vec![("Asked".to_string(), true)]),
    }
}

/// A pillar `p` with the child components `nav` and `lsp`, for the tests of `ticket_parts_in`.
fn a_pillar() -> BTreeMap<String, BTreeSet<String>> {
    let kids = ["nav", "lsp"].map(String::from).into_iter().collect();
    BTreeMap::from([("p".to_string(), kids)])
}

#[test]
fn a_path_names_its_own_module_before_a_module_under_it() {
    // TICKET-1, COMP-5: `crate::core::p::nav::Msg` is the `Msg` of `nav`, also where the modules
    // under it define a `Msg` too, in any order of the files.
    let types = [
        defined("core::p::nav::hover", "Msg", true),
        defined("core::p::nav", "Msg", false),
        defined("core::p::nav::occ", "Msg", true),
    ];
    assert!(
        ticket_parts_in(&types, "core::p::nav::Msg", &a_pillar()).is_none(),
        "the `Msg` of `nav` holds no ticket"
    );
    assert!(ticket_parts_in(&types, "core::p::nav::hover::Msg", &a_pillar()).is_some());
    let types = [
        defined("core::app::cmd", "Why", true),
        defined("core::app", "App", false),
    ];
    assert!(
        ticket_parts_in(&types, "core::app::Why", &a_pillar()).is_some(),
        "the one `Why` under `core::app`"
    );
}

#[test]
#[should_panic(expected = "more than one module")]
fn a_path_that_two_modules_under_it_answer_fails() {
    // TICKET-1: with no type of its own module, a path that names a type of two modules under it
    // fails: the check does not guess which one the module gives on.
    let types = [
        defined("core::p::nav::hover", "Msg", true),
        defined("core::p::nav::occ", "Msg", false),
    ];
    let _ = ticket_parts_in(&types, "core::p::nav::Msg", &a_pillar());
}

#[test]
fn a_path_into_a_pillar_names_a_type_of_its_group() {
    // TICKET-1, COMP-5: where more than one module under `crate::core::p` defines a `Msg`,
    // `crate::core::p::Msg` is the `Msg` that the group gives on from its part `msgs`; the child
    // components `nav` and `lsp` of the pillar define a `Msg` of their own, which a path into a
    // child names.
    let types = [
        defined("core::p::nav", "Msg", false),
        defined("core::p::msgs", "Msg", true),
        defined("core::p::lsp::msgs", "Msg", false),
    ];
    assert!(
        ticket_parts_in(&types, "core::p::Msg", &a_pillar()).is_some(),
        "the `Msg` of the group, not of a child"
    );
    assert!(ticket_parts_in(&types, "core::p::nav::Msg", &a_pillar()).is_none());
}

#[test]
fn the_one_type_under_a_path_is_its_type() {
    // TICKET-1: a group that gives on a type of its child (`pub use nav::Shown`), and a path into
    // `core` itself, name the one type of that name under the path.
    let types = [
        defined("core::p::nav", "Shown", true),
        defined("core::app::cmd", "Why", true),
    ];
    assert!(ticket_parts_in(&types, "core::p::Shown", &a_pillar()).is_some());
    assert!(ticket_parts_in(&types, "core::Why", &a_pillar()).is_some());
}

#[test]
#[should_panic(expected = "more than one module")]
fn a_path_into_a_group_that_two_children_answer_fails() {
    // TICKET-1: with no type of its own module and none of its component under it, a path into a
    // group that names a type of two children fails: the check does not guess which one the group
    // gives on.
    let types = [
        defined("core::p::nav", "Shown", true),
        defined("core::p::lsp", "Shown", false),
    ];
    let _ = ticket_parts_in(&types, "core::p::Shown", &a_pillar());
}

#[test]
fn a_ticket_inside_the_type_of_a_field_counts() {
    // TICKET-1 (S81-103, S81-74): `WasRead` carries the tickets of peek, of the head of the delta
    // and of the file of a step in `Why`; the read of a tab carries none. A variant with a field
    // named `ticket` has a ticket: no answer of the root has one since the open of the file of a
    // chip went to the agent group (#187), so a variant of the root `Msg` of its old form shows it.
    let parts = parts_without_a_ticket();
    assert_eq!(parts["WasRead"], ["WasRead(Why::Tab)"]);
    assert_eq!(parts["Tick"], ["Tick"]);
    let file: syn::File = syn::parse_quote! {
        pub enum Msg {
            ChipOpened { session: usize, ticket: u64, label: String },
            Tick,
        }
    };
    let parts = parts_of(&file, &types_of_the_core());
    assert!(parts["ChipOpened"].is_empty(), "{parts:?}");
    assert_eq!(parts["Tick"], ["Tick"]);
}

// The reasons of the answers of `NAMED` that take a short reason.
const WHY_CHANGE: &str = "the end of a change that the core asked for: each is applied once";
const WHY_ONCE: &str = "asked once, at the start or by one key: no second request overtakes it";
const WHY_KEYED: &str =
    "matched by the key that it names: an answer for another key does not fill the field";
const WHY_INPUT: &str = "an input of the terminal or of the loop, not the answer of a request";

/// The answers of the runtime with no ticket, or the parts of them with none, each with the reason
/// why no older answer can take the place of a newer one, or as an exception to TICKET-2 that
/// waits for the user (`each_answer_of_the_runtime_has_a_ticket_or_a_reason`). The list stays in
/// alphabetical order.
const NAMED: [(&str, &str); 31] = [
    (
        "Agent",
        "the news of the message board: its source tells each change of the journal and of the posts in order, from one thread, and the journal worker sends the lines of the journal in their order and the answer of each ask with its ticket, which the board link takes only while it waits for it (TICKET-1); the answer about the checkouts of the forks to one action of the user: the root keeps the action by the ticket of its question, and it goes on or stops once (TICKET-1); and the answers to the chat inputs: the files of the repository for the suggestions, matched by the slot that they name, the file of a chip with the ticket of its open, which the chip window takes only while it waits for it (TICKET-1), and the files of a paste, asked once by the paste, which the held input waits for; and the news of the terminals: what is new in them and the screens that changed, the news of a service and not the answer of a request, and a program that did not start, the end of a change that the core asked for, applied once; and the news of the link: the light models on the machine and the check of the login of the light model, each asked once, at the start, and the answer of the light model to one question, matched by the question that it names, which the link keeps open until its answer comes; and the news of the jobs: the input of a recap, matched by the key that it names: an answer for another key does not fill the field; and the events of the agent, the news of a service and not the answer of a request, and a question that did not go to the agent, the end of a change that the core asked for, applied once; and the news of the source of the processes and the end of a stop: one thread scans after another, each scan is the whole state, and a refused stop is applied once; a line of the start or of a stop that did not go into the log of the agent: the log shows the first failure of a run, and no request waits for it (COMMAND-8); new background processes with their threads, a step of a test with no scan; and the open of the chat panel and the chat of an agent session that shows, steps of a test with no key, which no request waits for",
    ),
    ("Clipboard", WHY_ONCE),
    (
        "Code",
        "the news of the language servers, which the code group takes: the languages of a checkout, keyed by the checkout, and the events of one start of a server, which the core takes only from the start that runs; an answer carries the ticket of the client, which the `Latest` of its kind checks",
    ),
    (
        "Codex",
        "the answer of a question about the machine, the trust of the hooks of zendo in Codex or the font recipe: one check or record of the trust runs at a time, the check of the font recipe runs once, at the start (CMD-31), and the model applies an answer only while it waits for it (TICKET-1)",
    ),
    ("ConfigSet", WHY_CHANGE),
    (
        "Copies",
        "a copy that no tool of the clipboard took: the copies show the first failure of a run, and no request waits for it (COMMAND-8)",
    ),
    (
        "Docs",
        "the answers that the docs group takes: room for the text of the next save, which the editor takes while it keeps less; the answer of a source of annotations, with the ticket of its ask and the version of the text, which the editor takes only while it waits for it (TICKET-1, DOC-24); the answers of the large documents, each with the ticket of its request, which the owner of the document takes only while it waits for it (TICKET-1); the end of a command of a backup, the end of a change that the core asked for, applied once; the answer of the light model to the question of a backup about its lost changes, with the ticket of the question, which the backups take only while it waits for it (TICKET-1); and the facts of the files of a question of the tabs, with the ticket of the question, which the tabs take only while they wait for it (TICKET-1); the answers of the writes of a document: the end of a write and the end of the requests of a path, each applied once, and the file of a write that did not run, matched by the path that it names; the answers of the work: a diff of the delta pane or its failure, matched by the key of the input that it names, the text of the changes of the note, the answer of one press of the key, which adds its own text to the question once, and the text of a base, with the ticket of its read, which the work takes only while it waits for it (TICKET-1); the answers of the find panel: the file of its preview, with the ticket of its read, which the panel takes only while it waits for it (TICKET-1); the titles of files, which add to a cache with the path as its key, where the panel asks for a path once while it is open (`asked`): only an answer asked before a close and a new open can come after a newer one, with the title of the same file read a moment earlier; and what its worker found, an exception to TICKET-2 that waits for the user (S81-74): the panel takes the matches by the `seq` of its search and the files by the number of its open (TICKET-1), in fields that are not a `Latest`; the answers of the file tree: `project-structure.toml`, a whole state that the next one replaces, in the order of the lane, and the answer of a scan, an exception to TICKET-2 that waits for the user (S81-74): the tree takes a scan by its own `pending` and `watched` (TICKET-1), in fields that are not a `Latest`; the answers of the library: the documents of a load, the end of a load that failed, an open and the marks of the tree, each with the ticket of its request, which the library takes only while it waits for it (TICKET-1); what a look found, a whole state that the next one replaces, in the order of the lane, with the number of its look; the hash of a text, matched by the text that it names: a note of another text does not take the hash; the folders of a question and the changes of a worktree, matched by the folder and the worktree that they name; and the label of the sync of the notes, the news of a service; the answer of git for the base window: matched by the checkout and the name that it names, a list of branches by the ticket of the open of the window, and a fetch by the last choice of the user (TICKET-1); the open of a web address by the search of a link, the end of a change that the core asked for, applied once; and the one news that is a request of a test, not a fact of the runtime, a step of a test with no key: the message of a child of the group that the test driver sends, narrowed for each child to the requests that a test sends, with no text or line that a child saves, no path of a file that a delete, a rename or a move changes, and no news of the runtime, which no request waits for; the render of rows of the read view, the ask of annotations and the keep of a document as it is, which the core composes and which write nothing, keep a plain form",
    ),
    ("Drawn", WHY_INPUT),
    ("FileDone", WHY_CHANGE),
    ("Focus", WHY_INPUT),
    ("Frame", WHY_INPUT),
    ("Highlighted", WHY_KEYED),
    ("Key", WHY_INPUT),
    ("Keyboard", WHY_INPUT),
    (
        "Leaving",
        "an input of the loop, not the answer of a request: the way out at an error of its draw and the end of the writes of the exit; the quit and the end of the actions, steps of a test with no key, which no request waits for; what the steps of the quit decided is the answer of the root to the group, which only the root sends and the runtime cannot build",
    ),
    (
        "Look",
        "the answer of a look at the fonts, which one open of the theme picker asks for: a late older look read the same machine; and the end of a set of a font by the recipe, applied once",
    ),
    (
        "Mouse",
        "the short timer of a drag at the edge of the transcript, an input of the loop, and the answer of a read of the last frame: the loop does each read itself, in the order of the asks; and the focus of a pane, a step of a test with no click, which no request waits for",
    ),
    ("Paste", WHY_INPUT),
    ("Pointer", WHY_INPUT),
    (
        "Rekey",
        "the end of a write of the keys, applied once, and the answer of the light model, which the float takes only for the generation of its open question (REKEY-5)",
    ),
    ("Resize", WHY_INPUT),
    (
        "Sound",
        "the news of the player of the music, the news of a service and not the answer of a request; and a message of the attention, a step of a test: the driver tells the attention what the parts of the core tell it, and no request waits for it",
    ),
    ("StateLoaded", WHY_ONCE),
    (
        "Status",
        "a failure that the status bar shows: the end of a command that ended by a defect of zendo, applied once, the news of the source of the disk or of the tree that a watch does not start, told once, and the words of what the exit gave up, told once at its end; and a message that the status bar shows, a step of a test with no key, which no request waits for",
    ),
    (
        "Syntax",
        "asked once, at the start: the question takes the extensions only while the start waits for them (TICKET-1, SYNTAX-1); the news of the source of the plugin folder, which asks for a load (SYNTAX-5); and the end of a load, which changes nothing in the model",
    ),
    ("Tick", WHY_INPUT),
    ("Tips", WHY_ONCE),
    (
        "Version",
        "asked once, at the start: the check for a newer zendo",
    ),
    (
        "WasRead(Why::Tab)",
        "matched by the key that it names: it counts only while the active tab is its file",
    ),
    (
        "WatchLimit",
        "the news of the source of the tree: the limit of the watches stopped the watch; the question asks once in a run (FILES-104)",
    ),
    ("Wrote", WHY_CHANGE),
];

#[test]
fn each_answer_of_the_runtime_has_a_ticket_or_a_reason() {
    // TICKET-1, TICKET-2 (S81-74, S81-103): an answer that a newer request can overtake carries a
    // ticket, and its field takes only the latest one; each other answer of the runtime, or the
    // part of it with no ticket, is named in `NAMED` with the reason why no older answer can take
    // the place of a newer one, or as an exception to TICKET-2 that waits for the user.
    let parts = parts_without_a_ticket();
    let without: Vec<String> = answers_of_the_runtime()
        .iter()
        .flat_map(|name| {
            parts
                .get(name)
                .cloned()
                .unwrap_or_else(|| vec![name.clone()])
        })
        .collect();
    let listed: Vec<String> = NAMED.iter().map(|(name, _)| (*name).to_string()).collect();
    assert_eq!(
        without, listed,
        "an answer of the runtime with no ticket needs its reason in this list"
    );
}

// MODEL-3, ADR 0049: an item under `cfg(test)`, or under the feature `testing` of a crate that only
// a dev-dependency turns on, is of the tests; an item under another feature or none is not.
#[test]
fn an_item_of_the_feature_testing_is_of_the_tests() {
    let attrs = |text: &str| syn::parse_str::<syn::ItemFn>(text).unwrap().attrs;
    assert!(of_tests(&attrs("#[cfg(test)] fn f() {}")));
    assert!(of_tests(&attrs(
        "#[cfg(any(test, feature = \"testing\"))] fn f() {}"
    )));
    assert!(!of_tests(&attrs("#[cfg(feature = \"testing\")] fn f() {}")));
    assert!(!of_tests(&attrs("#[cfg(not(test))] fn f() {}")));
    assert!(!of_tests(&attrs("fn f() {}")));
}
