//! The keys of the pillars ([ADR 0045](../../../docs/architecture/decisions/0045-pillars-over-a-shared-platform.md),
//! "Guards against rot"; `docs/zendo/internals/pillars.md`). The folder of a module is its pillar
//! (`pillars::pillar_of`).
//!
//! - `graph_platform_to_pillar` (a measure): the distinct pairs (A, B) of any kind from a node of
//!   the platform of the runtime (`src/runtime/platform`) into a node of a pillar of the core or of
//!   the runtime: a struct, an enum, a trait, or the free code of a module, so that a call of a
//!   function of a pillar counts too (ADR 0045, guard 2: the edges from the platform to a pillar).
//! - `graph_shared_models_and_decisions` (PILLAR-6): each model of `shared` (a type with an
//!   `update`) and each decision of `shared` (`decisions::decisions`, ADR 0048).
//! - `graph_root_fan_out` (PILLAR-7): each component of the core, but the root and `shared`, that
//!   the root (`core::app`, `core::ui` and `core` itself, as `app_graph::component` takes it) names
//!   by an edge of any kind.
//! - `graph_pillar_loose_parts_<pillar>` (PILLAR-7, one key for each folder): the loose parts of
//!   the core part of the pillar. The parts are the nodes of the pillar, linked by each edge inside
//!   one component and by each delegation of a parent to its child (the model of the child, its
//!   messages and what they carry, as `graph_core_cross_edges` takes it): the tree of the
//!   components. Another edge between two components links nothing, so a cross edge (COMP-2)
//!   cannot join two parts. A part is loose when a struct outside the pillar holds no model of it in a
//!   field: the models that the root keeps (ADR 0048 rule 3, the open point of the specification)
//!   are parts that the fan-out of the root counts once, and a loose part is a module or a type of
//!   the pillar that no component of the pillar and no holder reaches, a grab bag. Strict at 0.
//!   A known gap: a struct of the root that holds a model of a part makes the part not loose, also
//!   a stray field of `App` that holds a model of a component that the root names already, so no
//!   gated key rises. Clippy flags such a field that no code uses, and the root holds only the
//!   models that it runs (ADR 0048 rule 3).
//! - `graph_pillar_lcom4_<pillar>` (information, one key for each folder): the classic LCOM4 of the
//!   core part of the pillar, its nodes linked by each edge of any kind between two of them. It
//!   counts each model that the root keeps once more, so only a group, which ADR 0048 rule 3 adds
//!   for no rule, or a cross edge could lower it: the report shows it and no gate reads it.
//!
//! The runtime part of a pillar is in no part: a handler that does all the commands of a pillar
//! would join each part, and PILLAR-17 checks the runtime. An item of a part is named by the
//! components of the part; its detail holds no count, so a new part shows as the only new item.

use std::collections::{BTreeMap, BTreeSet};
use std::iter::successors;
use std::sync::OnceLock;

use super::decisions::{decisions, path};
use super::edges::{Edge, EdgeKind};
use super::nodes::Kind;
use super::{Graph, Item, Node, component, pairs, top};
use crate::tea_rules::pillars::{in_platform, pillar_of, pillars};

/// The start of the name of the key of the LCOM4 of a pillar (information).
pub const LCOM4: &str = "graph_pillar_lcom4_";

/// The start of the name of the key of the loose parts of a pillar.
pub const LOOSE: &str = "graph_pillar_loose_parts_";

/// The keys of the pillars with their items.
pub fn keys(graph: &Graph) -> Vec<(&'static str, Vec<Item>)> {
    static LOOSE_KEYS: OnceLock<Vec<(String, String)>> = OnceLock::new();
    static LCOM4_KEYS: OnceLock<Vec<(String, String)>> = OnceLock::new();
    let loose = named(&LOOSE_KEYS, LOOSE)
        .iter()
        .map(|(pillar, key)| (key.as_str(), loose_parts(graph, pillar)));
    let lcom = named(&LCOM4_KEYS, LCOM4)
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
    .chain(loose)
    .chain(lcom)
    .collect()
}

/// Each pillar of the core with the name of its key that starts with `start`.
fn named(
    keys: &'static OnceLock<Vec<(String, String)>>,
    start: &str,
) -> &'static [(String, String)] {
    keys.get_or_init(|| {
        let core = pillars().get("core").into_iter().flatten();
        core.map(|p| (p.clone(), format!("{start}{p}"))).collect()
    })
}

