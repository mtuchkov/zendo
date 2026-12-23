//! The keys of the pillars ([ADR 0045](../../../docs/architecture/decisions/0045-pillars-over-a-shared-platform.md),
//! "Guards against rot"; `docs/zendo/internals/pillars.md`). The folder of a module is its pillar
//! (`pillars::pillar_of`).
//!
//! - `graph_platform_to_pillar` (PILLAR-5): the distinct pairs (A, B) of any kind from a node of
//!   the platform of the runtime (`src/runtime/platform`) into a type (a struct, an enum or a
//!   trait) of a pillar of the core or of the runtime. A call of a free function of a pillar names
//!   no type, so it does not count.
//! - `graph_shared_models_and_decisions` (PILLAR-6): each model of `shared` (a type with an
//!   `update`) and each decision of `shared` (`decisions::decisions`, ADR 0048).
//! - `graph_root_fan_out` (PILLAR-7): each component of the core, but the root and `shared`, that
//!   the root (`core::app`, `core::ui`) names by an edge of any kind.
//! - `graph_pillar_lcom4_<pillar>` (PILLAR-7): the parts of the core part of each pillar, one key
//!   for each folder: the nodes of the pillar, linked by each edge of any kind between two of them,
//!   in either direction. The number of parts is the LCOM4 of the pillar; a part that is linked to
//!   no other part of its pillar is a thing of its own. The runtime part does not count: a handler
//!   that does all the commands of a pillar would join each part, and PILLAR-17 checks it.

use std::collections::{BTreeMap, BTreeSet};
use std::iter::successors;
use std::sync::OnceLock;

use super::decisions::{decisions, path};
use super::edges::Edge;
use super::nodes::Kind;
use super::{Graph, Item, Node, component, pairs, top};
use crate::pillars::{in_platform, pillar_of, pillars};

/// The start of the name of the key of the LCOM4 of a pillar; the name of the folder follows.
pub const LCOM4: &str = "graph_pillar_lcom4_";

/// The keys of the pillars with their items.
pub fn keys(graph: &Graph) -> Vec<(&'static str, Vec<Item>)> {
    let lcom = lcom4_keys()
        .iter()
        .map(|(pillar, key)| (key.as_str(), lcom4(graph, pillar)));
    [
        ("graph_platform_to_pillar", platform_to_pillar(graph)),
        (
            "graph_shared_models_and_decisions",
            shared_models_and_decisions(graph),
        ),
        ("graph_root_fan_out", root_fan_out(graph)),
    ]
    .into_iter()
    .chain(lcom)
    .collect()
}

/// Each pillar of the core with the name of the key of its LCOM4.
fn lcom4_keys() -> &'static [(String, String)] {
    static KEYS: OnceLock<Vec<(String, String)>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let core = pillars().get("core").into_iter().flatten();
        core.map(|p| (p.clone(), format!("{LCOM4}{p}"))).collect()
    })
}

/// The items of `graph_platform_to_pillar` (PILLAR-5).
fn platform_to_pillar(graph: &Graph) -> Vec<Item> {
    let none = |_: &Node, _: &Node| String::new();
    let keep = |_: &Edge, a: &Node, b: &Node| {
        in_platform(&a.module) && b.kind != Kind::Free && pillar_of(&b.module).is_some()
    };
    pairs(graph, &keep, &none)
}

/// The items of `graph_shared_models_and_decisions` (PILLAR-6).
fn shared_models_and_decisions(graph: &Graph) -> Vec<Item> {
    let shared = |module: &[String]| component(module) == Some("shared");
    let models = graph.models.iter().map(|&m| &graph.nodes[m]);
    let models = models.filter(|node| shared(&node.module)).map(|node| Item {
        at: String::new(),
        what: node.id(),
        detail: "model".to_string(),
        fix: String::new(),
    });
    let decided = decisions(graph).into_iter().filter(|f| shared(&f.module));
    let decided = decided.map(|f| Item {
        at: f.at.clone(),
        what: path(graph, f),
        detail: "decision".to_string(),
        fix: String::new(),
    });
    models.chain(decided).collect()
}

