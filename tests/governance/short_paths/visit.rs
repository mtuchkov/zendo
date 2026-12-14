//! The visit of the syntax tree of a file by its scan: the paths, the macros, the scopes of the
//! inline modules, and the conditions of `#[cfg]`.

use syn::visit::Visit;

use super::items::{expr_attrs, item_attrs, item_name, use_names};
use super::scan::Scan;
use super::tokens;

/// The macros whose tokens are text, not code.
const TEXT_MACROS: [&str; 9] = [
    "macro_rules",
    "stringify",
    "concat",
    "include",
    "include_str",
    "include_bytes",
    "env",
    "option_env",
    "module_path",
];

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        if self.depth > 0 {
            self.scopes[self.scope].taken.extend(item_name(item));
        }
        self.gated(item_attrs(item), |scan| match item {
            syn::Item::Mod(inner) if inner.content.is_some() => scan.inline(inner),
            syn::Item::Use(used) => {
                let mut named = Vec::new();
                use_names(&mut Vec::new(), &used.tree, &mut named);
                scan.scopes[scan.scope]
                    .taken
                    .extend(named.into_iter().map(|(name, _)| name));
            }
            _ => syn::visit::visit_item(scan, item),
        });
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        let mut names = Vec::new();
        tokens::defined(item.mac.tokens.clone(), &mut names);
        self.scopes[self.scope].taken.extend(names);
        self.visit_macro(&item.mac);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let name = mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        if TEXT_MACROS.contains(&name.as_str()) {
            return;
        }
        self.macro_wraps(mac);
        let mut runs = Vec::new();
        tokens::paths(mac.tokens.clone(), self.roots, &mut runs);
        for run in runs {
            self.record(&run.iter().collect::<Vec<_>>());
        }
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if path.leading_colon.is_none() {
            self.record(&path.segments.iter().map(|s| &s.ident).collect::<Vec<_>>());
        }
        syn::visit::visit_path(self, path);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        self.wrap(call);
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        self.depth += 1;
        syn::visit::visit_block(self, block);
        self.depth -= 1;
    }

    fn visit_generic_param(&mut self, param: &'ast syn::GenericParam) {
        if let syn::GenericParam::Type(t) = param {
            self.scopes[self.scope].taken.insert(t.ident.to_string());
        }
        syn::visit::visit_generic_param(self, param);
    }

    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}

    fn visit_visibility(&mut self, _: &'ast syn::Visibility) {}

    fn visit_impl_item(&mut self, item: &'ast syn::ImplItem) {
        let attrs = match item {
            syn::ImplItem::Fn(f) => &f.attrs[..],
            syn::ImplItem::Const(c) => &c.attrs,
            syn::ImplItem::Type(t) => &t.attrs,
            syn::ImplItem::Macro(m) => &m.attrs,
            _ => &[],
        };
        self.gated(attrs, |scan| syn::visit::visit_impl_item(scan, item));
    }

    fn visit_trait_item(&mut self, item: &'ast syn::TraitItem) {
        let attrs = match item {
            syn::TraitItem::Fn(f) => &f.attrs[..],
            syn::TraitItem::Const(c) => &c.attrs,
            syn::TraitItem::Type(t) => &t.attrs,
            syn::TraitItem::Macro(m) => &m.attrs,
            _ => &[],
        };
        self.gated(attrs, |scan| syn::visit::visit_trait_item(scan, item));
    }

    fn visit_field(&mut self, field: &'ast syn::Field) {
        self.gated(&field.attrs, |scan| syn::visit::visit_field(scan, field));
    }

    fn visit_variant(&mut self, variant: &'ast syn::Variant) {
        self.gated(&variant.attrs, |scan| {
            syn::visit::visit_variant(scan, variant)
        });
    }

    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        self.gated(&arm.attrs, |scan| syn::visit::visit_arm(scan, arm));
    }

    fn visit_stmt(&mut self, stmt: &'ast syn::Stmt) {
        let attrs = match stmt {
            syn::Stmt::Local(local) => &local.attrs[..],
            syn::Stmt::Macro(mac) => &mac.attrs,
            syn::Stmt::Expr(expr, _) => expr_attrs(expr),
            syn::Stmt::Item(_) => &[],
        };
        self.gated(attrs, |scan| syn::visit::visit_stmt(scan, stmt));
    }
}

impl Scan<'_> {
    /// Visits the items of an inline module in a scope of its own, with no conditions.
    fn inline(&mut self, inner: &syn::ItemMod) {
        let Some((_, items)) = &inner.content else {
            return;
        };
        let module = self.scopes[self.scope]
            .module
            .iter()
            .cloned()
            .chain([inner.ident.to_string()])
            .collect();
        let saved = (self.scope, std::mem::take(&mut self.gates), self.depth);
        self.scope = self.enter(module, items);
        self.depth = 0;
        items.iter().for_each(|item| self.visit_item(item));
        (self.scope, self.gates, self.depth) = saved;
    }
}
