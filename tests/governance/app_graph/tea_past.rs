//! The TEA key `tea_edges_past_the_parent` (issue #223): an edge between two components starts at
//! the parent of its target (COMP-2, COMP-7, COMP-8), or at an ancestor that builds a message that
//! goes down its tree. The parents come from `tea.rs`.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::Visit;

use super::edges::Paths;
use super::nodes::{Index, Kind, Source, walk};
use super::tea::{children, components, owner, parents};
use super::{Graph, Item, names, pairs};

/// The ancestors of `c`: its parents, their parents, up to the root.
fn ancestors(parents: &BTreeMap<String, BTreeSet<String>>, c: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut next: Vec<String> = parents.get(c).into_iter().flatten().cloned().collect();
    while let Some(p) = next.pop() {
        if found.insert(p.clone()) {
            next.extend(parents.get(&p).into_iter().flatten().cloned());
        }
    }
    found
}

/// The components under `c`: its children, their children, and so on.
fn descendants(parents: &BTreeMap<String, BTreeSet<String>>, c: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut next: Vec<String> = children(parents, c).into_iter().collect();
    while let Some(d) = next.pop() {
        if found.insert(d.clone()) {
            next.extend(children(parents, &d));
        }
    }
    found
}

/// The nearest common parent of `x` and `y`: the first component up the first parents of `x`
/// that is an ancestor of `y`, else the root.
fn nearest_common(parents: &BTreeMap<String, BTreeSet<String>>, x: &str, y: &str) -> String {
    let of_y = ancestors(parents, y);
    let mut at = x.to_string();
    for _ in 0..=parents.len() {
        let up = parent_of(parents, &at).to_string();
        if of_y.contains(&up) || up == "root" {
            return up;
        }
        at = up;
    }
    "root".to_string()
}

/// The first parent of `c`, `root` for the root.
fn parent_of<'a>(parents: &'a BTreeMap<String, BTreeSet<String>>, c: &str) -> &'a str {
    let first = parents.get(c).and_then(|p| p.iter().next());
    first.map_or("root", String::as_str)
}

/// The types that the variants of the messages and the commands of each component wrap.
fn wrapped(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeMap<String, BTreeSet<usize>> {
    let mut wrapped: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Enum(e) = item else { return };
            let name = e.ident.to_string();
            let Some(c) = owner(module).filter(|_| name.ends_with("Msg") || name.ends_with("Cmd"))
            else {
                return;
            };
            let mut paths = Paths::default();
            e.variants
                .iter()
                .for_each(|v| paths.visit_fields(&v.fields));
            let found = paths
                .0
                .iter()
                .filter_map(|(p, _)| index.resolve(module, p, None));
            let found = found.filter(|&n| graph.nodes[n].kind != Kind::Free);
            wrapped.entry(c.to_string()).or_default().extend(found);
        });
    }
    wrapped
}

/// COMP-2, COMP-7, COMP-8: the edges between two components whose source is not the parent of
/// the target, but from an ancestor into a type of a component under it that a message or a
/// command of the source, or of a component under it, wraps: the source builds a message that
/// goes down its tree. A parent or a sibling is never under the source.
pub fn past_the_parent(graph: &Graph, index: &Index, sources: &[Source]) -> Vec<Item> {
    let parents = parents(graph);
    let wrapped = wrapped(graph, index, sources);
    let down = |c: &str| {
        let tree = descendants(&parents, c).into_iter().chain([c.to_string()]);
        let types = tree.filter_map(|d| wrapped.get(&d)).flatten().copied();
        (c.to_string(), types.collect::<BTreeSet<usize>>())
    };
    let down: BTreeMap<String, BTreeSet<usize>> =
        components(graph).iter().map(|c| down(c)).collect();
    let keep = |e: &super::Edge, a: &super::Node, b: &super::Node| {
        let (Some(x), Some(y)) = (owner(&a.module), owner(&b.module)) else {
            return false;
        };
        let parent = parents.get(y).is_some_and(|p| p.contains(x));
        let under = descendants(&parents, x).contains(y);
        let wraps = under && down.get(x).is_some_and(|w| w.contains(&e.to));
        names(e.kind) && x != y && !parent && !wraps
    };
    let fix = |a: &super::Node, b: &super::Node| {
        let (x, y) = (owner(&a.module).unwrap(), owner(&b.module).unwrap());
        let up = parent_of(&parents, x);
        if y == up {
            format!(
                "return an out-message to the parent `{up}` in place of naming its type (COMP-3)"
            )
        } else if ancestors(&parents, x).contains(y) {
            format!("send an out-message to the parent `{up}` in place of naming `{y}` (COMP-3)")
        } else if ancestors(&parents, y).contains(x) {
            let down = parent_of(&parents, y);
            format!(
                "give the message to `{down}`, the parent of `{y}`, which gives it to `{y}` (COMP-7)"
            )
        } else if nearest_common(&parents, x, y) == up {
            format!(
                "send an out-message to the parent `{up}`, which gives a message to `{y}` (COMP-3)"
            )
        } else {
            let common = nearest_common(&parents, x, y);
            format!(
                "send an out-message up to `{common}`, the nearest common parent of `{x}` and `{y}`, which sends a message down to `{y}` (COMP-7)"
            )
        }
    };
    pairs(graph, &keep, &fix)
}
