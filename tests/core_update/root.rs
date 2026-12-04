//! The models of the root (MODEL-3, COMP-11): `src/core/app` and `src/core/work` hold models that
//! are no component with a file of their own in `src/core` (the chat view, the transcript, the
//! files, the delta, the pointer, the overlays). The root functions around them are code outside
//! them: a function of such a model that a root function can call, other than its `update`,
//! changes the model past its message.

use std::path::{Path, PathBuf};

use syn::visit::Visit;

/// The folders of the root.
const ROOT: [&str; 2] = ["src/core/app", "src/core/work"];

/// Types of the root with a `&mut self` function that are no model: `App` is the root itself (its
/// functions are the free functions of the root, COMP-1), and `Commands` holds the commands of
/// one step, which the model does not keep (`the_model_holds_no_command`).
const NOT_MODELS: [&str; 2] = ["App", "Commands"];

fn files() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = ROOT.iter().flat_map(|dir| std::fs::read_dir(dir).unwrap().flatten().map(|entry| entry.path())).filter(|path| path.extension().is_some_and(|x| x == "rs") && !path.to_string_lossy().ends_with("_tests.rs")).collect();
    found.sort();
    found
}

/// The files that `file` includes with `#[path]`, and the ones that they include.
fn included(file: &Path) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(file).unwrap();
    let names = text.lines().filter_map(|line| line.trim().strip_prefix("#[path = \"")?.strip_suffix("\"]")).filter(|name| !name.ends_with("_tests.rs"));
    let direct: Vec<PathBuf> = names.map(|name| file.with_file_name(name)).collect();
    direct.iter().cloned().chain(direct.iter().flat_map(|child| included(child))).collect()
}

/// Each module of the root with its files, the file of the module first: a file that another
/// includes with `#[path]` is a part of that module. The module is its path from `crate`.
pub fn modules() -> Vec<(Vec<String>, Vec<PathBuf>)> {
    let all = files();
    let parts: Vec<PathBuf> = all.iter().flat_map(|file| included(file)).collect();
    let home = |file: &Path| {
        let folder = file.parent().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
        ["crate", "core", &folder].iter().map(ToString::to_string).chain((stem != "mod").then_some(stem)).collect::<Vec<_>>()
    };
    all.iter().filter(|file| !parts.contains(file)).map(|file| (home(file), std::iter::once(file.clone()).chain(included(file)).collect())).collect()
}

/// The types with a function of their own that takes `&mut self`.
#[derive(Default)]
struct Changed(Vec<String>);

impl<'ast> Visit<'ast> for Changed {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let changes = |inner: &syn::ImplItem| matches!(inner, syn::ImplItem::Fn(function) if function.sig.receiver().is_some_and(|receiver| receiver.mutability.is_some() && receiver.reference.is_some()));
        let name = super::type_name(&item.self_ty).filter(|name| item.trait_.is_none() && item.items.iter().any(changes) && !NOT_MODELS.contains(&name.as_str()));
        self.0.extend(name.filter(|name| !self.0.contains(name)));
    }
}

/// The models of the root: each type of its files that a function of its own changes.
pub fn models() -> Vec<String> {
    let mut changed = Changed::default();
    files().iter().for_each(|file| changed.visit_file(&super::parse(file)));
    changed.0
}
