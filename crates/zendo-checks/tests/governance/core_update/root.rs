//! The models of the root (MODEL-3, COMP-11): `src/core/app` holds models that are no component
//! with a file of their own in `src/core` (the chat view, the transcript, the files, the pointer,
//! the overlays). The root functions around them are code outside
//! them: a function of such a model that a root function can call, other than its `update`,
//! changes the model past its message.

use std::path::{Path, PathBuf};

use std::{fs, iter};
use syn::visit::Visit;

/// The folders of the root.
const ROOT: [&str; 1] = ["src/core/app"];

/// Types of the root with a `&mut self` function that are no model: `App` is the root itself (its
/// functions are the free functions of the root, COMP-1), and `Commands` holds the commands of
/// one step, which the model does not keep (`the_model_holds_no_command`).
const NOT_MODELS: [&str; 2] = ["App", "Commands"];

fn files() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = ROOT
        .iter()
        .flat_map(|dir| {
            fs::read_dir(zendo_checks::at(dir))
                .unwrap()
                .flatten()
                .map(|entry| Path::new(dir).join(entry.file_name()))
        })
        .filter(|path| {
            path.extension().is_some_and(|x| x == "rs")
                && !path.to_string_lossy().ends_with("_tests.rs")
        })
        .collect();
    found.sort();
    found
}

/// The files that `file` includes with `#[path]`, and the ones that they include.
fn included(file: &Path) -> Vec<PathBuf> {
    let text = fs::read_to_string(zendo_checks::at(file)).unwrap();
    let names = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("#[path = \"")?.strip_suffix("\"]"))
        .filter(|name| !name.ends_with("_tests.rs"));
    let direct: Vec<PathBuf> = names.map(|name| file.with_file_name(name)).collect();
    direct
        .iter()
        .cloned()
        .chain(direct.iter().flat_map(|child| included(child)))
        .collect()
}

/// Each module of the root with its files, the file of the module first: a file that another
/// includes with `#[path]` is a part of that module. The module is its path from `crate`.
pub fn modules() -> Vec<(Vec<String>, Vec<PathBuf>)> {
    let all = files();
    let parts: Vec<PathBuf> = all.iter().flat_map(|file| included(file)).collect();
    let home = |file: &Path| {
        let folder = file
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
        ["crate", "core", &folder]
            .iter()
            .map(ToString::to_string)
            .chain((stem != "mod").then_some(stem))
            .collect::<Vec<_>>()
    };
    all.iter()
        .filter(|file| !parts.contains(file))
        .map(|file| {
            (
                home(file),
                iter::once(file.clone()).chain(included(file)).collect(),
            )
        })
        .collect()
}

/// The types with a function of their own that takes `&mut self`.
#[derive(Default)]
struct Changed(Vec<String>);

impl<'ast> Visit<'ast> for Changed {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let changes = |inner: &syn::ImplItem| matches!(inner, syn::ImplItem::Fn(function) if function.sig.receiver().is_some_and(|receiver| receiver.mutability.is_some() && receiver.reference.is_some()));
        let name = super::type_name(&item.self_ty).filter(|name| {
            item.trait_.is_none()
                && item.items.iter().any(changes)
                && !NOT_MODELS.contains(&name.as_str())
        });
        self.0.extend(name.filter(|name| !self.0.contains(name)));
    }
}

/// The models of the root: each type of its files that a function of its own changes.
pub fn models() -> Vec<String> {
    changed_in(&files())
}

/// The types of `files` that a function of their own changes: a model inside a model of a
/// component, such as the laid rows of a thread (review W52X-8).
pub fn changed_in(files: &[PathBuf]) -> Vec<String> {
    let mut changed = Changed::default();
    files
        .iter()
        .for_each(|file| changed.visit_file(&super::parse(file)));
    changed.0
}

/// The types that a file declares.
#[derive(Default)]
struct Declared(Vec<String>);

impl<'ast> Visit<'ast> for Declared {
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        self.0.push(item.ident.to_string());
    }

    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        self.0.push(item.ident.to_string());
    }
}

/// The free functions of a file that take `&mut App`: the functions of the root.
#[derive(Default)]
struct RootFunctions(Vec<String>);

impl<'ast> Visit<'ast> for RootFunctions {
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        let app = ["App".to_string()];
        let mut to_app = super::ToAModel {
            models: &app,
            self_is_a_model: false,
            behind_mut: 0,
            found: false,
        };
        function
            .sig
            .inputs
            .iter()
            .for_each(|input| to_app.visit_fn_arg(input));
        self.0
            .extend(to_app.found.then(|| function.sig.ident.to_string()));
    }
}

/// The root functions of `text`.
pub fn root_functions(text: &str) -> Vec<String> {
    let mut found = RootFunctions::default();
    found.visit_file(&syn::parse_file(text).unwrap());
    found.0
}

/// The models of the root that `text` declares.
fn declared(text: &str, models: &[String]) -> Vec<String> {
    let mut found = Declared::default();
    found.visit_file(&syn::parse_file(text).unwrap());
    found
        .0
        .into_iter()
        .filter(|name| models.contains(name))
        .collect()
}

/// The root functions that can reach the private fields of a model of the root: those of the
/// file that declares it, and of the files that this file includes with `#[path]`.
pub fn beside_a_model() -> Vec<String> {
    let models = models();
    let read = |file: &Path| fs::read_to_string(zendo_checks::at(file)).unwrap();
    let of_a_model = |file: &PathBuf| {
        let names = declared(&read(file), &models);
        let inside: Vec<PathBuf> = iter::once(file.clone()).chain(included(file)).collect();
        let found = move |inner: PathBuf| {
            root_functions(&read(&inner))
                .into_iter()
                .map(move |name| format!("{}: fn {name}", inner.display()))
        };
        inside
            .into_iter()
            .filter(move |_| !names.is_empty())
            .flat_map(found)
            .collect::<Vec<_>>()
    };
    files().iter().flat_map(of_a_model).collect()
}

#[test]
fn a_function_with_mut_app_is_a_root_function() {
    // S13B-3: the mutation of the review, `m3_root`, is seen; a reader and a function of the
    // model are not.
    let code = "pub struct Pointer { grab: Option<u8> }
        impl Pointer { pub fn update(&mut self, msg: Msg) {} }
        pub(crate) fn m3_root(app: &mut App) { app.pointer.grab = None; }
        fn m3_cmds(cmds: &mut Commands, app: &mut crate::core::app::App) {}
        pub fn reads(app: &App) -> bool { app.pointer.grab.is_some() }";
    assert_eq!(root_functions(code), ["m3_root", "m3_cmds"]);
    assert_eq!(declared(code, &["Pointer".to_string()]), ["Pointer"]);
}