/// The items of `graph_platform_to_pillar` (ADR 0045, guard 2).
fn platform_to_pillar(graph: &Graph) -> Vec<Item> {
    let none = |_: &Node, _: &Node| String::new();
    let keep =
        |_: &Edge, a: &Node, b: &Node| in_platform(&a.module) && pillar_of(&b.module).is_some();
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

/// True for a node of the core part of `pillar`.
fn inside(graph: &Graph, pillar: &str, n: usize) -> bool {
    let module = &graph.nodes[n].module;
    top(module) == "core" && pillar_of(module) == Some(pillar)
}

/// The parts of the core part of `pillar` whose nodes the edges that `link` takes join, each with
/// its nodes, sorted.
fn parts_by(graph: &Graph, pillar: &str, link: &dyn Fn(&Edge) -> bool) -> Vec<Vec<usize>> {
    let mut up: BTreeMap<usize, usize> = (0..graph.nodes.len())
        .filter(|&n| inside(graph, pillar, n))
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
        .filter(|e| up.contains_key(&e.from) && up.contains_key(&e.to) && link(e))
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

/// True for an edge of the tree of the components: inside one component, or a delegation of a
/// parent to its child (`Graph::delegations`, as `graph_core_cross_edges` takes it).
fn in_the_tree(graph: &Graph, edge: &Edge) -> bool {
    let (a, b) = (
        component(&graph.nodes[edge.from].module),
        component(&graph.nodes[edge.to].module),
    );
    a == b || graph.delegations.contains(edge)
}

/// The items of `graph_pillar_loose_parts_<pillar>`: each part of the tree of the components of
/// the pillar of which no struct outside the pillar holds a model.
fn loose_parts(graph: &Graph, pillar: &str) -> Vec<Item> {
    let parts = parts_by(graph, pillar, &|e| in_the_tree(graph, e));
    let held: BTreeSet<usize> = graph
        .edges
        .keys()
        .filter(|e| e.kind == EdgeKind::Has && graph.models.contains(&e.to))
        .filter(|e| graph.nodes[e.from].kind == Kind::Struct && !inside(graph, pillar, e.from))
        .map(|e| e.to)
        .collect();
    let loose = |part: &&Vec<usize>| !part.iter().any(|n| held.contains(n));
    let loose: Vec<Vec<usize>> = parts.iter().filter(loose).cloned().collect();
    items_of(graph, pillar, &parts, &loose, "loose part")
}

/// The items of `graph_pillar_lcom4_<pillar>` (information): each part of the pillar, its nodes
/// linked by each edge of any kind.
fn lcom4(graph: &Graph, pillar: &str) -> Vec<Item> {
    let parts = parts_by(graph, pillar, &|_| true);
    items_of(graph, pillar, &parts, &parts, "part")
}

/// The items of `shown`, some of the parts `all` of `pillar`, each named by its components; a part
/// whose components name another part of `all` too also names its first node by its path.
fn items_of(
    graph: &Graph,
    pillar: &str,
    all: &[Vec<usize>],
    shown: &[Vec<usize>],
    detail: &str,
) -> Vec<Item> {
    let components = |part: &Vec<usize>| -> String {
        let of = |&n: &usize| component(&graph.nodes[n].module).map(str::to_string);
        let names: BTreeSet<String> = part.iter().filter_map(of).collect();
        names.into_iter().collect::<Vec<_>>().join(", ")
    };
    let names: Vec<String> = all.iter().map(components).collect();
    let twice = |name: &String| names.iter().filter(|n| *n == name).count() > 1;
    let first = |part: &Vec<usize>| part.iter().map(|&n| graph.nodes[n].id()).min();
    let what = |part: &Vec<usize>| {
        let name = components(part);
        match first(part) {
            Some(first) if twice(&name) => format!("core/{pillar}: {{{name}}} at {first}"),
            _ => format!("core/{pillar}: {{{name}}}"),
        }
    };
    let item = |part: &Vec<usize>| Item {
        at: String::new(),
        what: what(part),
        detail: detail.to_string(),
        fix: String::new(),
    };
    let mut items: Vec<Item> = shown.iter().map(item).collect();
    items.sort_by(|a, b| a.what.cmp(&b.what));
    items
}
