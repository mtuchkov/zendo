//! VIEW-4: the renderers that a file of the view names, found in the syntax tree (B4D-12): each
//! `use` tree with its groups, renames and globs, and each path of the code with its first name
//! resolved by the `use` items of its file and of the module of the view.
use syn::visit;
use syn::visit::Visit;

/// A function that renders: markdown, code, its highlight, a diff.
fn renders(path: &[String]) -> bool {
    let Some((name, module)) = path.split_last() else {
        return false;
    };
    let under = |m: &[&str]| {
        module.len() > m.len()
            && module[1..].starts_with(&m.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    };
    let name = name.as_str();
    (under(&["text", "markdown"])
        && (name.starts_with("render")
            || name.starts_with("inked")
            || ["count_rows", "diff_lines"].contains(&name)))
        || (under(&["text", "code"]) && ["render", "inked", "rows"].contains(&name))
        || (under(&["text", "highlight"]) && ["pieces", "file_pieces", "start"].contains(&name))
        || (under(&["docs", "delta"]) && ["compute", "rows", "unified"].contains(&name))
}

/// A module whose glob brings renderers.
fn renders_by_glob(module: &[String]) -> bool {
    let module: Vec<&str> = module.iter().map(String::as_str).collect();
    [
        ["crate", "text", "markdown"],
        ["crate", "text", "code"],
        ["crate", "text", "highlight"],
        ["crate", "docs", "delta"],
    ]
    .iter()
    .any(|m| module.starts_with(m))
}

/// The names that the `use` items of a file bring, each with its path from `crate`, and the globs.
#[derive(Default)]
pub struct Uses {
    names: Vec<(String, Vec<String>)>,
    globs: Vec<Vec<String>>,
}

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
                .names
                .push((prefix.last().cloned().unwrap_or_default(), prefix.to_vec())),
            syn::UseTree::Name(n) => self.names.push((n.ident.to_string(), at(&n.ident))),
            syn::UseTree::Rename(r) => self.names.push((r.rename.to_string(), at(&r.ident))),
            syn::UseTree::Glob(_) => self.globs.push(prefix.to_vec()),
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| self.tree(prefix, item)),
        }
    }

    /// The `use` items of `text`, at each level: also those in the body of a function.
    pub fn of(text: &str) -> Uses {
        let mut uses = Uses::default();
        if let Ok(file) = syn::parse_file(text) {
            uses.visit_file(&file);
        }
        uses
    }

    /// `path` from `crate`, when its first name is `crate` or a name that a `use` brings; else the
    /// path in the module of a glob, when it names a renderer there (`use crate::text::*;` and
    /// `highlight::pieces`).
    fn resolve(&self, path: &[String]) -> Option<Vec<String>> {
        let first = path.first()?;
        if first == "crate" {
            return Some(path.to_vec());
        }
        if let Some((_, full)) = self.names.iter().find(|(name, _)| name == first) {
            return Some(full.iter().chain(&path[1..]).cloned().collect());
        }
        self.globs
            .iter()
            .map(|glob| glob.iter().chain(path).cloned().collect::<Vec<_>>())
            .find(|full| renders(full))
    }
}

impl<'ast> Visit<'ast> for Uses {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.tree(&[], &item.tree);
    }
}

/// The renderers that `text` names: by its `use` items, and by its paths resolved with its own
/// `use` items and those of `module`, the module of the view whose names `use super::*` brings.
pub fn named(text: &str, module: &Uses) -> Vec<String> {
    let own = Uses::of(text);
    let mut found: Vec<String> = own
        .names
        .iter()
        .filter(|(_, full)| renders(full))
        .map(|(name, full)| format!("use {} as {name}", full.join("::")))
        .collect();
    found.extend(
        own.globs
            .iter()
            .filter(|glob| renders_by_glob(glob))
            .map(|glob| format!("use {}::*", glob.join("::"))),
    );
    let Ok(file) = syn::parse_file(text) else {
        return found;
    };
    let mut paths = Paths(Vec::new());
    paths.visit_file(&file);
    let resolved = paths
        .0
        .into_iter()
        .filter_map(|path| own.resolve(&path).or_else(|| module.resolve(&path)));
    found.extend(
        resolved
            .filter(|full| renders(full))
            .map(|full| full.join("::")),
    );
    found
}

/// The paths of the code, also in the tokens of a macro.
pub struct Paths(pub Vec<Vec<String>>);

impl<'ast> Visit<'ast> for Paths {
    fn visit_item_use(&mut self, _: &'ast syn::ItemUse) {}

    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.0.push(
            path.segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect(),
        );
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let text = mac
            .tokens
            .to_string()
            .replace(['(', ')', '[', ']', '{', '}', ',', '.', ';', '&', '!'], " ");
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
            self.0.push(path);
            i += 1;
        }
        visit::visit_macro(self, mac);
    }
}

#[test]
fn each_way_to_name_a_renderer_counts() {
    // VIEW-4 (B4D-12): the mutant of the review, a braced `use` with renames; a module alias, a
    // glob, a full path, a call in a macro; the helpers that do not render pass.
    let module =
        Uses::of("use crate::text::markdown; use crate::docs::delta; use crate::text::code;");
    let named = |text: &str| named(text, &module);
    assert_eq!(
        named(
            "use crate::text::markdown::{inked as lay_md, plain as lay_plain}; fn f() { lay_md(&lay_plain(t), 8, false); }"
        ),
        [
            "use crate::text::markdown::inked as lay_md",
            "crate::text::markdown::inked"
        ]
    );
    assert_eq!(
        named("use crate::text::markdown as md; fn f() { md::render(x); }"),
        ["crate::text::markdown::render"]
    );
    assert_eq!(
        named("use crate::docs::delta::*;"),
        ["use crate::docs::delta::*"]
    );
    assert_eq!(
        named("fn f() { crate::text::code::inked(l, \"rs\", 8); }"),
        ["crate::text::code::inked"]
    );
    assert_eq!(
        named("fn f() { drop(format!(\"{:?}\", delta::rows(&d, 8))); }"),
        ["crate::docs::delta::rows"]
    );
    // B4D-12 (fix review): a `use` in the body of a function, and a glob of the parent module.
    assert_eq!(
        named("fn f() { use crate::text::markdown::{inked as lay_md}; lay_md(t, 8, false); }"),
        [
            "use crate::text::markdown::inked as lay_md",
            "crate::text::markdown::inked"
        ]
    );
    assert_eq!(
        named("fn f() { use crate::text::*; highlight::pieces(\"rs\", lines); }"),
        ["crate::text::highlight::pieces"]
    );
    assert!(named("use crate::text::markdown::{wrap, raw_rows}; fn f() { markdown::wrap(s, 8, \"\", \"\"); code::gutter(3); delta::mix(a, b, 0.1); }").is_empty());
}
