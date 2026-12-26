//! The TEA key of the app graph that reads the paths of the unit tests of the core (issue #223):
//! the unit tests of each component name no type of another component (COMP-4).

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::Visit;

use super::edges::Paths;
use super::nodes::{Index, Kind, Source};
use super::tea::{children, components};
use super::{Graph, Item, component};
use crate::core_update::cells;

/// The node that a path of the unit test `test` names: through a `use` of the test, from the
/// module of the test for `crate`, `super` and `self`, else from the module that the test is in.
pub fn in_test(
    index: &Index,
    test: &Source,
    uses: &[(String, Option<Vec<String>>)],
    path: &[String],
) -> Option<usize> {
    let first = path.first()?;
    let parent = &test.module[..test.module.len().saturating_sub(1)];
    match uses.iter().find(|(name, _)| name == first) {
        Some((_, full)) => {
            let full = ["crate".to_string()].into_iter().chain(full.clone()?);
            index.resolve(
                &[],
                &full.chain(path[1..].iter().cloned()).collect::<Vec<_>>(),
                None,
            )
        }
        None if ["crate", "super", "self", "zendo"].contains(&first.as_str()) => {
            index.resolve(&test.module, path, None)
        }
        None => index.resolve(parent, path, None),
    }
}

/// The types of other components that the unit tests of `c` name, each at its first place; the
/// types of `shared` and of the children of `c` do not count.
fn foreign(
    graph: &Graph,
    index: &Index,
    c: &str,
    kids: &BTreeSet<String>,
    tests: &[&Source],
) -> BTreeMap<String, String> {
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    for test in tests {
        let uses = cells::uses_of(&test.tree, &test.module);
        let mut paths = Paths::default();
        paths.visit_file(&test.tree);
        for (path, line) in paths.0 {
            let Some(n) = in_test(index, test, &uses, &path) else {
                continue;
            };
            let node = &graph.nodes[n];
            let other =
                component(&node.module).filter(|d| *d != c && *d != "shared" && !kids.contains(*d));
            if other.is_some() && node.kind != Kind::Free {
                let at = format!("{}:{line}", test.file);
                found
                    .entry(node.id())
                    .and_modify(|first| *first = first.clone().min(at.clone()))
                    .or_insert(at);
            }
        }
    }
    found
}

/// COMP-4: the components with no unit tests, or whose unit tests name a type of another
/// component; `places` gives the first file of each component.
pub fn without_alone_test(
    graph: &Graph,
    index: &Index,
    parents: &BTreeMap<String, BTreeSet<String>>,
    tests: &[Source],
    places: &BTreeMap<String, String>,
) -> Vec<Item> {
    let item = |c: &String| {
        let mine: Vec<&Source> = tests
            .iter()
            .filter(|t| component(&t.module) == Some(c.as_str()))
            .collect();
        let place = places.get(c).cloned().unwrap_or_default();
        if mine.is_empty() {
            return Some(Item {
                at: place,
                what: format!("core/{c}"),
                detail: "no unit tests".into(),
                fix: format!(
                    "add a `*_tests.rs` file to `core/{c}` that gives its model a message and checks its model, its commands and its out-messages (COMP-4)"
                ),
            });
        }
        let found = foreign(graph, index, c, &children(parents, c), &mine);
        let at = found.values().min()?.clone();
        let named: Vec<String> = found.keys().map(|id| format!("`{id}`")).collect();
        Some(Item {
            at,
            what: format!("core/{c}"),
            detail: format!("names {}", named.join(", ")),
            fix: format!(
                "test `core/{c}` with its own model and messages, or move a type that both components use into `shared` (COMP-4)"
            ),
        })
    };
    components(graph).iter().filter_map(item).collect()
}
