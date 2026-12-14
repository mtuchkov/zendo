//! The scan of one file: its scopes (the file and each inline module) with the names that they
//! hold and their `use` items, each absolute path outside a `use` item, and the wraps of the docs
//! group that become constructors.

use std::collections::{BTreeMap, BTreeSet};

use syn::spanned::Spanned;
use syn::visit::Visit;

use super::items::{absolute, flat, item_name, use_names, value_name};
use super::text::{Edit, Offsets};
use super::tokens::TEXT_MACROS;
use super::wraps;
use syn::visit;

/// An absolute path of at least three names: its scope, the conditions of the `#[cfg]` around
/// it, its names, and the byte range of each name.
pub struct Found {
    pub scope: usize,
    pub gate: Vec<String>,
    pub names: Vec<String>,
    pub spans: Vec<(usize, usize)>,
}

/// A private `use` item with no `#[cfg]` that brings names of one module: `use a::b::{C, D};`.
pub struct Flat {
    pub prefix: Vec<String>,
    pub entries: Vec<String>,
    pub from: usize,
    pub to: usize,
}

/// Where the new `use` items of a scope go: after the end of a line, or before the start of a
/// line, with the spaces of that line.
pub enum Insert {
    After(usize, String),
    Before(usize, String),
}

/// The file or an inline module.
#[derive(Default)]
pub struct Scope {
    pub module: Vec<String>,
    /// Each name that an item or a `use` item of the scope brings, also in a function.
    pub taken: BTreeSet<String>,
    /// The names of the functions, constants and statics of the scope: a path of a crate with
    /// such a name is no value.
    pub values: BTreeSet<String>,
    /// The path from `crate` (or from a crate) of each name of the `use` items of the scope with
    /// no `#[cfg]`, and the name.
    pub imports: BTreeMap<Vec<String>, String>,
    pub names: BTreeMap<String, Vec<String>>,
    pub flat: Vec<Flat>,
    pub at: Option<Insert>,
}

/// The scan of one file.
pub struct Scan<'a> {
    pub(super) text: &'a str,
    pub(super) offsets: Offsets,
    pub(super) roots: &'a BTreeSet<String>,
    pub(super) wraps: &'a BTreeSet<(String, String)>,
    pub scopes: Vec<Scope>,
    pub found: Vec<Found>,
    /// The edits of the wraps of the docs group.
    pub edits: Vec<Edit>,
    pub wrapped: usize,
    pub(super) deleted: Vec<(usize, usize)>,
    pub(super) scope: usize,
    pub(super) gates: Vec<String>,
    pub(super) depth: usize,
}

impl<'a> Scan<'a> {
    /// The scan of `text`, the file of the module `module`; none when it does not parse.
    pub fn of(
        text: &'a str,
        module: &[String],
        roots: &'a BTreeSet<String>,
        wraps: &'a BTreeSet<(String, String)>,
    ) -> Option<Self> {
        let file = syn::parse_file(text).ok()?;
        let mut scan = Scan {
            text,
            offsets: Offsets::of(text),
            roots,
            wraps,
            scopes: Vec::new(),
            found: Vec::new(),
            edits: Vec::new(),
            wrapped: 0,
            deleted: Vec::new(),
            scope: 0,
            gates: Vec::new(),
            depth: 0,
        };
        scan.scope = scan.enter(module.to_vec(), &file.items);
        file.items.iter().for_each(|item| scan.visit_item(item));
        Some(scan)
    }

    pub(super) fn range(&self, span: proc_macro2::Span) -> (usize, usize) {
        self.offsets.range(self.text, span)
    }

    /// A new scope for `items` of `module`, with the names and the `use` items of its items.
    pub(super) fn enter(&mut self, module: Vec<String>, items: &[syn::Item]) -> usize {
        let mut scope = Scope {
            module,
            ..Scope::default()
        };
        for item in items {
            scope.taken.extend(item_name(item));
            scope.values.extend(value_name(item));
            if let syn::Item::Use(used) = item {
                self.top_use(&mut scope, used);
            }
        }
        scope.at = self.insert_point(items);
        self.scopes.push(scope);
        self.scopes.len() - 1
    }

