//! The paths that a file of the core names, resolved from `crate` (COMP-2): the `use` trees with
//! their groups and renames, and the paths in the code, with `super` and `self` resolved from the
//! module of the file.
use std::path::Path;
use syn::visit::Visit;

/// The module of a file of the core: `src/core/editor/read.rs` is `crate::core::editor::read`.
pub fn module_of(file: &Path) -> Vec<String> {
    let rest = file.strip_prefix("src").unwrap().with_extension("");
    std::iter::once("crate".to_string()).chain(rest.iter().map(|part| part.to_string_lossy().into_owned())).filter(|part| part != "mod").collect()
}

/// Each path that `text` names, from `crate`, when it starts with `crate`, `super` or `self`.
pub fn named(text: &str, module: &[String]) -> Vec<Vec<String>> {
    let Ok(file) = syn::parse_file(text) else { return Vec::new() };
    let mut paths = Paths(Vec::new());
    paths.visit_file(&file);
    paths.0.into_iter().filter_map(|path| resolve(&path, module)).collect()
}

fn resolve(path: &[String], module: &[String]) -> Option<Vec<String>> {
    match path.first().map(String::as_str) {
        Some("crate") => Some(path.to_vec()),
        Some("self") => Some(module.iter().chain(&path[1..]).cloned().collect()),
        Some("super") => {
            let up = path.iter().take_while(|part| *part == "super").count();
            let base = &module[..module.len().saturating_sub(up)];
            Some(base.iter().chain(&path[up..]).cloned().collect())
        }
        _ => None,
    }
}

struct Paths(Vec<Vec<String>>);

impl Paths {
    fn tree(&mut self, prefix: &[String], tree: &syn::UseTree) {
        let at = |name: &syn::Ident| prefix.iter().cloned().chain(std::iter::once(name.to_string())).collect::<Vec<_>>();
        match tree {
            syn::UseTree::Path(p) => self.tree(&at(&p.ident), &p.tree),
            syn::UseTree::Name(n) => self.0.push(at(&n.ident)),
            syn::UseTree::Rename(r) => self.0.push(at(&r.ident)),
            syn::UseTree::Glob(_) => self.0.push(prefix.to_vec()),
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| self.tree(prefix, item)),
        }
    }
}

impl<'ast> Visit<'ast> for Paths {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.tree(&[], &item.tree);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.0.push(path.segments.iter().map(|segment| segment.ident.to_string()).collect());
        syn::visit::visit_path(self, path);
    }
}
