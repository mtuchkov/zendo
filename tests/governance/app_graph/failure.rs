//! The failure text of a key of the app graph (issue #223), written for the agent that changed the
//! code: the requirement that the key checks, with its sentence; each new item with its place and
//! the fix in one sentence; each removed item; and what to do with the number.

use std::collections::{BTreeMap, BTreeSet};

use super::{Graph, Item};

/// The baseline file of the keys.
const FILE: &str = "tests/graph-baseline.toml";

/// The requirements that the keys check, with their sentences (`docs/zendo/internals`).
pub const SENTENCES: [(&str, &str); 8] = [
    (
        "COMP-1",
        "The model shall be a tree of components, and each component shall have its own model, messages, `update` and `view`.",
    ),
    (
        "COMP-2",
        "A component shall not read and shall not change the model of a different component, and shall not name a type of its parent or of a sibling.",
    ),
    (
        "COMP-4",
        "A component shall be testable alone: a test shall give its model and a message, and shall check its model, its commands and its out-messages, with no other component.",
    ),
    (
        "COMP-5",
        "The message of a parent shall wrap the message of each child, and `update` of the parent shall give the content to that child and do nothing more with it.",
    ),
    (
        "COMP-7",
        "The links between components shall be only in the code of their nearest common parent.",
    ),
    (
        "COMP-8",
        "Components that send out-messages to each other shall have the same parent, so that no out-message goes through the root for two components of one group.",
    ),
    (
        "CORE-1",
        "The core shall do no IO: it shall not use the file system, the network, a clock, a process or the asynchronous runtime.",
    ),
    (
        "CORE-3",
        "The runtime shall make no decision of its own: it shall call a service only for a command or a subscription of the core, and shall give each result to the core.",
    ),
];

/// Each key with the requirements that it checks, and the fix of an item that has none of its own.
pub const RULES: [(&str, &[&str], &str); 15] = [
    (
        "graph_cross_edges",
        &["COMP-2"],
        "move the type into the top module that uses it, or let the other module give it in a message (COMP-2)",
    ),
    (
        "graph_core_cross_edges",
        &["COMP-2"],
        "send an out-message to the parent, which gives a message to the other component (COMP-3)",
    ),
    (
        "graph_split_structs",
        &["COMP-1"],
        "split the struct into one struct for each group of its methods (COMP-1)",
    ),
    (
        "graph_foreign_reads",
        &["COMP-2"],
        "give the reader the value in its message, or ask the owner with an out-message (COMP-3)",
    ),
    (
        "graph_core_to_io",
        &["CORE-1"],
        "return a command that the runtime performs, and take its result as a message (CORE-1)",
    ),
    (
        "graph_component_cycle_cut",
        &["COMP-2", "COMP-7"],
        "move the type that the pair names into the component that names it or into `shared`, or send an out-message to the parent (COMP-3), so that the pair closes no cycle",
    ),
    (
        "graph_top_cycle_cut",
        &["COMP-2"],
        "move the type that the pair names into the top module that names it, so that the top modules form layers with no cycle (ADR 0028)",
    ),
    (
        "tea_components_without_shape",
        &["COMP-1"],
        "give the component a model, a `Msg` enum, an `update` and a view of its own (COMP-1)",
    ),
    (
        "tea_edges_past_the_parent",
        &["COMP-2", "COMP-7", "COMP-8"],
        "send an out-message to the parent, which gives a message to the other component (COMP-3)",
    ),
    (
        "tea_flat_messages",
        &["COMP-5"],
        "move the variant into the message of the child that handles it, and wrap that message in one variant (COMP-5)",
    ),
    (
        "tea_components_without_alone_test",
        &["COMP-4"],
        "test the component with its own model and messages (COMP-4)",
    ),
    (
        "tea_runtime_past_update",
        &["CORE-3"],
        "give the core a message and let `update` do the work, or read the model through a query that changes nothing (CORE-3)",
    ),
    (
        "tea_tests_past_update",
        &["CORE-3"],
        "send the message or press the key of the user, and read the model through a query that changes nothing (CORE-3)",
    ),
    (
        "tea_edges_through_the_root",
        &["COMP-8"],
        "give the two children a parent of their own under the root, which routes the out-messages between them (COMP-8)",
    ),
    (
        "governance_exceptions",
        &[],
        "fix the code in the place of the exception and delete its item; a new exception needs the approval of the user (#229)",
    ),
];

/// The text of an item as the report lists it: `A → B (kinds)`, with no place.
pub fn reported(item: &Item) -> String {
    format!("{} ({})", item.what, item.detail)
}

/// The requirements of `key`, each as `ID: sentence`.
fn requirements(key: &str) -> Vec<String> {
    let ids = RULES
        .iter()
        .find(|(k, _, _)| *k == key)
        .map_or(&[][..], |r| r.1);
    let sentence = |id: &&str| SENTENCES.iter().find(|(i, _)| i == id).map_or("", |s| s.1);
    ids.iter()
        .map(|id| format!("{id}: {}", sentence(id)))
        .collect()
}

