//! The queries of the models (pattern 4 of docs/guides/elm-refactoring.md): the methods through
//! which a parent reads its direct child (decision of 2026-12-18), and the whole rule of a query
//! (`queries`). A query takes facts and gives a fact, not a model (`facts.rs`), so the value of a
//! query has no type for the graph and a read on it adds no edge (`returns.rs`). A read through a
//! method that gives a part of the model, a type of another component, or that takes a callback
//! stays a read: the graph does not follow the parameter of a closure, so the read of the method
//! is the only edge that shows what the closure reads; a read on the value of the method reads
//! the type of that value too (#254).
//!
//! A known limit: the graph does not expand a macro of the program (#251), so a type that a
//! `macro_rules!` declares with the name of a fact of std, such as `struct String`, passes as that
//! fact. A view whose name is also the name of a method of a trait of the model that is no view
//! passes as the view in the same way: `views` does not see a name clash (beside #251).

use std::collections::{BTreeMap, BTreeSet};

use super::Graph;
use super::facts::Facts;
use super::nodes::{Index, Source, inner_path, walk};
use super::tea::owner;
use super::tea_paths::changes;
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

/// True if `sig` is the signature of a query: it takes `&self` and facts, has no type parameter,
/// changes nothing that it gets, and gives a fact.
fn signature(facts: &Facts, sig: &syn::Signature) -> bool {
    let by_ref = sig
        .receiver()
        .is_some_and(|r| r.reference.is_some() && r.mutability.is_none());
    let mut lifetimes = sig.generics.params.iter();
    let plain = lifetimes.all(|p| matches!(p, syn::GenericParam::Lifetime(_)));
    let takes = sig.inputs.iter().all(|input| match input {
        syn::FnArg::Receiver(_) => true,
        syn::FnArg::Typed(t) => facts.fact(&t.ty, false),
    });
    let gives = match &sig.output {
        syn::ReturnType::Type(_, ty) => facts.fact(ty, false),
        syn::ReturnType::Default => false,
    };
    by_ref && plain && takes && !changes(sig) && gives
}

/// The queries of the models, the whole rule: a method of a model, in the code of the component
/// of the model and in a block with no type parameter, with the signature of a query. A model that
/// derefs to another type has none. A name gives a query only if each other method of the model
/// with that name is a query too, as the graph does not know which of them a call names: a default
/// method of a trait that the model does not override and a method of a blanket impl count as
/// such methods (`Types::unseen`), and the graph does not judge them. The name of a field of the
/// model that another module can read gives no query either: a read of the field would pass as
/// the query.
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
        signature(&facts, sig)
    };
    let queries = methods(index, sources, &keep);
    let fails = |of: Of, sig: &syn::Signature| graph.models.contains(&of.1) && !keep(of, sig);
    let others = methods(index, sources, &fails);
    let unseen = types.unseen(&graph.models);
    let closed: BTreeSet<_> = others.union(&types.open_fields).cloned().collect();
    let closed = closed.union(&unseen).cloned().collect();
    queries.difference(&closed).cloned().collect()
}
