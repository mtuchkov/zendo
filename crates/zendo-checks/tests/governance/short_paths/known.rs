//! What the rewrite knows of the whole checkout: the names that start an absolute path, the names
//! of a type that two modules define, the variants that the docs group wraps with a `From`, and
//! the module of each file.

use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::path::{Component, Path};

/// The knowledge of the checkout that the rewrite of one file needs.
#[derive(Default)]
pub struct Known {
    /// The first names of an absolute path: `crate`, `std`, the package and its dependencies.
    pub roots: BTreeSet<String>,
    /// The names of a type, a trait, a constant or a static that two places define, and the
    /// names that read better with their module (`Result`, `Error`): a file names such an item
    /// with its module (`docs::News`), not by a `use` of the item.
    pub ambiguous: BTreeSet<String>,
    /// The variants of `docs::News` and of `docs::Cmd` that a `From` of the docs group makes
    /// from the news or the command of its child (`src/core/docs/wrap.rs`).
    pub wraps: BTreeSet<(String, String)>,
}

/// The names that the prelude of Rust brings: a `use` of an item with such a name would hide it.
const PRELUDE: [&str; 33] = [
    "Option",
    "Some",
    "None",
    "Result",
    "Ok",
    "Err",
    "Box",
    "String",
    "Vec",
    "ToString",
    "ToOwned",
    "Clone",
    "Copy",
    "Send",
    "Sync",
    "Sized",
    "Unpin",
    "Drop",
    "Fn",
    "FnMut",
    "FnOnce",
    "AsRef",
    "AsMut",
    "Into",
    "From",
    "Default",
    "Iterator",
    "IntoIterator",
    "Extend",
    "DoubleEndedIterator",
    "ExactSizeIterator",
    "TryFrom",
    "TryInto",
];

/// Names of std that stand for an item of many modules (`io::Result`, `fmt::Error`).
const WITH_MODULE: [&str; 2] = ["Result", "Error"];

/// The first names of an absolute path in the code of the package of `cargo_toml`: `crate`,
/// `std`, the package, and each of its dependencies, with `_` for `-`. `core` and `alloc` are
/// no roots: the code names its own module `core`.
pub fn roots(cargo_toml: &str) -> BTreeSet<String> {
    let table: toml::Table = cargo_toml.parse().unwrap();
    let package = table["package"]["name"].as_str().unwrap().replace('-', "_");
    let kinds = ["dependencies", "dev-dependencies", "build-dependencies"];
    let targets = table
        .get("target")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(|t| t.values());
    let tables = iter::once(&table).chain(targets.filter_map(toml::Value::as_table));
    let deps = tables
        .flat_map(|t| kinds.iter().filter_map(|k| t.get(*k)?.as_table()))
        .flat_map(|t| t.keys());
    let names = deps.map(|name| name.replace('-', "_")).chain([
        package,
        "crate".to_string(),
        "std".to_string(),
    ]);
    names.collect()
}

/// The names that need their module: those of the prelude, `Result` and `Error`, and each name
/// that two places of `files` define as a type, a trait, a constant or a static.
pub fn ambiguous(files: &[(String, String)]) -> BTreeSet<String> {
    let mut places: BTreeMap<String, BTreeSet<(String, Vec<String>)>> = BTreeMap::new();
    for (path, text) in files {
        let Ok(file) = syn::parse_file(text) else {
            continue;
        };
        defined(&file.items, &mut Vec::new(), &mut |name, module| {
            places
                .entry(name)
                .or_default()
                .insert((path.clone(), module.to_vec()));
        });
    }
    let twice = places
        .into_iter()
        .filter(|(_, at)| at.len() > 1)
        .map(|(name, _)| name);
    twice
        .chain(PRELUDE.iter().chain(&WITH_MODULE).map(|n| n.to_string()))
        .collect()
}

/// Calls `each` with the name and the inline module of each type, trait, constant and static
/// of `items`.
fn defined(items: &[syn::Item], module: &mut Vec<String>, each: &mut dyn FnMut(String, &[String])) {
    for item in items {
        let name = match item {
            syn::Item::Struct(i) => Some(&i.ident),
            syn::Item::Enum(i) => Some(&i.ident),
            syn::Item::Union(i) => Some(&i.ident),
            syn::Item::Trait(i) => Some(&i.ident),
            syn::Item::Type(i) => Some(&i.ident),
            syn::Item::Const(i) => Some(&i.ident),
            syn::Item::Static(i) => Some(&i.ident),
            syn::Item::Mod(m) => {
                module.push(m.ident.to_string());
                defined(
                    m.content.as_ref().map_or(&[][..], |(_, items)| items),
                    module,
                    each,
                );
                module.pop();
                None
            }
            _ => None,
        };
        if let Some(name) = name {
            each(name.to_string(), module);
        }
    }
}

