//! The report of the app graph (issue #223): `tests/app-graph.md` with the summary of the keys,
//! the graphs of the top modules and of the components of the core, the component tree, the
//! types with the largest fan-out, the cohesion of the groups and the split structs; and the full
//! graph `tests/app-graph.dot`, with the modules as clusters (the top graph is `report_top`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::nodes::Kind;
use super::weight::Weights;
use super::{Graph, Item, component, group, top};
use std::cmp::Reverse;

const START: &str = "<!-- summary -->";
const END: &str = "<!-- end of summary -->";

/// The summary block: each key with its count; an information key says so (ADR 0048).
pub fn summary(keys: &[(&str, Vec<Item>)]) -> String {
    let kind = |key: &str| {
        if super::failure::is_information(key) {
            " (information)"
        } else {
            ""
        }
    };
    let rows: String = keys
        .iter()
        .map(|(key, items)| format!("| `{key}`{} | {} |\n", kind(key), items.len()))
        .collect();
    format!("{START}\n| Key | Count |\n| --- | ---: |\n{rows}{END}")
}

/// The summary block of a report, if it has one.
pub fn summary_of(report: &str) -> Option<&str> {
    let start = report.find(START)?;
    let end = report[start..].find(END)? + start + END.len();
    Some(&report[start..end])
}

/// The distinct pairs of nodes that the edges link.
fn pairs(graph: &Graph) -> BTreeSet<(usize, usize)> {
    graph
        .edges
        .keys()
        .map(|edge| (edge.from, edge.to))
        .collect()
}

/// A Mermaid graph of the pairs between the groups that `of` gives, with their counts.
fn mermaid(graph: &Graph, of: &dyn Fn(&[String]) -> Option<String>) -> String {
    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (a, b) in pairs(graph) {
        let (Some(x), Some(y)) = (of(&graph.nodes[a].module), of(&graph.nodes[b].module)) else {
            continue;
        };
        if x != y {
            *counts.entry((x, y)).or_default() += 1;
        }
    }
    let id = |name: &str| name.replace(|c: char| !c.is_alphanumeric(), "_");
    let lines: String = counts
        .iter()
        .map(|((x, y), n)| format!("    {}[{x}] -->|{n}| {}[{y}]\n", id(x), id(y)))
        .collect();
    format!("```mermaid\ngraph LR\n{lines}```\n")
}

/// The fan-in and the fan-out of each node, by distinct pairs.
fn fans(graph: &Graph) -> Vec<(usize, usize)> {
    let mut fans = vec![(0, 0); graph.nodes.len()];
    for (a, b) in pairs(graph) {
        fans[a].1 += 1;
        fans[b].0 += 1;
    }
    fans
}

/// The 20 types with the largest fan-out, with their fan-in and their instability.
fn fan_out(graph: &Graph) -> String {
    let fans = fans(graph);
    let mut types: Vec<usize> = (0..graph.nodes.len())
        .filter(|&n| graph.nodes[n].kind != Kind::Free)
        .collect();
    types.sort_by_key(|&n| (Reverse(fans[n].1), graph.nodes[n].id()));
    let row = |&n: &usize| {
        let (fan_in, fan_out) = fans[n];
        let instability = fan_out as f64 / (fan_in + fan_out).max(1) as f64;
        format!(
            "| `{}` | {fan_out} | {fan_in} | {instability:.2} |\n",
            graph.nodes[n].id()
        )
    };
    let rows: String = types.iter().take(20).map(row).collect();
    format!("| Type | Fan-out | Fan-in | Instability |\n| --- | ---: | ---: | ---: |\n{rows}")
}

/// The name of a target in a table: the name of a type, or `<module>::fn` for free code.
fn target(node: &super::Node) -> String {
    if node.kind == Kind::Free {
        node.id()
    } else {
        node.name.clone()
    }
}

/// The pairs of a group: the inner ones, all that start in it, and the targets of the leaving
/// edges by their group.
type Cohesion = (usize, usize, BTreeMap<String, BTreeSet<String>>);

