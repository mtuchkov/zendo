//! The models of the root, the files of a child of a group, and the tickets of a type, which only
//! the counting checks of `core_update.rs` read; they retire with it (12a.3). `src/core/app` holds
//! models that are no component with a file of their own in `src/core` (the chat view, the
//! transcript, the files, the pointer, the overlays). The root functions around them are code
//! outside them: a function of such a model that a root function can call, other than its
//! `update`, changes the model past its message.

use std::path::{Path, PathBuf};

use crate::app_graph::rust_files::{parse, sources, type_name};
use std::{fs, iter};
use syn::ext::IdentExt;
use syn::visit;
use syn::visit::Visit;

/// The folders of the root.
const ROOT: [&str; 1] = ["src/core/app"];

/// Types of the root with a `&mut self` function that are no model: `App` is the root itself (its
/// functions are the free functions of the root, COMP-1), and `Commands` holds the commands of
/// one step, which the model does not keep (MODEL-2).
const NOT_MODELS: [&str; 2] = ["App", "Commands"];

pub(crate) fn files() -> Vec<PathBuf> {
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
pub(crate) fn included(file: &Path) -> Vec<PathBuf> {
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

/// The types with a function of their own that takes `&mut self`.
#[derive(Default)]
struct Changed(Vec<String>);

impl<'ast> Visit<'ast> for Changed {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let changes = |inner: &syn::ImplItem| matches!(inner, syn::ImplItem::Fn(function) if function.sig.receiver().is_some_and(|receiver| receiver.mutability.is_some() && receiver.reference.is_some()));
        let name = type_name(&item.self_ty).filter(|name| {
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
        .for_each(|file| changed.visit_file(&parse(file)));
    changed.0
}

/// The free functions of a file that take `&mut App`: the functions of the root.
#[derive(Default)]
struct RootFunctions(Vec<String>);

impl<'ast> Visit<'ast> for RootFunctions {
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        let app = ["App".to_string()];
        let mut to_app = ToAModel {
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
        [vec![main.clone()], included_beside(&main), inside].concat(),
    )
}

/// The files that `file` includes with `#[path = "…"]` from its folder, and the files that these
/// include, but the unit tests (`*_tests.rs`).
fn included_beside(file: &Path) -> Vec<PathBuf> {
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
        .flat_map(|path| iter::once(path.clone()).chain(included_beside(&path)))
        .collect()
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
pub(crate) fn names_a_ticket(ty: &syn::Type) -> bool {
    let mut found = TicketIn(false);
    found.visit_type(ty);
    found.0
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
}