/// The variants that the `impl From<..> for News` and `impl From<..> for Cmd` of `text` build:
/// (`News`, `Library`) for `fn from(news) -> Self { News::Library(news) }`.
pub fn wraps(text: &str) -> BTreeSet<(String, String)> {
    let file = syn::parse_file(text).unwrap();
    let impls = file.items.iter().filter_map(|item| match item {
        syn::Item::Impl(i)
            if i.trait_
                .as_ref()
                .is_some_and(|(_, t, _)| t.segments.last().is_some_and(|s| s.ident == "From")) =>
        {
            Some(i)
        }
        _ => None,
    });
    let bodies = impls
        .flat_map(|i| i.items.iter())
        .filter_map(|item| match item {
            syn::ImplItem::Fn(f) => f.block.stmts.last(),
            _ => None,
        });
    let built = bodies.filter_map(|stmt| match stmt {
        syn::Stmt::Expr(syn::Expr::Call(call), None) => match &*call.func {
            syn::Expr::Path(p) => Some(
                p.path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        },
        _ => None,
    });
    built
        .filter_map(|path| match &path[..] {
            [enum_, variant] => Some((enum_.clone(), variant.clone())),
            _ => None,
        })
        .collect()
}

/// The files that a `#[path = "<file>"]` loads, each a path from the checkout, with the file
/// that declares it and the name of the module: `src/core/app/msg_kind.rs` is `kind` of
/// `src/core/app/msg.rs`.
pub fn loaded(files: &[(String, String)]) -> BTreeMap<String, (String, String)> {
    let mark = "#[path = \"";
    let mut found = BTreeMap::new();
    for (path, text) in files {
        let dir = Path::new(path).parent().unwrap_or(Path::new(""));
        for (at, _) in text.match_indices(mark) {
            let rest = &text[at + mark.len()..];
            let Some((target, after)) = rest.split_once("\"]") else {
                continue;
            };
            let line = after
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .unwrap_or("");
            let Some(name) = line
                .split("mod ")
                .nth(1)
                .map(|n| n.trim_end_matches(';').trim())
            else {
                continue;
            };
            found.insert(normal(&dir.join(target)), (path.clone(), name.to_string()));
        }
    }
    found
}

/// `path` with each `..` taken away with the folder before it, as text.
fn normal(path: &Path) -> String {
    let parts = path.components().fold(Vec::new(), |mut out, part| {
        if part == Component::ParentDir {
            out.pop();
        } else {
            out.push(part.as_os_str().to_string_lossy().into_owned());
        }
        out
    });
    parts.join("/")
}

/// The module of the file `rel`, a path from the checkout, from `crate`: `src/core/docs/mod.rs` is
/// `crate::core::docs`; a file that another loads with `#[path]` (`loaded`) is the module that
/// the other declares there; a root of a crate (`src/lib.rs`, `tests/<program>/main.rs`) is
/// `crate`, and `tests/common/` is `crate::common` of each program. A file of a crate of `crates/`
/// is a module of its crate, as a file of the root package is.
pub fn module_of(rel: &str, loaded: &BTreeMap<String, (String, String)>) -> Vec<String> {
    if let Some((includer, name)) = loaded.get(rel).filter(|(_, name)| name != "common") {
        let mut module = module_of(includer, loaded);
        module.push(name.clone());
        return module;
    }
    let parts: Vec<String> = Path::new(rel)
        .with_extension("")
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let names: Vec<&str> = parts.iter().map(String::as_str).collect();
    let inner: &[String] = match names[..] {
        ["build"]
        | ["src", "lib" | "main"]
        | ["src", "bin", _, "main"]
        | ["src", "bin", _]
        | ["tests", _, "main"]
        | ["crates", _, "src", "lib" | "main"]
        | ["crates", _, "tests", _, "main"] => &[],
        ["crates", _, "src", ..] => &parts[3..],
        ["crates", _, "tests", ..] => &parts[4..],
        ["tests", "common", ..] => &parts[1..],
        ["src", "bin", _, ..] => &parts[3..],
        ["tests", ..] => &parts[2..],
        _ => &parts[1..],
    };
    iter::once("crate".to_string())
        .chain(inner.iter().cloned())
        .filter(|p| p != "mod")
        .collect()
}
