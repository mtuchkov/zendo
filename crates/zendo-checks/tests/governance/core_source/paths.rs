//! The paths that a file of the core names, resolved from `crate` (COMP-2): the `use` trees with
//! their groups and renames, and the paths in the code, with `super` and `self` resolved from the
//! module of the file.
use std::path::{Path, PathBuf};
use std::{fs, iter};

use crate::app_graph::members;
use syn::visit;
use syn::visit::Visit;

/// The module of a file of the app: `src/core/docs/editor/read.rs` is
/// `crate::core::docs::editor::read`, a file that a sibling includes with `#[path]` is the
/// module that the sibling declares (`editor/geometry_make.rs` is
/// `crate::core::docs::editor::geometry::make`), and `lib.rs` is `crate`. A file of a crate of
/// the app in `crates/` is below the module of its crate (`app_graph::members`):
/// `crates/zendo-tea-demo/src/core/ui.rs` is `crate::tea_demo::core::ui`.
pub fn module_of(file: &Path) -> Vec<String> {
    if let Some((includer, name)) = included_by(file) {
        return module_of(&includer)
            .into_iter()
            .chain(iter::once(name))
            .collect();
    }
    let member = members::member_of(file);
    let folder = member.map_or("src", |member| member.src);
    let rest = file.strip_prefix(folder).unwrap().with_extension("");
    let root = rest == Path::new("lib");
    iter::once("crate".to_string())
        .chain(member.map(|member| member.module.to_string()))
        .filter(|part| !part.is_empty())
        .chain(rest.iter().map(|part| part.to_string_lossy().into_owned()))
        .filter(|part| part != "mod" && !(root && part == "lib"))
        .collect()
}

/// The sibling file that includes `file` with `#[path = "<name>"]`, and the name of the module
/// that it declares there.
fn included_by(file: &Path) -> Option<(PathBuf, String)> {
    let (dir, name) = (
        file.parent()?,
        file.file_name()?.to_string_lossy().into_owned(),
    );
    let mark = format!("#[path = \"{name}\"]");
    let siblings = fs::read_dir(zendo_checks::at(dir))
        .ok()?
        .flatten()
        .map(|entry| dir.join(entry.file_name()))
        .filter(|path| path != file && path.extension().is_some_and(|x| x == "rs"));
    siblings.into_iter().find_map(|sibling| {
        let text = fs::read_to_string(zendo_checks::at(&sibling)).ok()?;
        let after = &text[text.find(&mark)? + mark.len()..];
        let line = after.lines().map(str::trim).find(|line| !line.is_empty())?;
        let module = line
            .split("mod ")
            .nth(1)?
            .trim_end_matches(';')
            .trim()
            .to_string();
        Some((sibling, module))
    })
}

/// Each path that `text` names, from `crate`, when it starts with `crate`, `super` or `self`.
pub fn named(text: &str, module: &[String]) -> Vec<Vec<String>> {
    let Ok(file) = syn::parse_file(text) else {
        return Vec::new();
    };
    let mut paths = Paths(Vec::new());
    paths.visit_file(&file);
    paths
        .0
        .into_iter()
        .filter_map(|path| resolve(&path, module))
        .collect()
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
        let at = |name: &syn::Ident| {
            prefix
                .iter()
                .cloned()
                .chain(iter::once(name.to_string()))
                .collect::<Vec<_>>()
        };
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

    // A visibility names no item: `pub(in crate::core::docs)` only bounds who sees the item, as
    // the convention of the pillars asks (docs/zendo/internals/pillars.md, the term "Visible
    // outside a pillar").
    fn visit_vis_restricted(&mut self, _: &'ast syn::VisRestricted) {}

    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.0.push(
            path.segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect(),
        );
        visit::visit_path(self, path);
    }

    // syn does not read the tokens of a macro (`matches!`, `format!`): the paths in them come from
    // their tokens, `a :: b :: c`.
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        // A group prints with no space after its bracket: `(crate :: core`.
        let text = mac
            .tokens
            .to_string()
            .replace(['(', ')', '[', ']', '{', '}', ','], " ");
        let tokens: Vec<&str> = text.split_whitespace().collect();
        let ident = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_alphanumeric() || c == '_');
        let mut i = 0;
        while i < tokens.len() {
            let mut path = vec![tokens[i].to_string()];
            while ident(tokens[i])
                && i + 2 < tokens.len()
                && tokens[i + 1] == "::"
                && ident(tokens[i + 2])
            {
                path.push(tokens[i + 2].to_string());
                i += 2;
            }
            if path.len() > 1 {
                self.0.push(path);
            }
            i += 1;
        }
        visit::visit_macro(self, mac);
    }
}
