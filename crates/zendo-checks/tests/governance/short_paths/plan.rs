//! The choice of the short name of each absolute path, and of the `use` item that brings it.
//!
//! A path to a type, a trait, a constant or a static (`crate::core::docs::Docs`) becomes its
//! name with a `use` of the item, when the name is free in the scope and no two places define it;
//! else, and for a path to a function or a module (`std::fs::read`), it becomes the name of its
//! module with a `use` of the module (`docs::News`, `fs::read`). A module name that is taken gets
//! a name with its parent: `use crate::docs as crate_docs;`. A path of the module of the scope,
//! or of one of its children, needs no `use`. A `use` that the scope has is used again.

use std::collections::{BTreeMap, BTreeSet};

use super::known::Known;
use super::scan::{Found, Scan, Scope};
use super::text::Edit;

/// A `use` item to add: its scope, its path, the name that it brings, and the conditions of the
/// paths that need it (an empty one: a path with no `#[cfg]`).
pub struct Import {
    pub scope: usize,
    pub path: Vec<String>,
    pub name: String,
    pub gates: BTreeSet<Vec<String>>,
}

/// The short form of one path: the names up to `last` become `with`, with a `use` of `import`.
struct Short {
    last: usize,
    with: String,
    import: Option<Vec<String>>,
}

/// The edits of the paths of `scan`, and the `use` items that they need.
pub fn plan(scan: &Scan, known: &Known) -> (Vec<Edit>, Vec<Import>) {
    let mut edits = Vec::new();
    let mut imports: BTreeMap<(usize, Vec<String>, String), BTreeSet<Vec<String>>> =
        BTreeMap::new();
    for (index, scope) in scan.scopes.iter().enumerate() {
        let found: Vec<&Found> = scan
            .found
            .iter()
            .filter(|f| f.scope == index && !shadowed(f, scope))
            .collect();
        let choice = Choice::of(scope, &found, known);
        for f in found {
            let Some(short) = choice.short(f) else {
                continue;
            };
            edits.push(Edit {
                from: f.spans[0].0,
                to: f.spans[short.last].1,
                with: short.with.clone(),
            });
            if let Some(path) = short.import {
                imports
                    .entry((index, path, short.with))
                    .or_default()
                    .insert(f.gate.clone());
            }
        }
    }
    let imports = imports
        .into_iter()
        .map(|((scope, path, name), gates)| Import {
            scope,
            path,
            name,
            gates,
        })
        .collect();
    (edits, imports)
}

/// Whether the first name of the path is a name of the scope that hides a crate; a function, a
/// constant or a static, and an item of that crate with its name (the macro
/// `proptest::prelude::proptest`), hide nothing.
fn shadowed(found: &Found, scope: &Scope) -> bool {
    let root = &found.names[0];
    let own = scope
        .names
        .get(root)
        .is_some_and(|path| path.len() > 1 && path[0] == *root);
    root != "crate" && scope.taken.contains(root) && !scope.values.contains(root) && !own
}

/// The index of the name of the item of a path: its first name after the root with a capital,
/// or a C type of libc (`libc::c_int::MAX`); none for a path of lower-case names.
fn item_at(names: &[String]) -> Option<usize> {
    let item = |n: &String| n.starts_with(char::is_uppercase) || n.starts_with("c_");
    names.iter().skip(1).position(item).map(|at| at + 1)
}

/// The names with `as` of the modules `paths`, which share their last name: each the last names
/// of its path joined by `_`, as few as make them differ and free (`core_docs`, `crate_docs`).
fn aliases(paths: &BTreeSet<Vec<String>>, taken: &BTreeSet<String>) -> Vec<String> {
    let longest = paths.iter().map(Vec::len).max().unwrap_or(0);
    let named = |depth: usize| {
        paths
            .iter()
            .map(|p| p[p.len().saturating_sub(depth + 1)..].join("_"))
            .collect::<Vec<_>>()
    };
    let fits = |names: &Vec<String>| {
        names.iter().collect::<BTreeSet<_>>().len() == names.len()
            && names.iter().all(|n| !taken.contains(n))
    };
    (1..longest)
        .map(named)
        .find(fits)
        .unwrap_or_else(|| panic!("no free names with `as` for {paths:?}"))
}

