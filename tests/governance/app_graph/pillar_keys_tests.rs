//! The tests of the keys of the pillars (`pillar_keys.rs`, PILLAR-5, PILLAR-6, PILLAR-7).

use std::collections::BTreeSet;
use std::fs;

use super::pillar_keys::{LCOM4, LOOSE, keys};
use super::{BASELINE, Graph, Item, failure, fixture, graph, sources};

/// The items of `key` of the keys of the pillars.
fn found(graph: &Graph, key: &str) -> Vec<Item> {
    let found = keys(graph).into_iter().find(|(k, _)| *k == key);
    found.map_or_else(Vec::new, |(_, items)| items)
}

/// The items of `key` of the keys of the pillars, each as `what (detail)`.
fn items(graph: &Graph, key: &str) -> Vec<String> {
    found(graph, key).iter().map(failure::reported).collect()
}

// PILLAR-5: a node of the platform that names a type of a pillar of the core or of the runtime, or
// calls a function of a pillar, is an item, each pair once; a type of the root and a type of the
// platform are none, and a handler of a pillar of the runtime that names a type of a pillar of the
// core is no node of the platform.
#[test]
fn the_platform_names_no_type_and_calls_no_function_of_a_pillar() {
    let perform = "pub struct Own;\n\
                   pub fn go(c: crate::core::docs::Cmd, s: &crate::runtime::media::Speaker, \
                   m: crate::core::app::Msg, o: Own) { crate::runtime::docs::handle(); }\n\
                   pub fn again(c: crate::core::docs::Cmd) {}\n";
    let graph = fixture(&[
        ("runtime::platform::perform", perform),
        ("core::docs", "pub enum Cmd {}\n"),
        ("core::app", "pub enum Msg {}\n"),
        ("runtime::media", "pub struct Speaker;\n"),
        (
            "runtime::docs",
            "pub fn handle() {}\npub fn run(c: crate::core::docs::Cmd) {}\n",
        ),
    ]);
    assert_eq!(
        items(&graph, "graph_platform_to_pillar"),
        [
            "runtime::platform::perform::fn → core::docs::Cmd (uses)",
            "runtime::platform::perform::fn → runtime::media::Speaker (uses)",
            "runtime::platform::perform::fn → runtime::docs::fn (uses)",
        ]
    );
}

// PILLAR-6: a model of `shared` and a decision of `shared` (a function that gives a message) are
// items; a plain record, a function that gives no message, and a model and a decision of a pillar
// are none.
#[test]
fn shared_holds_no_model_and_no_decision() {
    let shared = "pub struct Plain { pub n: u8 }\n\
                  pub fn size(p: &Plain) -> u8 { p.n }\n\
                  pub struct Counter { n: u8 }\n\
                  impl Counter { pub fn update(&mut self) { self.n += 1; } }\n\
                  pub fn ask() -> crate::core::docs::Msg { crate::core::docs::Msg::Go }\n";
    let docs = "pub enum Msg { Go }\npub struct Docs { n: u8 }\n\
                impl Docs { pub fn update(&mut self) { self.n += 1; } }\n\
                pub fn go() -> Msg { Msg::Go }\n";
    let graph = fixture(&[("core::shared::a", shared), ("core::docs", docs)]);
    assert_eq!(
        items(&graph, "graph_shared_models_and_decisions"),
        [
            "core::shared::a::Counter (model)",
            "core::shared::a::ask (decision)"
        ]
    );
}

// PILLAR-7: the fan-out of the root is each component of the core that `core::app`, `core::ui` or
// `core` itself names, once with the kinds of all its edges; the root itself, `shared` and a
// component that only a pillar names are none.
#[test]
fn the_fan_out_of_the_root_counts_each_component_that_it_names() {
    let app = "pub struct App { d: crate::core::docs::Docs, p: crate::core::shared::Plain, \
               v: crate::core::ui::View }\n";
    let ui = "pub struct View;\n\
              pub fn draw(d: &crate::core::docs::Docs, m: &crate::core::media::music::Music) {}\n";
    let docs = "pub struct Docs { v: crate::core::machine::version::Version }\n";
    let graph = fixture(&[
        ("core::app", app),
        ("core::ui", ui),
        (
            "core",
            "pub fn tip(t: crate::core::screen::tips::Tips) {}\n",
        ),
        ("core::docs", docs),
        ("core::shared", "pub struct Plain;\n"),
        ("core::media::music", "pub struct Music;\n"),
        ("core::machine::version", "pub struct Version;\n"),
        ("core::screen::tips", "pub struct Tips;\n"),
    ]);
    assert_eq!(
        items(&graph, "graph_root_fan_out"),
        [
            "root → core/docs (has, uses)",
            "root → core/music (uses)",
            "root → core/tips (uses)"
        ]
    );
}

