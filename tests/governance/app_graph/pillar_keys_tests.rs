//! The tests of the keys of the pillars (`pillar_keys.rs`, PILLAR-5, PILLAR-6, PILLAR-7).

use std::collections::BTreeSet;
use std::fs;

use super::pillar_keys::{LCOM4, keys};
use super::{BASELINE, Graph, Item, failure, fixture, graph, sources};

/// The items of `key` of the keys of the pillars, each as `what (detail)`.
fn items(graph: &Graph, key: &str) -> Vec<String> {
    let found = keys(graph).into_iter().find(|(k, _)| *k == key);
    let items = found.map_or_else(Vec::new, |(_, items)| items);
    items
        .iter()
        .map(|item| format!("{} ({})", item.what, item.detail))
        .collect()
}

// PILLAR-5: a node of the platform that names a type of a pillar of the core or of the runtime is
// an item, each pair once; a type of the root, a type of the platform and a call of a free function
// of a pillar are none.
#[test]
fn the_platform_names_no_type_of_a_pillar() {
    let perform = "pub struct Own;\n\
                   pub fn go(c: crate::core::docs::Cmd, s: &crate::runtime::media::Speaker, \
                   m: crate::core::app::Msg, o: Own) { crate::runtime::docs::handle(); }\n\
                   pub fn again(c: crate::core::docs::Cmd) {}\n";
    let graph = fixture(&[
        ("runtime::platform::perform", perform),
        ("core::docs", "pub enum Cmd {}\n"),
        ("core::app", "pub enum Msg {}\n"),
        ("runtime::media", "pub struct Speaker;\n"),
        ("runtime::docs", "pub fn handle() {}\n"),
    ]);
    assert_eq!(
        items(&graph, "graph_platform_to_pillar"),
        [
            "runtime::platform::perform::fn → core::docs::Cmd (uses)",
            "runtime::platform::perform::fn → runtime::media::Speaker (uses)",
        ]
    );
}

// PILLAR-6: a model of `shared` and a decision of `shared` (a function that gives a message) are
// items; a plain record and a function that gives no message are none.
#[test]
fn shared_holds_no_model_and_no_decision() {
    let shared = "pub struct Plain { pub n: u8 }\n\
                  pub fn size(p: &Plain) -> u8 { p.n }\n\
                  pub struct Counter { n: u8 }\n\
                  impl Counter { pub fn update(&mut self) { self.n += 1; } }\n\
                  pub fn ask() -> crate::core::docs::Msg { crate::core::docs::Msg::Go }\n";
    let graph = fixture(&[
        ("core::shared::a", shared),
        ("core::docs", "pub enum Msg { Go }\n"),
    ]);
    assert_eq!(
        items(&graph, "graph_shared_models_and_decisions"),
        [
            "core::shared::a::Counter (model)",
            "core::shared::a::ask (decision)"
        ]
    );
}

// PILLAR-7: the fan-out of the root is each component of the core that `core::app` or `core::ui`
// names, once with the kinds of all its edges; `shared` and a component that only a pillar names
// are none.
#[test]
fn the_fan_out_of_the_root_counts_each_component_that_it_names() {
    let app = "pub struct App { d: crate::core::docs::Docs, p: crate::core::shared::Plain }\n";
    let ui = "pub fn draw(d: &crate::core::docs::Docs, m: &crate::core::media::music::Music) {}\n";
    let docs = "pub struct Docs { v: crate::core::machine::version::Version }\n";
    let graph = fixture(&[
        ("core::app", app),
        ("core::ui", ui),
        ("core::docs", docs),
        ("core::shared", "pub struct Plain;\n"),
        ("core::media::music", "pub struct Music;\n"),
        ("core::machine::version", "pub struct Version;\n"),
    ]);
    assert_eq!(
        items(&graph, "graph_root_fan_out"),
        ["root → core/docs (has, uses)", "root → core/music (uses)"]
    );
}

