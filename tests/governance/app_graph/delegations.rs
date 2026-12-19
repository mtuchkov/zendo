//! The delegations of a parent to its children (issue #225): the edges that a parent needs to run
//! a child in TEA (COMP-5, COMP-7), which the cohesion keys `graph_core_cross_edges` and
//! `graph_foreign_reads` do not count. A parent holds and names the model of its child, names the
//! `Msg`, the `Cmd` and the `Out` of the child and what they carry (COMP-3, COMP-5), calls the
//! view of the child, and reads the child through its queries (pattern 1 and pattern 4 of
//! docs/guides/elm-refactoring.md, `queries.rs`). Any other edge from a parent into its child
//! counts: a read of a field, a call that changes the child, or a call that gives no fact.

use std::collections::{BTreeMap, BTreeSet};

use super::Graph;
use super::edges::{Edge, EdgeKind};
use super::nodes::{Index, Source};
use super::queries::{methods, queries};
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
