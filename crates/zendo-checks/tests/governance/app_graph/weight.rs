//! The weight of a pair of the app graph (issue #307,
//! [ADR 0047](../../../docs/architecture/decisions/0047-a-weight-for-the-edges-of-the-app-graph-and-the-pairs-that-close-its-cycles.md)):
//! its strength × its distance. The strength of an edge is 1 for a delegation of a parent to its
//! child, 2 for `has`, `uses` and `implements`, and 3 for `reads`; a pair has the strength of its
//! strongest edge. The distance of a pair is 1 between a parent and its child or into `shared`, 2
//! between two children of one parent, 3 between two other components of `src/core`, 4 between
//! two top modules of `src/`, 5 from `src/core` into a module that does IO, and 0 inside one
//! group. The report lists the pairs of each key by their weight, the largest first.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use super::edges::{Edge, EdgeKind};
use super::{Graph, Item, Node, component, does_io, tea, top};

/// The strength of `edge`, a delegation of a parent to its child or not.
pub fn strength(edge: &Edge, delegation: bool) -> usize {
    match edge.kind {
        _ if delegation => 1,
        EdgeKind::Has | EdgeKind::Uses | EdgeKind::Implements => 2,
        EdgeKind::Reads => 3,
    }
}

/// The parent of each component of the core but the root (`tea::parents`).
type Parents = BTreeMap<String, BTreeSet<String>>;

/// The distance of the pair from `a` to `b` (see the module).
pub fn distance(a: &Node, b: &Node, parents: &Parents) -> usize {
    let (x, y) = (component(&a.module), component(&b.module));
    let parent = |c: &str| parents.get(c).cloned().unwrap_or_default();
    match (x, y) {
        _ if top(&a.module) == "core" && does_io(&b.module) => 5,
        _ if top(&a.module) != top(&b.module) => 4,
        (Some(x), Some(y)) if x == y => 0,
        (Some(_), Some("shared")) => 1,
        (Some(x), Some(y)) if parent(x).contains(y) || parent(y).contains(x) => 1,
        (Some(x), Some(y)) if parents.contains_key(x) && parent(x) == parent(y) => 2,
        (Some(_), Some(_)) => 3,
        _ => 0,
    }
}

/// The weights of the pairs of a graph: the node of each id, the parents of the components, and
/// the strength of each pair of nodes.
pub struct Weights<'a> {
    graph: &'a Graph,
    ids: BTreeMap<String, usize>,
    parents: Parents,
    strengths: BTreeMap<(usize, usize), usize>,
}

impl<'a> Weights<'a> {
    /// The weights of the pairs of `graph`.
    pub fn of(graph: &'a Graph) -> Self {
        let ids = graph
            .nodes
            .iter()
            .enumerate()
            .map(|(n, node)| (node.id(), n));
        let each = graph.edges.keys().map(|edge| {
            let delegation = graph.delegations.contains(edge);
            ((edge.from, edge.to), strength(edge, delegation))
        });
        let strengths = each.fold(BTreeMap::new(), |mut found, (pair, s)| {
            let at: &mut usize = found.entry(pair).or_default();
            *at = (*at).max(s);
            found
        });
        Weights {
            graph,
            ids: ids.collect(),
            parents: tea::parents(graph),
            strengths,
        }
    }

    /// The strength and the distance of the pair `A → B` of an item, none for an item that is no
    /// pair of nodes of the graph.
    pub fn pair(&self, what: &str) -> Option<(usize, usize)> {
        let (a, b) = what.split_once(" → ")?;
        let (a, b) = (*self.ids.get(a)?, *self.ids.get(b)?);
        let strength = *self.strengths.get(&(a, b))?;
        let (a, b) = (&self.graph.nodes[a], &self.graph.nodes[b]);
        Some((strength, distance(a, b, &self.parents)))
    }

    /// The weight of an item: the strength × the distance of its pair, none for an item that is
    /// no pair.
    pub fn weight(&self, item: &Item) -> Option<usize> {
        self.pair(&item.what).map(|(s, d)| s * d)
    }

    /// The items with their weights, the largest first; a tie and an item with no weight keep the
    /// order of the key, and the items with no weight come last.
    pub fn ordered<'i>(&self, items: &'i [Item]) -> Vec<(&'i Item, Option<usize>)> {
        let mut found: Vec<(&Item, Option<usize>)> =
            items.iter().map(|item| (item, self.weight(item))).collect();
        found.sort_by_key(|(_, weight)| Reverse(*weight));
        found
    }
}