/// The names that a scope gives to items and to modules.
struct Choice<'a> {
    scope: &'a Scope,
    /// The item paths that take the name of their item.
    items: BTreeSet<Vec<String>>,
    /// The module paths that take their own name, or another one, by the path.
    modules: BTreeMap<Vec<String>, String>,
}

impl<'a> Choice<'a> {
    fn of(scope: &'a Scope, found: &[&Found], known: &'a Known) -> Self {
        let mut choice = Choice {
            scope,
            items: BTreeSet::new(),
            modules: BTreeMap::new(),
        };
        let mut by_name: BTreeMap<String, BTreeSet<Vec<String>>> = BTreeMap::new();
        for f in found {
            if let Some(k) = item_at(&f.names).filter(|k| {
                *k >= 2 && !choice.own(&f.names[..*k]) && choice.reuse(&f.names[..=*k]).is_none()
            }) {
                by_name
                    .entry(f.names[k].clone())
                    .or_default()
                    .insert(f.names[..=k].to_vec());
            }
        }
        let free = |name: &String| !scope.taken.contains(name) && !known.ambiguous.contains(name);
        choice.items = by_name
            .iter()
            .filter(|(name, paths)| paths.len() == 1 && free(name))
            .flat_map(|(_, paths)| paths.iter().cloned())
            .collect();
        let mut by_module: BTreeMap<String, BTreeSet<Vec<String>>> = BTreeMap::new();
        for module in found.iter().filter_map(|f| choice.module_of(&f.names)) {
            by_module
                .entry(module.last().unwrap().clone())
                .or_default()
                .insert(module);
        }
        for (name, paths) in by_module {
            let alone =
                paths.len() == 1 && !scope.taken.contains(&name) && !known.roots.contains(&name);
            let names = if alone {
                vec![name]
            } else {
                aliases(&paths, &scope.taken)
            };
            choice.modules.extend(paths.into_iter().zip(names));
        }
        choice
    }

    /// The module that a path needs a new `use` of, if it needs one.
    fn module_of(&self, names: &[String]) -> Option<Vec<String>> {
        let module = match item_at(names) {
            Some(k) if k < 2 => return None,
            Some(k)
                if self.own(&names[..k])
                    || self.reuse(&names[..=k]).is_some()
                    || self.items.contains(&names[..=k]) =>
            {
                return None;
            }
            Some(k) => names[..k].to_vec(),
            None if names.len() < 3 => return None,
            None => names[..names.len() - 1].to_vec(),
        };
        let own_child = self.own(&module[..module.len() - 1]);
        (!own_child && self.reuse(&module).is_none()).then_some(module)
    }

    /// Whether `module` is the module of the scope.
    fn own(&self, module: &[String]) -> bool {
        self.scope.module == module
    }

    /// The name that a `use` of the scope gives to `path`.
    fn reuse(&self, path: &[String]) -> Option<&String> {
        self.scope.imports.get(path)
    }

    /// The short form of the path of `found`.
    fn short(&self, found: &Found) -> Option<Short> {
        let names = &found.names;
        if let Some(k) = item_at(names) {
            if k < 2 {
                return None;
            }
            let item = &names[..=k];
            if self.own(&names[..k]) {
                return Some(Short {
                    last: k,
                    with: names[k].clone(),
                    import: None,
                });
            }
            if let Some(name) = self.reuse(item) {
                return Some(Short {
                    last: k,
                    with: name.clone(),
                    import: None,
                });
            }
            if self.items.contains(item) {
                return Some(Short {
                    last: k,
                    with: names[k].clone(),
                    import: Some(item.to_vec()),
                });
            }
            return Some(self.module(&names[..k]));
        }
        (names.len() >= 3).then(|| self.module(&names[..names.len() - 1]))
    }

    /// The short form of the names of `module`, the start of a path.
    fn module(&self, module: &[String]) -> Short {
        let last = module.len() - 1;
        if self.own(&module[..last]) {
            return Short {
                last,
                with: module[last].clone(),
                import: None,
            };
        }
        if let Some(name) = self.reuse(module) {
            return Short {
                last,
                with: name.clone(),
                import: None,
            };
        }
        let name = self
            .modules
            .get(module)
            .cloned()
            .unwrap_or_else(|| module[last].clone());
        Short {
            last,
            with: name,
            import: Some(module.to_vec()),
        }
    }
}