/// The items of `graph_root_fan_out` (PILLAR-7): each component that the root names, at the first
/// place where it names it, with the kinds of the edges.
fn root_fan_out(graph: &Graph) -> Vec<Item> {
    let mut found: BTreeMap<&str, (BTreeSet<&str>, &(String, usize))> = BTreeMap::new();
    let named = graph.edges.iter().filter_map(|(edge, at)| {
        let (a, b) = (&graph.nodes[edge.from], &graph.nodes[edge.to]);
        let to = component(&b.module).filter(|c| !matches!(*c, "root" | "shared"))?;
        (component(&a.module) == Some("root")).then_some((to, edge.kind.name(), at))
    });
    named.for_each(|(to, kind, at)| {
        let entry = found.entry(to).or_insert((BTreeSet::new(), at));
        entry.0.insert(kind);
        entry.1 = entry.1.min(at);
    });
    let item = |(to, (kinds, (file, line))): (&str, (BTreeSet<&str>, &(String, usize)))| Item {
        at: format!("{file}:{line}"),
        what: format!("root → core/{to}"),
        detail: kinds.into_iter().collect::<Vec<_>>().join(", "),
        fix: String::new(),
    };
    found.into_iter().map(item).collect()
}

/// The parts of the core part of `pillar`, each with the nodes in it, sorted.
pub fn parts(graph: &Graph, pillar: &str) -> Vec<Vec<usize>> {
    let inside = |n: &usize| {
        let module = &graph.nodes[*n].module;
        top(module) == "core" && pillar_of(module) == Some(pillar)
    };
    let mut up: BTreeMap<usize, usize> = (0..graph.nodes.len())
        .filter(inside)
        .map(|n| (n, n))
        .collect();
    let find = |up: &BTreeMap<usize, usize>, n: usize| {
        successors(Some(n), |x| Some(up[x]).filter(|p| p != x))
            .last()
            .unwrap_or(n)
    };
    let inner: Vec<(usize, usize)> = graph
        .edges
        .keys()
        .filter(|e| up.contains_key(&e.from) && up.contains_key(&e.to))
        .map(|e| (e.from, e.to))
        .collect();
    inner.into_iter().for_each(|(a, b)| {
        let (a, b) = (find(&up, a), find(&up, b));
        up.insert(a.max(b), a.min(b));
    });
    let mut found: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    up.keys()
        .for_each(|&n| found.entry(find(&up, n)).or_default().push(n));
    found.into_values().collect()
}

/// The items of `graph_pillar_lcom4_<pillar>` (PILLAR-7): each part of the pillar, named by its
/// components; a part whose components name another part of the pillar too also names its first
/// node by its path.
fn lcom4(graph: &Graph, pillar: &str) -> Vec<Item> {
    let parts = parts(graph, pillar);
    let count = parts.len();
    let components = |part: &Vec<usize>| -> String {
        let of = |&n: &usize| component(&graph.nodes[n].module).map(str::to_string);
        let names: BTreeSet<String> = part.iter().filter_map(of).collect();
        names.into_iter().collect::<Vec<_>>().join(", ")
    };
    let names: Vec<String> = parts.iter().map(components).collect();
    let twice = |name: &String| names.iter().filter(|n| *n == name).count() > 1;
    let first = |part: &Vec<usize>| part.iter().map(|&n| graph.nodes[n].id()).min();
    let what = |(part, name): (&Vec<usize>, &String)| match first(part) {
        Some(first) if twice(name) => format!("core/{pillar}: {{{name}}} at {first}"),
        _ => format!("core/{pillar}: {{{name}}}"),
    };
    let item = |what: String| Item {
        at: String::new(),
        what,
        detail: format!("LCOM4 {count}"),
        fix: String::new(),
    };
    let mut items: Vec<Item> = parts.iter().zip(&names).map(what).map(item).collect();
    items.sort_by(|a, b| a.what.cmp(&b.what));
    items
}
