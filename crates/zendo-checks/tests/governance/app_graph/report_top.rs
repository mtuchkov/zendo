//! The top graph `tests/app-graph-top.dot` (issue #250): one node per group, a top module of
//! `src/` or a component of the core, and one edge per pair of groups, labelled with the number of
//! distinct pairs of nodes. It has no cluster, so Graphviz renders it in seconds; the full graph
//! `tests/app-graph.dot` is for reading as text and for diffs.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::{Graph, group};

/// The top graph in the language of Graphviz.
pub fn dot_top(graph: &Graph) -> String {
    let groups: BTreeSet<String> = graph.nodes.iter().map(|n| group(&n.module)).collect();
    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    let pairs: BTreeSet<(usize, usize)> = graph.edges.keys().map(|e| (e.from, e.to)).collect();
    for (a, b) in pairs {
        let (x, y) = (group(&graph.nodes[a].module), group(&graph.nodes[b].module));
        if x != y {
            *counts.entry((x, y)).or_default() += 1;
        }
    }
    let mut out =
        String::from("digraph app_top {\n  rankdir=LR;\n  node [shape=box, fontsize=10];\n");
    for name in &groups {
        let _ = writeln!(out, "  \"{name}\" [label=\"{name}\"];");
    }
    for ((x, y), n) in &counts {
        let _ = writeln!(out, "  \"{x}\" -> \"{y}\" [label=\"{n}\"];");
    }
    out.push_str("}\n");
    out
}
