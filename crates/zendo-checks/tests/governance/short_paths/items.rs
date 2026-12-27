//! The names and the attributes of items and of `use` trees.

use std::collections::BTreeSet;

/// The path of `path` from `crate` or from a crate: `self` and `super` from `module`, and a
/// path that starts with no root from `module`.
pub fn absolute(path: &[String], module: &[String], roots: &BTreeSet<String>) -> Vec<String> {
    let ups = path.iter().take_while(|p| *p == "super").count();
    match path.first().map(String::as_str) {
        Some(first) if roots.contains(first) => path.to_vec(),
        Some("self") => module.iter().chain(&path[1..]).cloned().collect(),
        _ => module[..module.len().saturating_sub(ups)]
            .iter()
            .chain(&path[ups..])
            .cloned()
            .collect(),
    }
}

/// Each name that the use tree `tree` under `prefix` brings, with its path.
pub fn use_names(
    prefix: &mut Vec<String>,
    tree: &syn::UseTree,
    out: &mut Vec<(String, Vec<String>)>,
) {
    let path = |prefix: &[String], name: &syn::Ident| -> Vec<String> {
        let own = name == "self";
        prefix
            .iter()
            .cloned()
            .chain((!own).then(|| name.to_string()))
            .collect()
    };
    match tree {
        syn::UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            use_names(prefix, &p.tree, out);
            prefix.pop();
        }
        syn::UseTree::Name(n) => {
            let full = path(prefix, &n.ident);
            out.push((full.last().cloned().unwrap_or_default(), full));
        }
        syn::UseTree::Rename(r) => out.push((r.rename.to_string(), path(prefix, &r.ident))),
        syn::UseTree::Group(g) => g.items.iter().for_each(|item| use_names(prefix, item, out)),
        syn::UseTree::Glob(_) => {}
    }
}

/// The prefix and the entries of a use tree that names items of one module: `a::b::C`,
/// `a::b::{C, D as E}`.
pub fn flat(tree: &syn::UseTree) -> Option<(Vec<String>, Vec<String>)> {
    let mut prefix = Vec::new();
    let mut at = tree;
    while let syn::UseTree::Path(p) = at {
        prefix.push(p.ident.to_string());
        at = &p.tree;
    }
    let entry = |tree: &syn::UseTree| match tree {
        syn::UseTree::Name(n) => Some(n.ident.to_string()),
        syn::UseTree::Rename(r) => Some(format!("{} as {}", r.ident, r.rename)),
        _ => None,
    };
    let entries = match at {
        syn::UseTree::Group(g) => g.items.iter().map(entry).collect::<Option<Vec<_>>>()?,
        single => vec![entry(single)?],
    };
    (!prefix.is_empty()).then_some((prefix, entries))
}

/// The name that an item defines in its scope.
pub fn item_name(item: &syn::Item) -> Option<String> {
    let ident = match item {
        syn::Item::Fn(i) => &i.sig.ident,
        syn::Item::Struct(i) => &i.ident,
        syn::Item::Enum(i) => &i.ident,
        syn::Item::Union(i) => &i.ident,
        syn::Item::Trait(i) => &i.ident,
        syn::Item::TraitAlias(i) => &i.ident,
        syn::Item::Type(i) => &i.ident,
        syn::Item::Const(i) => &i.ident,
        syn::Item::Static(i) => &i.ident,
        syn::Item::Mod(i) => &i.ident,
        syn::Item::ExternCrate(i) => i.rename.as_ref().map_or(&i.ident, |(_, r)| r),
        _ => return None,
    };
    Some(ident.to_string())
}

/// The name of a function, a constant or a static, which names a value.
pub fn value_name(item: &syn::Item) -> Option<String> {
    match item {
        syn::Item::Fn(i) => Some(i.sig.ident.to_string()),
        syn::Item::Const(i) => Some(i.ident.to_string()),
        syn::Item::Static(i) => Some(i.ident.to_string()),
        _ => None,
    }
}

/// The attributes of an item.
pub fn item_attrs(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Fn(i) => &i.attrs,
        syn::Item::Struct(i) => &i.attrs,
        syn::Item::Enum(i) => &i.attrs,
        syn::Item::Union(i) => &i.attrs,
        syn::Item::Trait(i) => &i.attrs,
        syn::Item::Type(i) => &i.attrs,
        syn::Item::Const(i) => &i.attrs,
        syn::Item::Static(i) => &i.attrs,
        syn::Item::Mod(i) => &i.attrs,
        syn::Item::Impl(i) => &i.attrs,
        syn::Item::Use(i) => &i.attrs,
        syn::Item::Macro(i) => &i.attrs,
        _ => &[],
    }
}

/// The attributes of an expression of a statement.
pub fn expr_attrs(expr: &syn::Expr) -> &[syn::Attribute] {
    match expr {
        syn::Expr::Block(e) => &e.attrs,
        syn::Expr::Unsafe(e) => &e.attrs,
        syn::Expr::Call(e) => &e.attrs,
        syn::Expr::MethodCall(e) => &e.attrs,
        syn::Expr::Macro(e) => &e.attrs,
        syn::Expr::If(e) => &e.attrs,
        syn::Expr::Match(e) => &e.attrs,
        syn::Expr::Assign(e) => &e.attrs,
        syn::Expr::Path(e) => &e.attrs,
        syn::Expr::ForLoop(e) => &e.attrs,
        _ => &[],
    }
}
