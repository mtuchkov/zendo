//! CORE-8: the paths of a file that reach the runtime, found in the syntax tree: each `use` tree
//! with its groups and renames, and each path of the code, also in the tokens of a macro, with its
//! first name resolved by the `use` items of the file. A path reaches the runtime when `runtime`
//! comes after its names of the root of the crate (`crate`, `zendo`, `super`, `self`); the core has
//! no module of that name.
use syn::visit::Visit;

/// The names of the root of the crate that a path can start with.
const ROOT: [&str; 4] = ["crate", "zendo", "super", "self"];

/// `path` names the runtime module of the crate, or a name in it.
fn reaches(path: &[String]) -> bool {
    let rooted = path
        .first()
        .is_some_and(|first| ROOT.contains(&first.as_str()));
    rooted
        && path
            .iter()
            .find(|name| !ROOT.contains(&name.as_str()))
            .is_some_and(|name| name == "runtime")
}

/// The names that the `use` items of a file bring, each with its full path.
#[derive(Default)]
struct Uses(Vec<(String, Vec<String>)>, Vec<Vec<String>>);

impl Uses {
    fn tree(&mut self, prefix: &[String], tree: &syn::UseTree) {
        let at = |name: &syn::Ident| {
            prefix
                .iter()
                .cloned()
                .chain([name.to_string()])
                .collect::<Vec<_>>()
        };
        match tree {
            syn::UseTree::Path(p) => self.tree(&at(&p.ident), &p.tree),
            syn::UseTree::Name(n) if n.ident == "self" => self
                .0
                .push((prefix.last().cloned().unwrap_or_default(), prefix.to_vec())),
            syn::UseTree::Name(n) => self.0.push((n.ident.to_string(), at(&n.ident))),
            syn::UseTree::Rename(r) => self.0.push((r.rename.to_string(), at(&r.ident))),
            syn::UseTree::Glob(_) => self.1.push(prefix.to_vec()),
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| self.tree(prefix, item)),
        }
    }

    /// The full path of `path`: its first name replaced by the path that a `use` gave it, until no
    /// `use` names it.
    fn resolve(&self, path: &[String]) -> Vec<String> {
        let mut full = path.to_vec();
        for _ in 0..8 {
            let Some((_, by)) = full.first().and_then(|first| {
                self.0
                    .iter()
                    .find(|(name, by)| name == first && by.as_slice() != [first.clone()])
            }) else {
                break;
            };
            full = by.iter().chain(&full[1..]).cloned().collect();
        }
        full
    }
}

impl<'ast> Visit<'ast> for Uses {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.tree(&[], &item.tree);
    }
}

/// The paths of `text` that reach the runtime, with the `use` items that bring a name of it.
pub fn of(text: &str) -> Vec<String> {
    let Ok(file) = syn::parse_file(text) else {
        return vec!["the file does not parse".into()];
    };
    let mut uses = Uses::default();
    uses.visit_file(&file);
    let mut paths = super::renderers::Paths(Vec::new());
    paths.visit_file(&file);
    let brought = uses
        .0
        .iter()
        .map(|(name, by)| (format!("use {} as {name}", by.join("::")), uses.resolve(by)))
        .chain(
            uses.1
                .iter()
                .map(|glob| (format!("use {}::*", glob.join("::")), uses.resolve(glob))),
        );
    let named = paths
        .0
        .iter()
        .map(|path| (path.join("::"), uses.resolve(path)));
    brought
        .chain(named)
        .filter(|(_, full)| reaches(full))
        .map(|(text, _)| text)
        .collect()
}

#[test]
fn each_way_to_reach_the_runtime_counts() {
    // CORE-8 (A12R-21): a full path, a rename in a braced `use`, a chain of `super`, an alias of
    // the crate, a glob, a path in a macro; a module of the same name of a crate of the system, a
    // word in a string and a field `runtime` do not count.
    for text in [
        "fn t() { let _ = crate::runtime::platform::clock::now(); }",
        "use crate::{runtime as rt}; fn t() { let _ = rt::clock::now(); }",
        "use super::super::super::runtime as rt; fn t() { let _ = rt::clock::now(); }",
        "use crate as c; fn t() { let _ = c::runtime::clock::now(); }",
        "use crate::runtime::*; fn t() {}",
        "fn t() { assert!(crate::runtime::platform::clock::now() == x); }",
    ] {
        assert!(!of(text).is_empty(), "the runtime: {text}");
    }
    for text in [
        "use tokio::runtime::Runtime; fn t() {}",
        "fn t() { let _ = \"the runtime does it\"; let _ = s.runtime; }",
    ] {
        assert!(of(text).is_empty(), "no runtime: {text}: {:?}", of(text));
    }
}