    /// The names of a `use` item of the scope; with no `#[cfg]`, their paths, and the item when
    /// it is private and flat.
    pub(super) fn top_use(&self, scope: &mut Scope, used: &syn::ItemUse) {
        let mut named = Vec::new();
        use_names(&mut Vec::new(), &used.tree, &mut named);
        scope
            .taken
            .extend(named.iter().map(|(name, _)| name.clone()));
        if !self.cfgs(&used.attrs).is_empty() || used.leading_colon.is_some() {
            return;
        }
        for (name, path) in named {
            let full = absolute(&path, &scope.module, self.roots);
            scope
                .imports
                .entry(full.clone())
                .or_insert_with(|| name.clone());
            scope.names.insert(name, full);
        }
        if let (syn::Visibility::Inherited, Some((prefix, entries))) = (&used.vis, flat(&used.tree))
        {
            let (from, to) = (
                self.range(used.use_token.span).0,
                self.range(used.semi_token.span).1,
            );
            scope.flat.push(Flat {
                prefix,
                entries,
                from,
                to,
            });
        }
    }

    /// After the line of the last `use` item of the first run of them, else before the first
    /// item.
    pub(super) fn insert_point(&self, items: &[syn::Item]) -> Option<Insert> {
        let first = items
            .iter()
            .position(|item| matches!(item, syn::Item::Use(_)));
        if let Some(first) = first {
            let last = items[first..]
                .iter()
                .take_while(|item| matches!(item, syn::Item::Use(_)))
                .last()?;
            let end = self.range(last.span()).1;
            let (_, indent) = self.offsets.line_of(self.text, end);
            return Some(Insert::After(self.offsets.line_end(self.text, end), indent));
        }
        let start = self.range(items.first()?.span()).0;
        let (line, indent) = self.offsets.line_of(self.text, start);
        Some(Insert::Before(line, indent))
    }

    /// The conditions of the `#[cfg(..)]` attributes of `attrs`, as their text.
    pub(super) fn cfgs(&self, attrs: &[syn::Attribute]) -> Vec<String> {
        let lists = attrs
            .iter()
            .filter(|a| a.path().is_ident("cfg"))
            .filter_map(|a| match &a.meta {
                syn::Meta::List(list) => Some(list),
                _ => None,
            });
        lists
            .map(|list| {
                let span = list.delimiter.span();
                let (from, to) = (self.range(span.open()).1, self.range(span.close()).0);
                self.text[from..to].trim().to_string()
            })
            .collect()
    }

    /// Visits with the conditions of `attrs` on.
    pub(super) fn gated(&mut self, attrs: &[syn::Attribute], visit: impl FnOnce(&mut Self)) {
        let before = self.gates.len();
        let cfgs = self.cfgs(attrs);
        self.gates.extend(cfgs);
        visit(self);
        self.gates.truncate(before);
    }

    /// The path of `names` from `crate` or from a crate, in the current scope.
    pub fn resolve(&self, names: &[String]) -> Vec<String> {
        let scope = &self.scopes[self.scope];
        match scope.names.get(&names[0]) {
            Some(path) if !self.roots.contains(&names[0]) => {
                path.iter().chain(&names[1..]).cloned().collect()
            }
            _ => absolute(names, &scope.module, self.roots),
        }
    }

    /// Records the path of `idents` when it is absolute and long.
    pub(super) fn record(&mut self, idents: &[&proc_macro2::Ident]) {
        let names: Vec<String> = idents.iter().map(|i| i.to_string()).collect();
        if names.len() < 3 || !self.roots.contains(&names[0]) {
            return;
        }
        let spans: Vec<(usize, usize)> = idents.iter().map(|i| self.range(i.span())).collect();
        if self
            .deleted
            .iter()
            .any(|(from, to)| (*from..*to).contains(&spans[0].0))
        {
            return;
        }
        self.found.push(Found {
            scope: self.scope,
            gate: self.gates.clone(),
            names,
            spans,
        });
    }

    /// The wrap of the docs group in `call`, if it is one.
    pub(super) fn wrap(&mut self, call: &syn::ExprCall) {
        if let Some((edits, deleted)) = wraps::of(call, self) {
            self.edits.extend(edits);
            self.deleted.extend(deleted);
            self.wrapped += 1;
        }
    }

    pub fn text(&self) -> (&str, &Offsets, &BTreeSet<(String, String)>) {
        (self.text, &self.offsets, self.wraps)
    }

    /// The wraps in the arguments of `mac`, when they parse as expressions.
    pub(super) fn macro_wraps(&mut self, mac: &syn::Macro) {
        let name = mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        if TEXT_MACROS.contains(&name.as_str()) {
            return;
        }
        struct Calls<'s, 'a>(&'s mut Scan<'a>);
        impl<'ast> Visit<'ast> for Calls<'_, '_> {
            fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
                self.0.wrap(call);
                visit::visit_expr_call(self, call);
            }
            fn visit_macro(&mut self, mac: &'ast syn::Macro) {
                self.0.macro_wraps(mac);
            }
        }
        for expr in wraps::arguments(mac) {
            Calls(self).visit_expr(&expr);
        }
    }
}