// PILLAR-7: the LCOM4 of a pillar is the number of parts of the nodes of its core part, linked by
// the edges between them; the root and the runtime part link no parts. A part is named by its
// components, and by its first node too where another part has the same components.
#[test]
fn the_lcom4_of_a_pillar_counts_the_parts_of_its_core_part() {
    let version = "pub struct Version { m: Msg, a: A }\npub enum Msg {}\n\
                   pub struct A;\npub struct Lone;\n";
    let app = "pub struct App { v: crate::core::machine::version::Version, \
               l: crate::core::machine::watch_limit::Limit }\n";
    let handler = "pub fn go(v: crate::core::machine::version::Version, \
                   l: crate::core::machine::watch_limit::Limit) {}\n";
    let graph = fixture(&[
        ("core::machine::version", version),
        ("core::machine::watch_limit", "pub struct Limit;\n"),
        ("core::app", app),
        ("runtime::machine::perform_settings", handler),
    ]);
    assert_eq!(
        items(&graph, "graph_pillar_lcom4_machine"),
        [
            "core/machine: {version} at core::machine::version::A (LCOM4 3)",
            "core/machine: {version} at core::machine::version::Lone (LCOM4 3)",
            "core/machine: {watch_limit} (LCOM4 3)",
        ]
    );
    assert!(items(&graph, "graph_pillar_lcom4_docs").is_empty());
}

// PILLAR-7: each pillar folder of the core has the key of its LCOM4, and no other folder has one.
#[test]
fn each_pillar_of_the_core_has_a_key_of_its_lcom4() {
    let graph = fixture(&[]);
    let found: BTreeSet<&str> = keys(&graph)
        .into_iter()
        .map(|(key, _)| key)
        .filter(|key| key.starts_with(LCOM4))
        .collect();
    let want = BTreeSet::from([
        "graph_pillar_lcom4_agent",
        "graph_pillar_lcom4_codenav",
        "graph_pillar_lcom4_docs",
        "graph_pillar_lcom4_machine",
        "graph_pillar_lcom4_media",
        "graph_pillar_lcom4_screen",
    ]);
    assert_eq!(found, want);
}

// PILLAR-7: the failure of the key of the LCOM4 of a pillar names the requirement with its
// sentence and the fix of the rule `graph_pillar_lcom4_`, whose name starts the name of the key.
#[test]
fn the_failure_of_the_lcom4_of_a_pillar_names_its_rule() {
    let item = Item {
        at: String::new(),
        what: "core/docs: {tree}".to_string(),
        detail: "LCOM4 2".to_string(),
        fix: String::new(),
    };
    let text = failure::failure(
        "graph_pillar_lcom4_docs",
        Some(1),
        &[item.clone(), item],
        &BTreeSet::new(),
    );
    let text = text.unwrap_or_default();
    assert!(
        text.contains("PILLAR-7: The fan-out of the root and the cohesion number (LCOM4)"),
        "{text}"
    );
    assert!(
        text.contains("Fix: link the part to the rest of its pillar through the group"),
        "{text}"
    );
}

// PILLAR-5, PILLAR-6, PILLAR-7: the acceptance test of docs/zendo/internals/pillars.md. Given the
// type graph of the app, the count of PILLAR-6 is 0 and no count of PILLAR-5 or PILLAR-7 is above
// its number in tests/graph-baseline.toml (a key with no line is strict at 0). The count of
// PILLAR-5 is above 0 until the platform takes the names of the pillars out of its modules
// (docs/milestones/pillars-move.md, temporary behavior); its baseline goes down to 0 then.
#[test]
fn the_graph_keeps_the_pillars() {
    let table: toml::Table = fs::read_to_string(BASELINE).unwrap().parse().unwrap();
    let number = |key: &str| {
        let line = table.get(key).and_then(toml::Value::as_integer);
        line.map_or(0, |n| usize::try_from(n).unwrap_or(usize::MAX))
    };
    let graph = graph(&sources(), &[]);
    let found = keys(&graph);
    let line = |item: &Item| item.line();
    let shared = found
        .iter()
        .find(|(key, _)| *key == "graph_shared_models_and_decisions");
    let shared: Vec<String> = shared
        .into_iter()
        .flat_map(|(_, i)| i.iter().map(line))
        .collect();
    assert!(
        shared.is_empty(),
        "`shared` holds a model or a decision (PILLAR-6): move each into the pillar whose data it \
         reads:\n{}",
        shared.join("\n")
    );
    let above: Vec<String> = found
        .iter()
        .filter(|(key, items)| items.len() > number(key))
        .map(|(key, items)| {
            format!(
                "`{key}` is {} in {BASELINE}, and the code has {}",
                number(key),
                items.len()
            )
        })
        .collect();
    assert!(
        above.is_empty(),
        "a count of the pillars is above its baseline (PILLAR-5, PILLAR-7): fix each new item \
         (the test the_numbers_of_the_graph_of_the_app_only_go_down names them):\n{}",
        above.join("\n")
    );
}
