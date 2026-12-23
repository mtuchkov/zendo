//! The failure text of a key of the app graph (issue #223), written for the agent that changed the
//! code: the requirement that the key checks, with its sentence; each new item with its place and
//! the fix in one sentence; each removed item; and what to do with the number.

use std::collections::{BTreeMap, BTreeSet};

use super::Item;

/// The baseline file of the keys.
const FILE: &str = "tests/graph-baseline.toml";

/// The requirements that the keys check, with their sentences (`docs/zendo/internals`).
pub const SENTENCES: [(&str, &str); 10] = [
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
    ("PILLAR-5", "The platform shall name no type of a pillar."),
    ("PILLAR-6", "`shared` shall hold no model and no decision."),
    (
        "PILLAR-7",
        "The fan-out of the root and the cohesion number (LCOM4) of each pillar shall not rise above their numbers in the baseline of the graph.",
    ),
];

/// Each key with the requirements that it checks, and the fix of an item that has none of its own.
/// A rule whose key ends with `_` is the rule of each key that starts with it
/// (`graph_pillar_lcom4_<pillar>`).
pub const RULES: [(&str, &[&str], &str); 21] = [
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
        "read through a `pub fn` of the component that owns the data, and move a decision into it (ADR 0048)",
    ),
    (
        "graph_core_to_io",
        &["CORE-1"],
        "return a command that the runtime performs, and take its result as a message (CORE-1)",
    ),
    (
        "graph_public_model_fields",
        &[],
        "make the field private, and give the readers a `pub fn` of the model (ADR 0048, rule 1)",
    ),
    (
        "graph_decisions_outside_owner",
        &[],
        "move the decision into the component whose state it reads, and call its function (ADR 0048, rule 2)",
    ),
    (
        "graph_platform_to_pillar",
        &["PILLAR-5"],
        "let the platform own a trait or a plain type that the handler of the pillar implements or fills, so that the platform names no type and calls no function of a pillar (PILLAR-5)",
    ),
    (
        "graph_shared_models_and_decisions",
        &["PILLAR-6"],
        "move the model or the decision into the pillar whose data it reads, so that `shared` holds only plain types (PILLAR-6)",
    ),
    (
        "graph_root_fan_out",
        &["PILLAR-7"],
        "move the read or the message into the component that owns it, or let a group that the pillar has already route it; add no group only for this rule (PILLAR-7, ADR 0048 rule 3)",
    ),
    (
        "graph_pillar_loose_parts_",
        &["PILLAR-7"],
        "move the loose module or type into the component that uses it, or into the pillar of the feature that the user sees through it (PILLAR-11); add no group and no edge only to join parts (ADR 0048 rule 3)",
    ),
    (
        "graph_pillar_lcom4_",
        &["PILLAR-7"],
        "move a module or a type that no component of the pillar uses into the component or the pillar that uses it (PILLAR-11); add no group and no edge only to join parts (ADR 0048 rule 3)",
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
        "read through a `pub fn` of the component that owns the data, and move a decision into it (ADR 0048)",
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

/// The rule of `key`: the rule of its name, or the rule whose name ends with `_` and starts it.
fn rule(key: &str) -> Option<&'static (&'static str, &'static [&'static str], &'static str)> {
    let of = |k: &str| k == key || (k.ends_with('_') && key.starts_with(k));
    RULES.iter().find(|(k, _, _)| of(k))
}

/// The requirements of `key`, each as `ID: sentence`.
fn requirements(key: &str) -> Vec<String> {
    let ids = rule(key).map_or(&[][..], |r| r.1);
    let sentence = |id: &&str| SENTENCES.iter().find(|(i, _)| i == id).map_or("", |s| s.1);
    ids.iter()
        .map(|id| format!("{id}: {}", sentence(id)))
        .collect()
}

/// The fix of an item: its own, or the one of its key.
fn fix_of<'a>(key: &str, item: &'a Item) -> &'a str {
    let of_key = rule(key).map_or("", |r| r.2);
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

/// The keys that the report shows as information, with no number of the baseline (ADR 0048): a
/// read through the functions of a module is no decision of rule 2. The report lists their items.
pub const INFORMATION: [&str; 2] = ["tea_edges_past_the_parent", "graph_foreign_reads"];

