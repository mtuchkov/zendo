//! MODEL-3: only `update` changes the model of a component of the core. A function with any `pub`
//! that gets or gives a `&mut` to a model of a component, other than its `update` (a method of the
//! model or a free function of its module with that name), and a field of a model that is not
//! private, let code outside the component change it. The models of the root (`root`) count too.

use super::{Models, of_tests, parse, pillars, root, sources, type_name};
use std::path::{Path, PathBuf};
use std::{env, fs, iter};
use syn::ext::IdentExt;
use syn::visit;
use syn::visit::Visit;
use zendo_test_support::test_folder;

/// The models inside the model of a component that count as models of their own, though no
/// `update` names them: the laid rows of a thread and the limit of their memory (review W52X-8).
/// `Thread` is not in the list: the view and the tests read its 12 fields that are not private,
/// and tests call its `push` (13 more changers; plan S13a, step 3).
const INNER_MODELS: [&str; 2] = ["Laid", "Memory"];

/// The modules of the core that are no component: the parents and the shared types. A pillar
/// group (`agent`) or a child of a pillar (`jobs`) of the list stays out too.
const NOT_COMPONENTS: [&str; 5] = ["mod", "agent", "docs", "jobs", "shared"];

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
pub(crate) fn child(group: &[String], folder: &Path, c: &str) -> (Vec<String>, Vec<PathBuf>) {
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

/// True if a parameter of the function is a message: its type is `Msg` or ends with `Msg`, with
/// or without a reference.
fn takes_a_message(signature: &syn::Signature) -> bool {
    let name = |ty: &syn::Type| match ty {
        syn::Type::Reference(reference) => type_name(&reference.elem),
        other => type_name(other),
    };
    signature.inputs.iter().any(|input| matches!(input, syn::FnArg::Typed(typed) if name(&typed.ty).is_some_and(|name| name.ends_with("Msg"))))
}

/// True if a type gives a `&mut` to a model, alone or inside a different type: `&mut Board`,
/// `Option<&mut Board>`, `&mut [Tile]`.
pub(super) struct ToAModel<'m> {
    pub(super) models: &'m [String],
    /// `Self` is a model in the `impl` of a model, and can be one in a trait.
    pub(super) self_is_a_model: bool,
    pub(super) behind_mut: usize,
    pub(super) found: bool,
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

// MODEL-3, the acceptance test of model.md: only `update` changes the model of a component. Strict:
// the key "model_changers" stays at 0 (ADR 0050).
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
    let list: Vec<String> = found
        .iter()
        .map(|(path, what)| format!("{:4} {path}: {}", what.len(), what.join(", ")))
        .collect();
    assert!(
        list.is_empty(),
        "`model_changers`: a way past `update` into a model:\n{}",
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
fn a_function_of_the_unit_tests_is_no_changer() {
    // MODEL-3 (plan 8.3): a function that exists only in the unit tests of the crate is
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