/// A model `name` of the module, with its message.
fn model(name: &str) -> String {
    format!(
        "pub struct {name} {{ m: Option<Msg> }}\npub enum Msg {{}}\nimpl {name} {{ pub fn update(&mut self, m: Msg) {{}} }}\n"
    )
}

// PILLAR-7: the classic LCOM4 of a pillar (information) is the number of parts of the nodes of its
// core part, linked by each edge between them; the root and the runtime part link no parts. A part
// is named by its components, and by its first node too where another part has the same ones.
#[test]
fn the_lcom4_of_a_pillar_counts_the_parts_of_its_core_part() {
    let version = model("Version") + "pub struct A { v: Version }\npub struct Lone;\n";
    let app = "pub struct App { v: crate::core::machine::version::Version, \
               l: crate::core::machine::watch_limit::Limit }\n";
    let handler = "pub fn go(v: crate::core::machine::version::Version, \
                   l: crate::core::machine::watch_limit::Limit) {}\n";
    let graph = fixture(&[
        ("core::machine::version", &version),
        ("core::machine::watch_limit", "pub struct Limit;\n"),
        ("core::app", app),
        ("runtime::machine::perform_settings", handler),
    ]);
    assert_eq!(
        items(&graph, "graph_pillar_lcom4_machine"),
        [
            "core/machine: {version} at core::machine::version::A (part)",
            "core/machine: {version} at core::machine::version::Lone (part)",
            "core/machine: {watch_limit} (part)",
        ]
    );
    assert!(items(&graph, "graph_pillar_lcom4_docs").is_empty());
}

// PILLAR-7: a part of the tree of the components of a pillar is loose when no struct outside the
// pillar holds a model of it. A model that the root holds is no loose part, and so is a child that
// its group holds; a component that only a sibling names is loose, since an edge between siblings
// links nothing (COMP-2), and so is a type that nothing in its component reaches.
#[test]
fn a_loose_part_of_a_pillar_is_one_that_no_holder_reaches() {
    let version = model("Version") + "pub struct Stray;\n";
    let limit = model("Limit").replace(
        "m: Option<Msg>",
        "m: Option<Msg>, v: Option<crate::core::machine::version::Msg>",
    );
    let app = "pub struct App { v: crate::core::machine::version::Version, \
               d: crate::core::docs::Docs }\n";
    let docs = model("Docs").replace("m: Option<Msg>", "m: Option<Msg>, t: tree::Tree");
    let graph = fixture(&[
        ("core::machine::version", &version),
        ("core::machine::watch_limit", &limit),
        ("core::app", app),
        ("core::docs", &docs),
        ("core::docs::tree", &model("Tree")),
    ]);
    assert_eq!(
        items(&graph, "graph_pillar_loose_parts_machine"),
        [
            "core/machine: {version} at core::machine::version::Stray (loose part)",
            "core/machine: {watch_limit} (loose part)",
        ]
    );
    assert!(items(&graph, "graph_pillar_loose_parts_docs").is_empty());
    assert_eq!(items(&graph, "graph_pillar_lcom4_machine").len(), 2);
}

