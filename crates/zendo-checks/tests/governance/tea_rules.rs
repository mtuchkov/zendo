//! The rules of the core that the compiler does not hold, as strict syntax checks (ADR 0050): the
//! model holds no handle, no command and no cell, and only `update` changes it (MODEL-2, MODEL-3,
//! COMMAND-6); the tests of the core wait for nothing (CORE-4); the models outside the core are
//! pure (A6W-8); a component names no neighbour (COMP-2) and the shared types name no component;
//! the core names no key but `esc` (KEYMAP-5); no function of the view takes `&mut App` (VIEW-1,
//! beside the type pins of its entries); each answer of the runtime has a ticket or a reason
//! (TICKET-1); `shared` holds no model and decides nothing (PILLAR-6, `shared`); and a pillar
//! declares each component visibly (the S6 guard, `pillars`). Each check asserts that it finds no
//! item: its key of the retired `tests/core-baseline.toml` is named in its test, at 0. The helpers
//! here and in the children (`sources`, `paths`, `members`, `pillars`, `Models`, `of_tests`,
//! `type_name`, `cells`) serve the graph of the app (`app_graph`) too.

use std::fs;
use std::path::{Path, PathBuf};
use syn::ext::IdentExt;
use syn::visit::Visit;

#[path = "tea_rules/cells.rs"]
pub(crate) mod cells;
#[path = "tea_rules/changers.rs"]
pub(crate) mod changers;
#[path = "tea_rules/commands.rs"]
mod commands;
#[path = "tea_rules/members.rs"]
pub(crate) mod members;
#[path = "tea_rules/neighbors.rs"]
mod neighbors;
#[path = "tea_rules/paths.rs"]
pub(crate) mod paths;
#[path = "tea_rules/pillars.rs"]
pub(crate) mod pillars;
#[path = "tea_rules/root.rs"]
pub(crate) mod root;
#[path = "tea_rules/shared.rs"]
mod shared;
#[path = "tea_rules/source.rs"]
mod source;
#[path = "tea_rules/tickets.rs"]
pub(crate) mod tickets;
#[path = "tea_rules/use_paths.rs"]
mod use_paths;
#[path = "tea_rules/view.rs"]
mod view;

/// The code that becomes the core, with the shared types of base, which the core re-exports
/// (ADR 0049): each check of the core reads them as before.
pub(crate) const CORE: [&str; 2] = ["src/core", "crates/zendo-base/src/core"];

pub(crate) fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    files(dir, false, out);
}

/// The Rust files of `dir`; the unit tests too when `tests` says so.
fn files(dir: &Path, tests: bool, out: &mut Vec<PathBuf>) {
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

/// The files of `folders` with their code lines: no comment line counts.
pub(crate) fn code(folders: &[&str]) -> Vec<(PathBuf, String)> {
    code_of(folders, false)
}

/// The files of `folders`, the unit tests too when `tests` says so, with their code lines; a path
/// of `folders` can be a file.
pub(crate) fn code_of(folders: &[&str], tests: bool) -> Vec<(PathBuf, String)> {
    let mut paths = Vec::new();
    let add = |paths: &mut Vec<PathBuf>, path: &Path| {
        if zendo_checks::at(path).is_file() {
            paths.push(path.to_path_buf())
        } else {
            files(path, tests, paths)
        }
    };
    folders
        .iter()
        .for_each(|folder| add(&mut paths, Path::new(folder)));
    paths.sort();
    let lines = |text: String| {
        text.lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    paths
        .into_iter()
        .map(|path| {
            (
                path.clone(),
                lines(fs::read_to_string(zendo_checks::at(path)).unwrap()),
            )
        })
        .collect()
}

/// The lines that hold one of `marks`, for each file that has one.
pub(crate) fn lines_with(files: &[(PathBuf, String)], marks: &[&str]) -> Vec<(String, usize)> {
    let count = |text: &String| {
        text.lines()
            .filter(|line| marks.iter().any(|mark| line.contains(mark)))
            .count()
    };
    files
        .iter()
        .map(|(path, text)| (path.display().to_string(), count(text)))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// The files with a line for each path of their `use` items, so that a mark finds a path of a
/// group (issue #304).
pub(crate) fn with_uses(files: Vec<(PathBuf, String)>) -> Vec<(PathBuf, String)> {
    files
        .into_iter()
        .map(|(path, text)| (path, use_paths::expanded(&text)))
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