/// The cohesion of each group that `of` gives, lowest first: the inner pairs, all pairs that
/// start in the group, and the targets of the leaving edges by their group.
fn cohesion(graph: &Graph, of: &dyn Fn(&[String]) -> Option<String>) -> String {
    let mut groups: BTreeMap<String, Cohesion> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for edge in graph.edges.keys() {
        let (a, b) = (&graph.nodes[edge.from], &graph.nodes[edge.to]);
        let Some(from) = of(&a.module) else { continue };
        let entry = groups.entry(from.clone()).or_default();
        let inner = of(&b.module).as_ref() == Some(&from);
        if seen.insert((edge.from, edge.to)) {
            entry.0 += usize::from(inner);
            entry.1 += 1;
        }
        if !inner {
            let via = if edge.via.is_empty() {
                String::new()
            } else {
                format!(".{}", edge.via)
            };
            entry
                .2
                .entry(group(&b.module))
                .or_default()
                .insert(format!("{}{via}", target(b)));
        }
    }
    let mut rows: Vec<(f64, String, String)> = groups
        .into_iter()
        .map(|(name, (inner, all, leaving))| {
            let cohesion = inner as f64 / all.max(1) as f64;
            let targets: Vec<String> = leaving
                .iter()
                .map(|(to, what)| {
                    format!(
                        "{to}: {}",
                        what.iter().cloned().collect::<Vec<_>>().join(", ")
                    )
                })
                .collect();
            (
                cohesion,
                name.clone(),
                format!(
                    "| `{name}` | {cohesion:.2} | {inner} | {all} | {} |\n",
                    targets.join("; ")
                ),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let rows: String = rows.into_iter().map(|(_, _, row)| row).collect();
    format!(
        "| Group | Cohesion | Inner | All | Leaving edges by target |\n| --- | ---: | ---: | ---: | --- |\n{rows}"
    )
}

/// The components of the core under their parent, from the root: for each, its models, its
/// messages, its out-messages and its parent (`tea::parents`: the deepest component that holds a
/// model of it in a field, or the root).
fn tree(graph: &Graph) -> String {
    let mut parts: BTreeMap<String, [BTreeSet<String>; 4]> = BTreeMap::new();
    let name = |n: usize| graph.nodes[n].name.clone();
    for c in super::tea::components(graph) {
        parts.entry(c).or_default();
    }
    for (n, node) in graph.nodes.iter().enumerate() {
        let Some(entry) = component(&node.module).and_then(|c| parts.get_mut(c)) else {
            continue;
        };
        let is_enum = node.kind == Kind::Enum;
        let slot = match () {
            () if graph.models.contains(&n) => Some(0),
            () if is_enum && node.name.ends_with("Msg") => Some(1),
            () if is_enum && node.name.ends_with("Out") => Some(2),
            () => None,
        };
        slot.into_iter().for_each(|slot| {
            entry[slot].insert(name(n));
        });
    }
    for (c, parents) in super::tea::parents(graph) {
        parts.entry(c).or_default()[3] = parents;
    }
    let mut out = String::new();
    let mut shown = BTreeSet::new();
    branch(&parts, "root", 0, &mut shown, &mut out);
    let orphans: Vec<String> = parts
        .keys()
        .filter(|c| !shown.contains(*c))
        .cloned()
        .collect();
    orphans
        .iter()
        .for_each(|c| branch(&parts, c, 0, &mut shown, &mut out));
    out
}

/// One component of the tree and its children, each child once.
fn branch(
    parts: &BTreeMap<String, [BTreeSet<String>; 4]>,
    at: &str,
    depth: usize,
    shown: &mut BTreeSet<String>,
    out: &mut String,
) {
    if !shown.insert(at.to_string()) {
        return;
    }
    let Some([models, msgs, outs, parents]) = parts.get(at) else {
        return;
    };
    let list = |set: &BTreeSet<String>| {
        if set.is_empty() {
            "none".to_string()
        } else {
            set.iter()
                .map(|s| format!("`{s}`"))
                .collect::<Vec<_>>()
                .join(", ")
        }
    };
    let _ = writeln!(
        out,
        "{}- **{at}**: model {}; messages {}; out-messages {}; parent {}",
        "  ".repeat(depth),
        list(models),
        list(msgs),
        list(outs),
        list(parents)
    );
    let children: Vec<&String> = parts
        .iter()
        .filter(|(_, p)| p[3].contains(at))
        .map(|(c, _)| c)
        .collect();
    children
        .into_iter()
        .for_each(|c| branch(parts, c, depth + 1, shown, out));
}

/// The items of each key above 0, with no place in the code, so that a swap of two items shows
/// in the diff of the report; the structs with LCOM4 > 1 come with the parts of their methods. The
/// pairs of nodes of a key come by their weight, the largest first, each with its weight
/// (`weight.rs`, ADR 0047); the other items keep the order of the key after them.
pub fn items(graph: &Graph, keys: &[(&str, Vec<Item>)]) -> String {
    let weights = Weights::of(graph);
    let line = |(item, weight): (&Item, Option<usize>)| {
        let weight = weight.map_or(String::new(), |w| format!("{WEIGHT}{w}"));
        format!("- `{}` ({}){weight}\n", item.what, item.detail)
    };
    let section = |(key, items): &(&str, Vec<Item>)| {
        let rows: String = weights.ordered(items).into_iter().map(line).collect();
        format!("\n### `{key}`\n\n{rows}")
    };
    keys.iter()
        .filter(|(_, items)| !items.is_empty())
        .map(section)
        .collect()
}

/// The text between the detail of an item and its weight.
const WEIGHT: &str = ", weight ";

/// The heading of the items of the keys, the last section of the report.
pub const ITEMS: &str = "\n## Items of the keys\n";

/// The items of the keys of a report, as `items` writes them, if it has them.
pub fn items_of(report: &str) -> Option<&str> {
    report.find(ITEMS).map(|at| &report[at + ITEMS.len()..])
}

/// The items that a report lists for each key, each as `A → B (kinds)`, without the weight.
pub fn listed(report: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut key: Option<String> = None;
    for line in report.lines() {
        if let Some(name) = line.strip_prefix("### `").and_then(|l| l.strip_suffix('`')) {
            key = Some(name.to_string());
        } else if line.starts_with('#') {
            key = None;
        } else if let (Some(key), Some(item)) = (&key, line.strip_prefix("- `")) {
            let item = item.rsplit_once(WEIGHT).map_or(item, |(item, _)| item);
            let item = item.replacen("` (", " (", 1);
            found.entry(key.clone()).or_default().insert(item);
        }
    }
    found
}

/// The report `tests/app-graph.md`.
pub fn markdown(graph: &Graph, keys: &[(&str, Vec<Item>)]) -> String {
    let module = |m: &[String]| {
        Some(m.join("::"))
            .filter(|m| !m.is_empty())
            .or(Some("crate".into()))
    };
    let top_of = |m: &[String]| Some(top(m).to_string());
    let component_of = |m: &[String]| component(m).map(str::to_string);
    [
        "# The type graph of the app\n\nWritten by `crates/zendo-checks/tests/governance/app_graph.rs` with `ZENDO_UPDATE_GRAPH=1` (ADR 0040); do not change it by hand. The test compares the summary with the code, and `tests/graph-baseline.toml` holds the numbers that only go down; a key marked information has no number there, and its items are shown only (ADR 0048). The full graph `tests/app-graph.dot` is for reading as text and for diffs; it has hundreds of clusters, Graphviz does not render it, and no test compares it, so only a run with `ZENDO_UPDATE_GRAPH=1` keeps it current. `tests/app-graph-top.dot` has one node per top module or core component, renders, and the test compares it whole, as the summary.\n\n## Summary\n\n".to_string(),
        format!("{}\n\n## Top modules of `src/`\n\nAn edge is the number of distinct pairs of nodes, of all kinds.\n\n", summary(keys)),
        mermaid(graph, &top_of),
        "\n## Components of `src/core`\n\n".to_string(),
        mermaid(graph, &component_of),
        "\n## Component tree\n\nRead it before you add or move a component: each component of `src/core` under its parent, with its model, its messages and its out-messages. The parent of a component is the deepest component that holds a model of it in a field; a component that no other one holds is a child of the root.\n\n".to_string(),
        tree(graph),
        "\n## Fan-out\n\nThe 20 types with the largest fan-out.\n\n".to_string(),
        fan_out(graph),
        "\n## Cohesion of the top modules\n\n".to_string(),
        cohesion(graph, &top_of),
        "\n## Cohesion of the components of `src/core`\n\n".to_string(),
        cohesion(graph, &component_of),
        "\n## Cohesion of the modules\n\nLowest first; a target is a type, or `Type.member` for a read.\n\n".to_string(),
        cohesion(graph, &module),
        super::report_cycles::section(graph),
        ITEMS.to_string(),
        items(graph, keys),
    ]
    .concat()
}

/// The full graph in the language of Graphviz, with the modules as clusters. Each cluster is named
/// after its module, so a new module changes no line of another cluster (issue #247).
pub fn dot(graph: &Graph) -> String {
    let mut modules: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    graph
        .nodes
        .iter()
        .enumerate()
        .for_each(|(n, node)| modules.entry(node.module.join("::")).or_default().push(n));
    let mut out = String::from("digraph app {\n  rankdir=LR;\n  node [shape=box, fontsize=10];\n");
    for (module, nodes) in &modules {
        let _ = writeln!(
            out,
            "  subgraph \"cluster_{module}\" {{\n    label=\"{module}\";"
        );
        for &n in nodes {
            let node = &graph.nodes[n];
            let shape = if node.kind == Kind::Free {
                ", shape=note"
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "    \"{}\" [label=\"{}\"{shape}];",
                node.id(),
                node.name
            );
        }
        out.push_str("  }\n");
    }
    let edges: BTreeSet<(usize, usize, &str)> = graph
        .edges
        .keys()
        .map(|e| (e.from, e.to, e.kind.name()))
        .collect();
    for (a, b, kind) in edges {
        let _ = writeln!(
            out,
            "  \"{}\" -> \"{}\" [label=\"{kind}\"];",
            graph.nodes[a].id(),
            graph.nodes[b].id()
        );
    }
    out.push_str("}\n");
    out
}
