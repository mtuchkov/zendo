//! The cycles of the app graph (issue #307,
//! [ADR 0047](../../../docs/architecture/decisions/0047-a-weight-for-the-edges-of-the-app-graph-and-the-pairs-that-close-its-cycles.md)):
//! the pairs of nodes between two groups, the sets of two or more groups that all reach each other
//! through them, and one fewest cut: the pairs of groups whose removal leaves no cycle, with the
//! fewest pairs of nodes in total (a minimum feedback arc set). Two graphs of groups have a key
//! each: the components of `src/core`, and the top modules of `src/` without the pairs from the
//! core into a module that does IO (ADR 0047), which the crates keep at none (ADR 0049).

use std::collections::{BTreeMap, BTreeSet};

use super::{Graph, Item, Node, component, does_io, pairs, top};

/// The most groups of one cycle for which the search of its fewest cut runs: the search is exact,
/// and its time grows as 2ⁿ·n² with the n groups of the cycle.
pub const BOUND: usize = 20;

/// The distinct pairs of nodes from one group into another, by the pair of groups.
pub type Between = BTreeMap<(String, String), BTreeSet<(usize, usize)>>;

/// The group of a module in a graph of groups, none for a module outside the graph.
type Of = fn(&[String]) -> Option<String>;

/// Whether a pair of nodes counts in a graph of groups.
type Keep = fn(&Node, &Node) -> bool;

/// The cycles of a graph of groups: its pairs between the groups, its sets of two or more groups
/// that all reach each other, each sorted, and the arcs of one fewest cut of all sets, sorted.
pub struct Cycles {
    pub between: Between,
    pub sets: Vec<Vec<String>>,
    pub cut: Vec<(String, String)>,
}

/// The group of a module of `src/core`: its component, `shared` too.
fn component_of(module: &[String]) -> Option<String> {
    component(module).map(str::to_string)
}

/// The group of a module of `src/`: its top module.
fn top_of(module: &[String]) -> Option<String> {
    Some(top(module).to_string())
}

/// Each pair counts.
fn each(_: &Node, _: &Node) -> bool {
    true
}

/// A pair counts unless it goes from the core into a module that does IO.
fn past_io(a: &Node, b: &Node) -> bool {
    top(&a.module) != "core" || !does_io(&b.module)
}

/// The two graphs of groups: the key of the fewest cut, the title of the report, the group of a
/// module, and the pairs that count.
pub const GRAPHS: [(&str, &str, Of, Keep); 2] = [
    (
        "graph_component_cycle_cut",
        "Components of `src/core`",
        component_of,
        each,
    ),
    (
        "graph_top_cycle_cut",
        "Top modules of `src/`, without the pairs from the core into a module that does IO",
        top_of,
        past_io,
    ),
];

/// The pairs of nodes between two different groups of `of` that `keep` takes.
pub fn between(graph: &Graph, of: Of, keep: Keep) -> Between {
    let ends = graph.edges.keys().filter_map(|edge| {
        let (a, b) = (&graph.nodes[edge.from], &graph.nodes[edge.to]);
        let (x, y) = (of(&a.module)?, of(&b.module)?);
        (x != y && keep(a, b)).then_some(((x, y), (edge.from, edge.to)))
    });
    ends.fold(Between::new(), |mut found, (arc, pair)| {
        found.entry(arc).or_default().insert(pair);
        found
    })
}

/// The groups that `from` reaches through one arc or more.
fn reach(between: &Between, from: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut next = vec![from.to_string()];
    while let Some(at) = next.pop() {
        let out = between.keys().filter(|(x, _)| *x == at).map(|(_, y)| y);
        let new: Vec<String> = out.filter(|y| seen.insert((*y).clone())).cloned().collect();
        next.extend(new);
    }
    seen
}

/// The sets of two or more groups that all reach each other, each sorted, in their order.
pub fn sets(between: &Between) -> Vec<Vec<String>> {
    let groups: BTreeSet<&String> = between.keys().flat_map(|(x, y)| [x, y]).collect();
    let reach: BTreeMap<&String, BTreeSet<String>> =
        groups.iter().map(|g| (*g, reach(between, g))).collect();
    let set_of = |g: &&String| -> Vec<String> {
        let back = |h: &&String| reach[*h].contains(g.as_str());
        reach[*g].iter().filter(|h| back(h)).cloned().collect()
    };
    let found: BTreeSet<Vec<String>> = groups.iter().map(set_of).filter(|s| s.len() > 1).collect();
    found.into_iter().collect()
}

