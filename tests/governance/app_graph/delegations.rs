//! The delegations of a parent to its children (issue #225): the edges that a parent needs to run
//! a child in TEA (COMP-5, COMP-7), which the cohesion keys `graph_core_cross_edges` and
//! `graph_foreign_reads` do not count. A parent holds and names the model of its child, names the
//! `Msg`, the `Cmd` and the `Out` of the child and what they carry (COMP-3, COMP-5), calls the
//! view of the child, and reads the child through its queries (pattern 1 and pattern 4 of
//! docs/guides/elm-refactoring.md). Any other edge from a parent into its child counts: a read of
//! a field, or a call that changes the child.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::Visit;

use super::Graph;
use super::edges::{Edge, EdgeKind, Paths};
use super::nodes::{Index, Source, inner_path, walk};
use super::tea::{enum_of, is_view, owner, parents};
use super::tea_paths::changes;

/// The types of the component `c` that its parent names freely: its models, and its `Msg`, `Cmd`
/// and `Out` with each type of `c` that they carry, also inside another one, but not through a
/// model.
fn interface(
    graph: &Graph,
    index: &Index,
    has: &BTreeMap<usize, Vec<usize>>,
    c: &str,
) -> Vec<usize> {
    let enums = ["Msg", "Cmd", "Out"].into_iter();
    let mut found: BTreeSet<usize> = enums
        .filter_map(|name| enum_of(graph, index, c, name))
        .collect();
    let mut next: Vec<usize> = found.iter().copied().collect();
    while let Some(n) = next.pop() {
        let carried = has.get(&n).into_iter().flatten().copied();
        for to in carried.filter(|&to| owner(&graph.nodes[to].module) == Some(c)) {
            if found.insert(to) && !graph.models.contains(&to) {
                next.push(to);
            }
        }
    }
    let models = graph
        .models
        .iter()
        .filter(|&&m| owner(&graph.nodes[m].module) == Some(c));
    found.extend(models);
    found.into_iter().collect()
}

/// The methods of the program that `keep` takes, each with its type: `keep` gets the module of
/// the `impl`, the type and the signature.
fn methods(
    index: &Index,
    sources: &[Source],
    keep: &dyn Fn(&[String], usize, &syn::Signature) -> bool,
) -> BTreeSet<(usize, String)> {
    let mut found = BTreeSet::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Impl(block) = item else { return };
            let resolved = inner_path(&block.self_ty).and_then(|p| index.resolve(module, &p, None));
            let Some(node) = resolved else { return };
            let fns = block.items.iter().filter_map(|inner| match inner {
                syn::ImplItem::Fn(f) if keep(module, node, &f.sig) => Some(f.sig.ident.to_string()),
                _ => None,
            });
            found.extend(fns.map(|name| (node, name)));
        });
    }
    found
}

/// True if `sig`, a method of the model `model` in `module`, is a query of the model (pattern 4
/// of docs/guides/elm-refactoring.md): it takes `&self`, changes nothing that it gets, and gives a
/// value that names no model, so no door into a model.
fn is_query(
    graph: &Graph,
    index: &Index,
    module: &[String],
    model: usize,
    sig: &syn::Signature,
) -> bool {
    let by_ref = sig
        .receiver()
        .is_some_and(|r| r.reference.is_some() && r.mutability.is_none());
    let syn::ReturnType::Type(_, ty) = &sig.output else {
        return false;
    };
    let mut named = Paths::default();
    named.visit_type(ty);
    let resolved = named.0.iter();
    let mut resolved = resolved.filter_map(|(path, _)| index.resolve(module, path, Some(model)));
    let gives_a_model = resolved.any(|n| graph.models.contains(&n));
    by_ref && !changes(sig) && !gives_a_model
}

/// The named fields of each struct of the program that another module can read: a private
/// field is no door.
fn fields(index: &Index, sources: &[Source]) -> BTreeSet<(usize, String)> {
    let mut found = BTreeSet::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Struct(s) = item else { return };
            let named = [s.ident.to_string()];
            let Some(node) = index.resolve(module, &named, None) else {
                return;
            };
            let open = s
                .fields
                .iter()
                .filter(|f| !matches!(f.vis, syn::Visibility::Inherited));
            let names = open.filter_map(|f| f.ident.as_ref());
            found.extend(names.map(|name| (node, name.to_string())));
        });
    }
    found
}

/// The queries of the models: each method of a model, in the code of the component of the model,
/// that is a query, but one of the name of a field of the model that another module can read: a
/// read of the field would pass as the query.
fn queries(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeSet<(usize, String)> {
    let own = |module: &[String], node: usize| {
        let of = owner(module);
        graph.models.contains(&node) && of.is_some() && of == owner(&graph.nodes[node].module)
    };
    let keep = |module: &[String], node: usize, sig: &syn::Signature| {
        own(module, node) && is_query(graph, index, module, node, sig)
    };
    let fields = fields(index, sources);
    let queries = methods(index, sources, &keep);
    queries.difference(&fields).cloned().collect()
}

/// The edges by which a parent delegates to a child: an edge `has` or `uses` into the interface
/// of the child, and a read of the child through a method that is a view or a query.
pub fn delegations(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeSet<Edge> {
    let parents = parents(graph);
    let views = methods(index, sources, &|_, _, sig| is_view(sig));
    let queries = queries(graph, index, sources);
    let mut has: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let held = graph.edges.keys().filter(|e| e.kind == EdgeKind::Has);
    held.for_each(|e| has.entry(e.from).or_default().push(e.to));
    let interfaces: BTreeMap<&String, Vec<usize>> = parents
        .keys()
        .map(|c| (c, interface(graph, index, &has, c)))
        .collect();
    let delegates = |e: &Edge| {
        let (a, b) = (&graph.nodes[e.from].module, &graph.nodes[e.to].module);
        let (Some(x), Some(y)) = (owner(a), owner(b)) else {
            return false;
        };
        let parent = x != y && parents.get(y).is_some_and(|p| p.contains(x));
        let delegated = match e.kind {
            EdgeKind::Reads => {
                let method = (e.to, e.via.clone());
                views.contains(&method) || queries.contains(&method)
            }
            _ => interfaces
                .get(&y.to_string())
                .is_some_and(|i| i.contains(&e.to)),
        };
        parent && delegated
    };
    graph
        .edges
        .keys()
        .filter(|e| delegates(e))
        .cloned()
        .collect()
}