/// The starts of the names of the keys that the report shows as information, one key for each
/// pillar: the classic LCOM4 of a pillar counts the models that the root keeps once more, so only a
/// group, which ADR 0048 rule 3 adds for no rule, could lower it (`pillar_keys.rs`).
pub const INFORMATION_STARTS: [&str; 1] = [super::pillar_keys::LCOM4];

/// True for a key that the report shows as information: a key of [`INFORMATION`], or a key that
/// starts with a name of [`INFORMATION_STARTS`].
pub fn is_information(key: &str) -> bool {
    INFORMATION.contains(&key)
        || INFORMATION_STARTS
            .iter()
            .any(|start| key.starts_with(start))
}

/// The table of the baseline that names the information keys, each with its reason.
pub const INFORMATION_TABLE: &str = "information";

/// The key and the table that ADR 0048 retired: they stay in the baseline at 0 and empty until the
/// base holds them so, as a key leaves a baseline (.githooks/baseline-check.sh), and then go.
pub const RETIRED: [&str; 2] = ["tea_flat_messages", "tea_flat_messages_kept"];

/// The number of `key` in the baseline, if it has a line.
fn line(table: &toml::Table, key: &str) -> Option<usize> {
    let value = table.get(key)?.as_integer();
    Some(
        value
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(usize::MAX),
    )
}

/// The problems of the information and of the retired names: the table `[information]` names
/// each information key of `information` and no other, an information key has no number, and a
/// retired name is 0 or empty.
fn ungated_problems(table: &toml::Table, information: &[&str]) -> Vec<String> {
    let named: BTreeSet<&str> = table
        .get(INFORMATION_TABLE)
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(|t| t.keys().map(String::as_str))
        .collect();
    let missing = information.iter().filter(|k| !named.contains(*k)).map(|k| {
        format!("`{k}` is information (ADR 0048): name it in [{INFORMATION_TABLE}] of {FILE}, with its reason.")
    });
    let stray = named.iter().filter(|k| !information.contains(*k)).map(|k| {
        format!("`{k}` in [{INFORMATION_TABLE}] of {FILE} is no key of the information: delete its line.")
    });
    let numbered = information
        .iter()
        .filter(|k| table.contains_key(**k))
        .map(|k| {
            format!("`{k}` is information (ADR 0048) and has no number in {FILE}: delete its line.")
        });
    let open = |v: &toml::Value| match v {
        toml::Value::Integer(n) => *n != 0,
        toml::Value::Table(t) => !t.is_empty(),
        _ => true,
    };
    let retired = RETIRED.iter().filter(|k| table.get(**k).is_some_and(open)).map(|k| {
        format!("`{k}` of {FILE} is retired (ADR 0048): keep it at 0 or empty until the base does, then delete it.")
    });
    missing
        .chain(stray)
        .chain(numbered)
        .chain(retired)
        .collect()
}

/// The failures of the baseline against the keys of the code: each gating key whose number
/// differs, each line that names no key, and each problem of the information and of the retired
/// names. `listed` holds the items of each key in the report before the run.
pub fn check(
    table: &toml::Table,
    keys: &[(&str, Vec<Item>)],
    listed: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<String> {
    let none = BTreeSet::new();
    let information: Vec<&str> = keys
        .iter()
        .map(|(key, _)| *key)
        .filter(|key| is_information(key))
        .collect();
    let gating = keys.iter().filter(|(key, _)| !is_information(key));
    let each = gating.filter_map(|(key, items)| {
        failure(
            key,
            line(table, key),
            items,
            listed.get(*key).unwrap_or(&none),
        )
    });
    let tables = [NUMBERS, INFORMATION_TABLE];
    let known = |name: &String| {
        tables.contains(&name.as_str())
            || RETIRED.contains(&name.as_str())
            || keys.iter().any(|(key, _)| key == name)
    };
    let unknown = table
        .keys()
        .filter(|name| !known(name))
        .map(|name| format!("`{name}` in {FILE} is no key of the check: delete its line."));
    each.chain(unknown)
        .chain(ungated_problems(table, &information))
        .collect()
}