/// The fix of an item: its own, or the one of its key.
fn fix_of<'a>(key: &str, item: &'a Item) -> &'a str {
    let of_key = RULES.iter().find(|(k, _, _)| *k == key).map_or("", |r| r.2);
    if item.fix.is_empty() {
        of_key
    } else {
        &item.fix
    }
}

/// What to do with the number: fix each new item, or lower the number, also to 0.
fn closing(key: &str, baseline: usize, count: usize) -> String {
    match count {
        _ if count > baseline => {
            "Fix each new item: a number of the baseline does not go up (#229).".to_string()
        }
        _ => format!(
            "Fix: lower `{key}` to {count} in {FILE}, and run again with ZENDO_UPDATE_GRAPH=1."
        ),
    }
}

/// The failure of `key`, or none when the code has the number of the baseline. A key with no line
/// in the baseline is strict at 0, and so is a line at 0: a key leaves the baseline only at 0 at
/// the base (.githooks/baseline-check.sh, #227), so the line of a key that a pull request drives
/// to 0 stays at 0 until a later one deletes it. `before` holds the items
/// that the report lists for the key: an item of the code that it does not list is new, and an
/// item that it lists and the code has not is removed.
pub fn failure(
    key: &str,
    line: Option<usize>,
    items: &[Item],
    before: &BTreeSet<String>,
) -> Option<String> {
    let (baseline, count) = (line.unwrap_or(0), items.len());
    if count == baseline {
        return None;
    }
    let head = match line {
        Some(n) => format!("`{key}` is {n} in {FILE}, and the code has {count}."),
        None => format!("`{key}` is strict at 0, and the code has {count}."),
    };
    let now: BTreeSet<String> = items.iter().map(reported).collect();
    let new = items
        .iter()
        .filter(|item| !before.contains(&reported(item)));
    let new: Vec<String> = new
        .map(|item| format!("  {}\n    Fix: {}.", item.line(), fix_of(key, item)))
        .collect();
    let removed: Vec<String> = before
        .difference(&now)
        .map(|item| format!("  {item}"))
        .collect();
    let mut text = vec![head];
    text.extend(requirements(key));
    if !new.is_empty() {
        text.push(format!("New:\n{}", new.join("\n")));
    }
    if !removed.is_empty() {
        text.push(format!("Removed:\n{}", removed.join("\n")));
    }
    text.push(closing(key, baseline, count));
    Some(text.join("\n"))
}

/// The table of the baseline that gives each number above 0 its reason and its end (issue #229).
const NUMBERS: &str = "numbers";

/// The table of the baseline that keeps variants out of `tea_flat_messages` by name.
pub const KEPT: &str = "tea_flat_messages_kept";

/// The names of the variants that the baseline keeps out of `tea_flat_messages`.
pub fn kept(table: &toml::Table) -> BTreeSet<String> {
    let names = table.get(KEPT).and_then(toml::Value::as_table);
    names.into_iter().flat_map(|t| t.keys().cloned()).collect()
}

/// The number of `key` in the baseline, if it has a line.
fn line(table: &toml::Table, key: &str) -> Option<usize> {
    let value = table.get(key)?.as_integer();
    Some(
        value
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(usize::MAX),
    )
}

/// The problems of the names that the baseline keeps: each is a flat variant of a parent. The
/// reason and the end of each are checked with each exception (`exceptions.rs`, issue #229).
fn kept_problems(table: &toml::Table, graph: &Graph) -> Vec<String> {
    let flat = graph
        .tea
        .iter()
        .find(|(key, _)| *key == "tea_flat_messages");
    let flat: BTreeSet<&str> = flat
        .into_iter()
        .flat_map(|(_, items)| items.iter().map(|i| i.what.as_str()))
        .collect();
    let names = table
        .get(KEPT)
        .and_then(toml::Value::as_table)
        .cloned()
        .unwrap_or_default();
    let problem = |name: &String| {
        (!flat.contains(name.as_str())).then(|| {
            format!(
                "`{name}` in [{KEPT}] of {FILE} is no flat variant of a parent: delete its line."
            )
        })
    };
    names.keys().filter_map(problem).collect()
}

/// The failures of the baseline against the keys of the code: each key whose number differs, each
/// line that names no key, and each name of [`KEPT`] with a problem. `listed` holds the items of
/// each key in the report before the run.
pub fn check(
    table: &toml::Table,
    keys: &[(&str, Vec<Item>)],
    graph: &Graph,
    listed: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<String> {
    let none = BTreeSet::new();
    let each = keys.iter().filter_map(|(key, items)| {
        failure(
            key,
            line(table, key),
            items,
            listed.get(*key).unwrap_or(&none),
        )
    });
    let known =
        |name: &String| name == KEPT || name == NUMBERS || keys.iter().any(|(key, _)| key == name);
    let unknown = table
        .keys()
        .filter(|name| !known(name))
        .map(|name| format!("`{name}` in {FILE} is no key of the check: delete its line."));
    each.chain(unknown)
        .chain(kept_problems(table, graph))
        .collect()
}
