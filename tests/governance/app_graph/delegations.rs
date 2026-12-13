//! The delegations of a parent to its children (issue #225): the edges that a parent needs to run
//! a child in TEA (COMP-5, COMP-7), which the cohesion keys `graph_core_cross_edges` and
//! `graph_foreign_reads` do not count. A parent holds and names the model of its child, names the
//! `Msg`, the `Cmd` and the `Out` of the child and what they carry (COMP-3, COMP-5), and calls the
//! view of the child. Any other edge from a parent into its child counts.

use std::collections::{BTreeMap, BTreeSet};

use super::Graph;
use super::edges::{Edge, EdgeKind};
use super::nodes::{Index, Source, inner_path, walk};
use super::tea::{enum_of, is_view, owner, parents};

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

/// The views of the program: each type with each of its methods that is a view (VIEW-1).
fn views(index: &Index, sources: &[Source]) -> BTreeSet<(usize, String)> {
    let mut found = BTreeSet::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Impl(block) = item else { return };
            let resolved = inner_path(&block.self_ty).and_then(|p| index.resolve(module, &p, None));
            let Some(node) = resolved else { return };
            let fns = block.items.iter().filter_map(|inner| match inner {
                syn::ImplItem::Fn(f) if is_view(&f.sig) => Some(f.sig.ident.to_string()),
                _ => None,
            });
            found.extend(fns.map(|name| (node, name)));
        });
    }
    found
}

/// The edges by which a parent delegates to a child: an edge `has` or `uses` into the interface
/// of the child, and a read of the child through a method that is a view.
pub fn delegations(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeSet<Edge> {
    let parents = parents(graph);
    let views = views(index, sources);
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
            EdgeKind::Reads => views.contains(&(e.to, e.via.clone())),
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