/// The order of the groups `0..n` with the fewest pairs back: the sum of `weight[v][u]` over each
/// `v` after `u`. `best[s]` is the fewest pairs back of an order of the groups of the set `s`
/// that comes first, and `last[s]` the group at its end; a tie keeps the first group found.
fn order(weight: &[Vec<usize>]) -> Vec<usize> {
    let n = weight.len();
    let full = 1usize << n;
    let (mut best, mut last) = (vec![usize::MAX; full], vec![0; full]);
    best[0] = 0;
    for s in 0..full {
        let inside = |u: &usize| s & (1 << u) != 0;
        for v in (0..n).filter(|v| !inside(v)) {
            let back: usize = (0..n).filter(inside).map(|u| weight[v][u]).sum();
            let t = s | (1 << v);
            if best[s] + back < best[t] {
                (best[t], last[t]) = (best[s] + back, v);
            }
        }
    }
    let mut order = Vec::with_capacity(n);
    let mut s = full - 1;
    while s != 0 {
        order.push(last[s]);
        s &= !(1 << last[s]);
    }
    order.reverse();
    order
}

/// The arcs of one fewest cut of the cycle `set`: the pairs of groups whose removal leaves no
/// cycle in it, with the fewest pairs of nodes, sorted; an error for a set above [`BOUND`].
pub fn fewest(set: &[String], between: &Between) -> Result<Vec<(String, String)>, String> {
    if set.len() > BOUND {
        return Err(format!(
            "a cycle of the app graph has {} groups ({}), above the bound of {BOUND} groups of the \
             exact search of its fewest cut (issue #307): break the cycle with a move of a type, \
             or give the check a faster search",
            set.len(),
            set.join(", ")
        ));
    }
    let arc = |i: usize, j: usize| (set[i].clone(), set[j].clone());
    let count = |i: usize, j: usize| between.get(&arc(i, j)).map_or(0, BTreeSet::len);
    let n = set.len();
    let weight: Vec<Vec<usize>> = (0..n)
        .map(|i| (0..n).map(|j| count(i, j)).collect())
        .collect();
    let order = order(&weight);
    let mut at = vec![0; n];
    order.iter().enumerate().for_each(|(k, &g)| at[g] = k);
    let back = (0..n).flat_map(|i| (0..n).map(move |j| (i, j)));
    let mut cut: Vec<(String, String)> = back
        .filter(|&(i, j)| at[i] > at[j] && weight[i][j] > 0)
        .map(|(i, j)| arc(i, j))
        .collect();
    cut.sort();
    Ok(cut)
}

/// The cycles of the graph of groups of `of`, with the pairs that `keep` takes.
fn cycles(graph: &Graph, of: Of, keep: Keep) -> Result<Cycles, String> {
    let between = between(graph, of, keep);
    let sets = sets(&between);
    let cuts: Result<Vec<_>, String> = sets.iter().map(|set| fewest(set, &between)).collect();
    let mut cut: Vec<(String, String)> = cuts?.into_iter().flatten().collect();
    cut.sort();
    Ok(Cycles { between, sets, cut })
}

/// The cycles of the components of `src/core`.
pub fn components(graph: &Graph) -> Result<Cycles, String> {
    cycles(graph, GRAPHS[0].2, GRAPHS[0].3)
}

/// The cycles of the top modules of `src/`, without the pairs from the core into a module that
/// does IO.
pub fn tops(graph: &Graph) -> Result<Cycles, String> {
    cycles(graph, GRAPHS[1].2, GRAPHS[1].3)
}

/// The keys of the fewest cuts, each with the pairs of nodes of its cut. A cycle above [`BOUND`]
/// fails the check with its message.
pub fn keys(graph: &Graph) -> Vec<(&'static str, Vec<Item>)> {
    let none = |_: &Node, _: &Node| String::new();
    let key = |(key, _, of, keep): &(&'static str, &str, Of, Keep)| {
        let found = cycles(graph, *of, *keep).unwrap_or_else(|e| panic!("{e}"));
        let cut: BTreeSet<(String, String)> = found.cut.into_iter().collect();
        let in_cut = |a: &Node, b: &Node| {
            let arc = of(&a.module).zip(of(&b.module));
            keep(a, b) && arc.is_some_and(|arc| cut.contains(&arc))
        };
        (*key, pairs(graph, &|_, a, b| in_cut(a, b), &none))
    };
    GRAPHS.iter().map(key).collect()
}