// PILLAR-7, #229: a new loose part is the only new item of the failure: the detail of a part holds
// no count, so the parts that stay are not reported again.
#[test]
fn a_new_loose_part_is_the_only_new_item() {
    let app = "pub struct App { v: crate::core::machine::version::Version, \
               l: crate::core::machine::watch_limit::Limit }\n";
    let limit = model("Limit") + "pub struct Stray;\n";
    let before = fixture(&[
        (
            "core::machine::version",
            &(model("Version") + "pub struct Old;\n"),
        ),
        ("core::machine::watch_limit", &model("Limit")),
        ("core::app", app),
    ]);
    let after = fixture(&[
        (
            "core::machine::version",
            &(model("Version") + "pub struct Old;\n"),
        ),
        ("core::machine::watch_limit", &limit),
        ("core::app", app),
    ]);
    let key = "graph_pillar_loose_parts_machine";
    let listed: BTreeSet<String> = items(&before, key).into_iter().collect();
    let text = failure::failure(key, Some(1), &found(&after, key), &listed).unwrap_or_default();
    let new = text
        .lines()
        .filter(|l| l.contains("(loose part)"))
        .collect::<Vec<_>>();
    assert_eq!(
        new,
        ["  core/machine: {watch_limit} at core::machine::watch_limit::Stray (loose part)"],
        "{text}"
    );
    assert!(!text.contains("Removed:"), "{text}");
}

// PILLAR-7: each pillar folder of the core has the key of its loose parts and the key of its LCOM4,
// and no other folder has one.
#[test]
fn each_pillar_of_the_core_has_its_keys() {
    let graph = fixture(&[]);
    let names: Vec<&str> = keys(&graph).into_iter().map(|(key, _)| key).collect();
    for start in [LOOSE, LCOM4] {
        let found: BTreeSet<&str> = names
            .iter()
            .filter_map(|key| key.strip_prefix(start))
            .collect();
        let want = BTreeSet::from(["agent", "codenav", "docs", "machine", "media", "screen"]);
        assert_eq!(found, want, "{start}");
    }
    assert!(names.contains(&"graph_pillar_loose_parts_screen"));
    assert!(names.contains(&"graph_pillar_lcom4_screen"));
}

// PILLAR-7: the LCOM4 of a pillar is information, and the loose parts gate; the failure of a key
// of the loose parts names the requirement with its sentence and the fix of its rule, whose name
// starts the name of the key, and that fix adds no group (ADR 0048 rule 3).
#[test]
fn the_failure_of_the_loose_parts_names_its_rule() {
    assert!(failure::is_information("graph_pillar_lcom4_docs"));
    assert!(!failure::is_information("graph_pillar_loose_parts_docs"));
    let item = Item {
        at: String::new(),
        what: "core/docs: {tree}".to_string(),
        detail: "loose part".to_string(),
        fix: String::new(),
    };
    let text = failure::failure(
        "graph_pillar_loose_parts_docs",
        None,
        &[item],
        &BTreeSet::new(),
    );
    let text = text.unwrap_or_default();
    assert!(
        text.contains("PILLAR-7: The fan-out of the root and the cohesion number (LCOM4)"),
        "{text}"
    );
    assert!(
        text.contains("Fix: move the loose module or type into the component that uses it"),
        "{text}"
    );
    assert!(text.contains("add no group"), "{text}");
}

// PILLAR-5, PILLAR-6, PILLAR-7: the acceptance test of docs/zendo/internals/pillars.md. Given the
// type graph of the app, the count of PILLAR-6 is 0 and no gated count of PILLAR-5 or PILLAR-7 is
// above its number in tests/graph-baseline.toml (a key with no line is strict at 0; the LCOM4 of a
// pillar is information). The count of PILLAR-5 is above 0 until the platform takes the names of
// the pillars out of its modules (docs/milestones/pillars-move.md, temporary behavior); its
// baseline goes down to 0 then.
#[test]
fn the_graph_keeps_the_pillars() {
    let table: toml::Table = fs::read_to_string(BASELINE).unwrap().parse().unwrap();
    let number = |key: &str| {
        let line = table.get(key).and_then(toml::Value::as_integer);
        line.map_or(0, |n| usize::try_from(n).unwrap_or(usize::MAX))
    };
    let graph = graph(&sources(), &[]);
    let keys = keys(&graph);
    let line = |item: &Item| item.line();
    let shared = keys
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
    let above: Vec<String> = keys
        .iter()
        .filter(|(key, items)| !failure::is_information(key) && items.len() > number(key))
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
