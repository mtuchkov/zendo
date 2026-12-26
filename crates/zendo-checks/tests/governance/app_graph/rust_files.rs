//! The Rust files of the app and their syntax trees, as the graph of the app reads them (ADR 0040):
//! the sources of a folder, the items of the tests, the name of a type and the models. These
//! helpers hold no rule of the core: the compiler and review hold those (ADR 0050).

use std::fs;
use std::path::{Path, PathBuf};
use syn::ext::IdentExt;
use syn::visit::Visit;

pub(crate) fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    files(dir, false, out);
}

/// The Rust files of `dir`; the unit tests too when `tests` says so.
pub(crate) fn files(dir: &Path, tests: bool, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(zendo_checks::at(dir)).unwrap().flatten() {
        let path = dir.join(entry.file_name());
        if zendo_checks::at(&path).is_dir() {
            files(&path, tests, out);
        } else if path.extension().is_some_and(|x| x == "rs")
            && (tests || !path.to_string_lossy().ends_with("_tests.rs"))
        {
            out.push(path);
        }
    }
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
