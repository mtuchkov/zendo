//! The queries of the models (pattern 4 of docs/guides/elm-refactoring.md): the methods through
//! which a parent reads its direct child (decision of 2026-12-18). A query takes facts and gives a
//! fact, not a model (`facts.rs`). A read through a method that gives a part of the model, a type
//! of another component, or that takes a callback stays a read: the graph does not follow the
//! value of a method nor the parameter of a closure, so the read of the method is the only edge
//! that shows it.
//!
//! A known limit: the graph does not expand macros (#251), so a type that a `macro_rules!`
//! declares with the name of a fact of std, such as `struct String`, passes as that fact.

use std::collections::{BTreeMap, BTreeSet};

use super::Graph;
use super::facts::Facts;
use super::nodes::{Index, Source, inner_path, walk};
use super::tea::owner;
use super::type_marks::{Has, Types, reach};

/// What `methods` gives `keep`: the module of the `impl`, its type and its block.
pub type Of<'a> = (&'a [String], usize, &'a syn::ItemImpl);

/// The methods of the program that `keep` takes, each with its type: `keep` gets the module of
/// the `impl`, the type, the block and the signature.
pub fn methods(
    index: &Index,
    sources: &[Source],
    keep: &dyn Fn(Of, &syn::Signature) -> bool,
) -> BTreeSet<(usize, String)> {
    let mut found = BTreeSet::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Impl(block) = item else { return };
            let resolved = inner_path(&block.self_ty).and_then(|p| index.resolve(module, &p, None));
            let Some(node) = resolved else { return };
            let fns = block.items.iter().filter_map(|inner| match inner {
                syn::ImplItem::Fn(f) if keep((module, node, block), &f.sig) => {
                    Some(f.sig.ident.to_string())
                }
                _ => None,
            });
            found.extend(fns.map(|name| (node, name)));
        });
    }
    found
}

/// The queries of the models: each method of a model, in the code of the component of the model
/// and in a block with no type parameter, that is a query. A model that derefs to another type
/// has none, and no query has the name of a field of the model that another module can read: a
/// read of the field would pass as the query.
pub fn queries(
    graph: &Graph,
    index: &Index,
    sources: &[Source],
    has: &Has,
) -> BTreeSet<(usize, String)> {
    let types = Types::of(index, sources, has);
    let parts: BTreeMap<usize, BTreeSet<usize>> =
        graph.models.iter().map(|&m| (m, reach(has, m))).collect();
    let keep = |(module, node, block): Of, sig: &syn::Signature| {
        let of = owner(module);
        let own = of.is_some() && of == owner(&graph.nodes[node].module);
        let generic = block.generics.type_params().next().is_some();
        let part = parts.get(&node);
        let Some(part) = part.filter(|_| own && !generic && !types.derefs.contains(&node)) else {
            return false;
        };
        let facts = Facts {
            graph,
            index,
            types: &types,
            module,
            model: node,
            part,
        };
        facts.query(sig)
    };
    let queries = methods(index, sources, &keep);
    queries.difference(&types.open_fields).cloned().collect()
}
