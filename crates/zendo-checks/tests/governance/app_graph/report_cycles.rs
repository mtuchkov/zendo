//! The section `Cycles` of the report `tests/app-graph.md` (issue #307, ADR 0047): for the
//! components of `src/core` and for the top modules of `src/`, each set of groups that all reach
//! each other, with its pairs inside, and the pairs of groups of one fewest cut, with their pairs
//! of nodes (`cycles.rs`).

use std::collections::BTreeSet;
use std::fmt::Write;

use super::Graph;
use super::cycles::{Cycles, GRAPHS, components, tops};
use super::report::ITEMS;

/// The heading of the section.
const HEADING: &str = "\n## Cycles\n";

/// The text of the section.
const INTRO: &str = "A cycle is a set of two or more groups that all reach each other through \
    the pairs of nodes of the graph: no group of it can be read, tested or moved without the \
    others. One fewest cut is the pairs of groups whose removal leaves no cycle, with the fewest \
    pairs of nodes; its key counts these pairs of nodes, and \"Items of the keys\" lists them.";

/// The pairs of nodes from `x` into `y`.
fn count(cycles: &Cycles, x: &str, y: &str) -> usize {
    let arc = (x.to_string(), y.to_string());
    cycles.between.get(&arc).map_or(0, BTreeSet::len)
}

/// The part of one graph of groups: its sets and its cut.
fn part(title: &str, key: &str, cycles: &Cycles) -> String {
    let mut out = format!("\n### {title}\n\n");
    if cycles.sets.is_empty() {
        out.push_str("No cycle.\n");
        return out;
    }
    for set in &cycles.sets {
        let inside: usize = set
            .iter()
            .flat_map(|x| set.iter().map(move |y| (x, y)))
            .map(|(x, y)| count(cycles, x, y))
            .sum();
        let names: Vec<String> = set.iter().map(|g| format!("`{g}`")).collect();
        let _ = writeln!(
            out,
            "- {} groups, {inside} pairs inside: {}",
            set.len(),
            names.join(", ")
        );
    }
    let rows: Vec<(usize, &(String, String))> = cycles
        .cut
        .iter()
        .map(|arc| (count(cycles, &arc.0, &arc.1), arc))
        .collect();
    let total: usize = rows.iter().map(|(n, _)| n).sum();
    let _ = write!(
        out,
        "\nOne fewest cut (`{key}`); its pairs of nodes: {total}.\n\n"
    );
    out.push_str("| Pair of groups | Pairs |\n| --- | ---: |\n");
    for (n, (x, y)) in rows {
        let _ = writeln!(out, "| `{x}` → `{y}` | {n} |");
    }
    out
}

/// The section `Cycles`. A cycle above the bound of the search fails the check with its message.
pub fn section(graph: &Graph) -> String {
    let found = [components(graph), tops(graph)].map(|c| c.unwrap_or_else(|e| panic!("{e}")));
    let parts = GRAPHS
        .iter()
        .zip(&found)
        .map(|((key, title, _, _), cycles)| part(title, key, cycles));
    format!("{HEADING}\n{INTRO}\n{}", parts.collect::<String>())
}

/// The section `Cycles` of a report, up to the items of the keys, if it has one.
pub fn section_of(report: &str) -> Option<&str> {
    let start = report.find(HEADING)?;
    let end = report[start..]
        .find(ITEMS)
        .map_or(report.len(), |at| start + at);
    Some(&report[start..end])
}
