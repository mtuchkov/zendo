//! MODEL-3: only `update` changes the model of a component of the core. A function with any
//! `pub` that gets a `&mut` to a model of a component, other than its `update` (or the update of a
//! part: a method of the model that takes a message), and a field of a
//! model that is not private, let code outside the component change it. Their number is the
//! baseline `model_changers` of tests/core-baseline.toml during the move (ADR 0028); it only goes
//! down.

use std::path::{Path, PathBuf};

use syn::ext::IdentExt;
use syn::visit::Visit;

/// The files of the core that are no component: the parents and the shared types.
const NOT_COMPONENTS: [&str; 5] = ["mod", "agent", "docs", "jobs", "shared"];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") && !path.to_string_lossy().ends_with("_tests.rs") {
            out.push(path);
        }
    }
}

/// Each component of the core with its files: `src/core/<name>.rs` and the files of its folder.
fn components() -> Vec<(String, Vec<PathBuf>)> {
    let core = Path::new("src/core");
    let mut names: Vec<String> = std::fs::read_dir(core)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|x| x == "rs"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .filter(|name| !name.ends_with("_tests") && !NOT_COMPONENTS.contains(&name.as_str()))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|name| {
            let mut files = vec![core.join(format!("{name}.rs"))];
            if core.join(&name).is_dir() {
                sources(&core.join(&name), &mut files);
            }
            (name, files)
        })
        .collect()
}

fn parse(file: &Path) -> syn::File {
    syn::parse_file(&std::fs::read_to_string(file).unwrap()).unwrap()
}

fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(named) => named.path.segments.last().map(|segment| segment.ident.unraw().to_string()),
        _ => None,
    }
}

/// The models of the files: each type that has a method `update`.
#[derive(Default)]
struct Models {
    found: Vec<String>,
}

impl<'ast> Visit<'ast> for Models {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let has_update = item.items.iter().any(|inner| matches!(inner, syn::ImplItem::Fn(function) if function.sig.ident == "update"));
        self.found.extend(type_name(&item.self_ty).filter(|_| item.trait_.is_none() && has_update));
    }

    // A free `update(model: &mut Model, msg)` names its model in its first parameter.
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        let first = function.sig.inputs.first().filter(|_| function.sig.ident == "update");
        if let Some(syn::FnArg::Typed(typed)) = first
            && let syn::Type::Reference(reference) = &*typed.ty
            && reference.mutability.is_some()
        {
            self.found.extend(type_name(&reference.elem));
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
        syn::visit::visit_type_reference(self, reference);
        self.behind_mut -= mutable;
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let name = path.segments.last().map(|segment| segment.ident.unraw().to_string()).unwrap_or_default();
        let is_a_model = self.models.contains(&name) || (name == "Self" && self.self_is_a_model);
        self.found |= self.behind_mut > 0 && is_a_model;
        syn::visit::visit_path(self, path);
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
    /// The name of the component.
    component: String,
    self_is_a_model: bool,
}

impl Changers<'_> {
    fn changes_a_model(&self, signature: &syn::Signature) -> bool {
        let mut to_a_model = ToAModel { models: self.models, self_is_a_model: self.self_is_a_model, behind_mut: 0, found: false };
        for input in &signature.inputs {
            match input {
                syn::FnArg::Receiver(receiver) => to_a_model.visit_type(&receiver.ty),
                syn::FnArg::Typed(typed) => to_a_model.visit_type(&typed.ty),
            }
        }
        to_a_model.found
    }

    /// The visibility lets code outside the component reach it: any `pub` but `pub(super)` in
    /// a file of the folder of the component, whose parent module is the component itself.
    fn outside(&self, visibility: &syn::Visibility) -> bool {
        match visibility {
            syn::Visibility::Inherited => false,
            syn::Visibility::Restricted(r) if self.in_folder && (r.path.is_ident("super") || r.path.is_ident("self")) => false,
            // `pub(in crate::core::<component>)`: only the component sees it.
            syn::Visibility::Restricted(r) => {
                let path: Vec<String> = r.path.segments.iter().map(|segment| segment.ident.to_string()).collect();
                !(path.len() >= 3 && path[0] == "crate" && path[1] == "core" && path[2] == self.component)
            }
            _ => true,
        }
    }

    fn check(&mut self, visibility: &syn::Visibility, signature: &syn::Signature) {
        let reachable = self.in_a_trait || self.outside(visibility);
        // The `update` of a model, as a method or as a free function of its component; a method
        // of a model that takes a message of one of its parts is the `update` of that part.
        let takes_a_msg = signature.inputs.iter().any(|input| matches!(input, syn::FnArg::Typed(typed) if type_name(&typed.ty).is_some_and(|name| name.ends_with("Msg"))));
        let is_the_update = (signature.ident == "update" && (self.in_a_model || !self.in_an_impl)) || (self.in_a_model && takes_a_msg);
        if reachable && !is_the_update && self.changes_a_model(signature) {
            self.found.push(format!("fn {}", signature.ident));
        }
    }
}

impl<'ast> Visit<'ast> for Changers<'_> {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let of_a_model = type_name(&item.self_ty).is_some_and(|name| self.models.contains(&name));
        let outer = (self.in_a_trait, self.in_a_model, self.self_is_a_model, self.in_an_impl);
        (self.in_a_trait, self.in_a_model, self.self_is_a_model, self.in_an_impl) = (item.trait_.is_some(), item.trait_.is_none() && of_a_model, of_a_model, true);
        syn::visit::visit_item_impl(self, item);
        (self.in_a_trait, self.in_a_model, self.self_is_a_model, self.in_an_impl) = outer;
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        let outer = (self.in_a_trait, self.self_is_a_model);
        (self.in_a_trait, self.self_is_a_model) = (true, true);
        syn::visit::visit_item_trait(self, item);
        (self.in_a_trait, self.self_is_a_model) = outer;
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        self.check(&function.vis, &function.sig);
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        self.check(&function.vis, &function.sig);
    }

    fn visit_trait_item_fn(&mut self, function: &'ast syn::TraitItemFn) {
        self.check(&syn::Visibility::Inherited, &function.sig);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let open: Vec<&syn::Field> = item.fields.iter().filter(|field| self.outside(&field.vis)).collect();
        if self.models.iter().any(|model| item.ident == model) {
            self.found.extend(open.iter().map(|_| format!("a field of {} that is not private", item.ident)));
        }
    }
}

#[test]
fn only_update_changes_the_model() {
    let mut found: Vec<(String, usize)> = Vec::new();
    for (component, files) in components() {
        let mut models = Models::default();
        files.iter().for_each(|file| models.visit_file(&parse(file)));
        for file in &files {
            let mut changers = Changers { models: &models.found, found: Vec::new(), in_a_trait: false, in_a_model: false, in_an_impl: false, in_folder: file.parent() != Some(Path::new("src/core")), component: component.clone(), self_is_a_model: false };
            changers.visit_file(&parse(file));
            if !changers.found.is_empty() {
                found.push((file.display().to_string(), changers.found.len()));
            }
        }
    }
    let text = std::fs::read_to_string("tests/core-baseline.toml").unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table["model_changers"].as_integer().unwrap()).unwrap();
    let total: usize = found.iter().map(|(_, n)| n).sum();
    let list: Vec<String> = found.iter().map(|(path, n)| format!("{n:4} {path}")).collect();
    assert_eq!(total, baseline, "`model_changers` in tests/core-baseline.toml is {baseline}, the code has {total}:\n{}", list.join("\n"));
}
