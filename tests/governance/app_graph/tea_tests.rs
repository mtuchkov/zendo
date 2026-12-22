//! The tests of the TEA keys of the app graph (issue #223) on small fixtures: a root `App` with
//! two components `a` and `b`, each with its model, its messages, its `update`, its view and its
//! unit tests; each test breaks one rule.

use std::collections::BTreeSet;

use super::nodes::Source;
use super::{Graph, Item, failure, graph, keys, report, ungated};
use crate::exceptions;
use std::{fs, slice};

/// The root: it holds the models of `a` and `b`, and its message wraps theirs.
pub(super) const APP: &str = "pub struct App { a: crate::core::a::A, b: crate::core::b::B }\n\
                   pub enum Msg { A(crate::core::a::Msg), B(crate::core::b::Msg) }\n\
                   impl App { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";

/// A component with its model `name`, its messages, its out-messages, its `update` and its view.
fn part(name: &str) -> String {
    format!(
        "pub struct {name};\npub enum Msg {{ Go }}\npub enum Out {{ Done }}\n\
         impl {name} {{ pub fn update(&mut self, m: Msg) {{}} pub fn view(&self) -> crate::view::Ui {{ todo!() }} }}\n"
    )
}

/// A unit test that names only its own component, and a child of it for the root.
const OWN_TEST: &str = "use super::*;\n#[test]\nfn t() { let _ = Msg::Go; }\n";

/// The source of the module `module`, in the file of its path; a module `x::tests` is the file
/// `x_tests.rs`, and a module `tests::x` the integration test `tests/x.rs`.
fn source(module: &str, text: &str) -> Source {
    let parts: Vec<String> = module.split("::").map(str::to_string).collect();
    let file = match parts.split_last() {
        _ if parts[0] == "tests" => format!("{}.rs", parts.join("/")),
        Some((last, rest)) if last == "tests" => format!("src/{}_tests.rs", rest.join("/")),
        _ => format!("src/{}.rs", parts.join("/")),
    };
    Source {
        file,
        module: parts,
        tree: syn::parse_file(text).unwrap(),
    }
}

/// The graph of the root, `a` and `b`, with `changed` in place of a module of the same name and
/// the modules that it adds, and the unit tests of the three but those that `tests` replaces.
pub(super) fn tree(changed: &[(&str, &str)], tests: &[(&str, &str)]) -> Graph {
    let (a, b) = (part("A"), part("B"));
    let base = [
        ("core::app", APP),
        ("core::a", a.as_str()),
        ("core::b", b.as_str()),
    ];
    let own = [
        (
            "core::app::tests",
            "use super::*;\n#[test]\nfn t() { let _ = crate::core::a::Msg::Go; }\n",
        ),
        ("core::a::tests", OWN_TEST),
        ("core::b::tests", OWN_TEST),
    ];
    let merge = |base: &[(&'static str, &str)], new: &[(&str, &str)]| {
        let kept = base
            .iter()
            .filter(|(m, _)| !new.iter().any(|(n, _)| n == m));
        let all = kept.map(|(m, t)| source(m, t));
        all.chain(new.iter().map(|(m, t)| source(m, t)))
            .collect::<Vec<_>>()
    };
    let sources = merge(&base, changed);
    let tests = merge(&own, tests);
    // An empty text takes the unit tests of a component away.
    let tests = tests
        .into_iter()
        .filter(|t| !t.tree.items.is_empty())
        .collect::<Vec<_>>();
    graph(&ungated(sources), &tests)
}

/// The lines of the items of `key`.
fn items(graph: &Graph, key: &str) -> Vec<String> {
    let found = keys(graph).into_iter().find(|(k, _)| *k == key);
    found.map_or_else(Vec::new, |(_, items)| {
        items.iter().map(Item::line).collect()
    })
}

/// The items of `key`.
fn items_of(graph: &Graph, key: &str) -> Vec<Item> {
    let found = keys(graph).into_iter().find(|(k, _)| *k == key);
    found.map_or_else(Vec::new, |(_, items)| items)
}

/// The TEA keys.
const TEA: [&str; 7] = [
    "tea_components_without_shape",
    "tea_edges_past_the_parent",
    "tea_flat_messages",
    "tea_components_without_alone_test",
    "tea_runtime_past_update",
    "tea_tests_past_update",
    "tea_edges_through_the_root",
];

// COMP-1, COMP-2, COMP-4, COMP-5: a root with two components, each with its own shape and unit
// tests, breaks no TEA rule.
#[test]
fn a_tree_of_components_breaks_no_tea_rule() {
    let graph = tree(&[], &[]);
    for key in TEA {
        assert_eq!(items(&graph, key), Vec::<String>::new(), "{key}");
    }
}

/// A component `b` without `update` (COMP-1).
fn without_update() -> Graph {
    let b = "pub struct B;\npub enum Msg { Go }\nimpl B { pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    tree(&[("core::b", b)], &[])
}

/// A component `b` that names `a`, its sibling (COMP-2).
fn sibling() -> Graph {
    let b = format!(
        "{}pub struct Seen {{ out: crate::core::a::Out }}\n",
        part("B")
    );
    tree(&[("core::b", &b)], &[])
}

/// A variant `Key` of the message of the root that wraps no message of a child (COMP-5).
fn flat_key() -> Graph {
    let app = APP.replace(
        "B(crate::core::b::Msg) }",
        "B(crate::core::b::Msg),\n    Key(u8) }",
    );
    tree(&[("core::app", &app)], &[])
}

/// A component `a` with no unit tests, and a component `b` whose test names `a` (COMP-4).
fn not_alone() -> Graph {
    let names = "use super::*;\n#[test]\nfn t() { let _ = crate::core::a::A; }\n";
    tree(&[], &[("core::b::tests", names), ("core::a::tests", "")])
}

/// A runtime that calls `init`, `update` and a query, names a command and what it carries, the
/// model and the value of a query, and changes the model with `poke`, names a part of it, and
/// calls the `update` of a child with its `Out`, a helper that reads no model, and an `update` of
/// a part of the root other than `app::step::update` (CORE-3).
fn past_update() -> Graph {
    let app = format!(
        "{APP}pub fn poke(app: &mut App) {{}}\n\
         pub fn count(app: &App) -> usize {{ 0 }}\npub enum Cmd {{ Go(Load) }}\npub struct Load;\n\
         pub struct Seen;\npub fn seen(app: &App) -> Seen {{ Seen }}\n\
         pub fn label(outs: Vec<crate::core::a::Out>) -> usize {{ 0 }}\n"
    );
    let runtime = "pub fn run(m: crate::core::app::Msg) {\n\
                   let mut app = crate::core::app::new::init();\n\
                   app.update(m);\n\
                   crate::core::app::poke(&mut app);\n\
                   let _ = (crate::core::app::count(&app), crate::core::app::Cmd::Go(crate::core::app::Load));\n\
                   let _: (crate::core::app::App, crate::core::app::Seen, crate::core::a::A) = todo!();\n\
                   let _: Vec<crate::core::a::Out> = crate::core::a::update(&mut todo!(), crate::core::a::Msg::Go);\n\
                   let _ = crate::core::app::label(Vec::new());\n\
                   let _: Vec<crate::core::app::tree::Typed> = crate::core::app::tree::update(&mut todo!(), 1);\n}\n";
    let init = "pub fn init() -> super::App { todo!() }\n";
    let tree_of_root = "pub struct Tree;\npub struct Typed;\n\
                        pub fn update(t: &mut Tree, m: u8) -> Vec<Typed> { todo!() }\n";
    let a = format!(
        "{}pub fn update(a: &mut A, m: Msg) -> Vec<Out> {{ todo!() }}\n",
        part("A")
    );
    tree(
        &[
            ("core::app", &app),
            ("core::app::new", init),
            ("core::app::tree", tree_of_root),
            ("core::a", &a),
            ("runtime", runtime),
        ],
        &[],
    )
}

/// A unit test of the runtime in a module that is not named `tests`, and an integration test.
/// They call `init`, a query, a function that changes the model and a helper that reads no model,
/// and name a command, a message and what they carry, a type and a constant. They do it through a
/// path, a `use` of the crate (`zendo` in the integration test) with a rename and nested groups, a
/// module that a `use` names, a glob (`slide`, which only the glob names), a macro, a `use` in a
/// function, and an inline module with a function of its own of the same name. `crate` in an
/// integration test is the test program (CORE-3).
fn tests_past_update() -> Graph {
    let app = format!(
        "{APP}pub fn poke(app: &mut App) {{}}\n\
         pub fn count(app: &App) -> usize {{ 0 }}\npub enum Cmd {{ Go(Load) }}\npub struct Load;\n\
         pub fn ask() -> String {{ String::new() }}\npub fn mark() -> u8 {{ 0 }}\n\
         pub const KEY: u8 = 0;\npub struct Seen;\n"
    );
    let init = "pub fn init() -> super::App { todo!() }\n";
    let tree_of_root = "pub fn update(t: &mut super::App, m: u8) {}\npub fn shift(t: &mut super::App) {}\n\
         pub fn slide(t: &mut super::App) {}\n";
    let runtime = "pub fn run(m: crate::core::app::Msg) {}\n";
    let unit = "use super::*;\nuse crate::core::app::poke;\n#[test]\nfn t() {\n\
                let mut app = crate::core::app::new::init();\n\
                poke(&mut app);\n\
                let _ = (crate::core::app::count(&app), crate::core::app::Cmd::Go(crate::core::app::Load), \
                crate::core::app::Seen, crate::core::app::KEY);\n\
                run(crate::core::app::Msg::A(crate::core::a::Msg::Go));\n}\n";
    let integration = "use zendo::core::app::{poke, App, ask};\n\
                       use zendo::core::{a, app::{tree::{shift as nudge}}};\n\
                       use zendo::core::app::tree::*;\n\
                       mod inner { fn ask() {} fn t() { ask(); zendo::core::app::tree::update(&mut todo!(), 2); } }\n\
                       fn before() { mark(); }\n\
                       fn helper(app: &mut App) { poke(app); }\n\
                       #[test]\nfn t() {\n\
                       let mut app = zendo::core::app::new::init();\n\
                       let _ = (a::A, zendo::core::app::count(&app), crate::core::app::mark(), zendo::core::app::KEY, zendo::core::b::B);\n\
                       update(&mut app, 1);\n\
                       slide(&mut app);\n\
                       nudge(&mut app);\n\
                       assert_eq!(ask(), String::new());\n}\n\
                       fn later() { use zendo::core::app::mark; mark(); }\n";
    tree(
        &[
            ("core::app", &app),
            ("core::app::new", init),
            ("core::app::tree", tree_of_root),
            ("runtime", runtime),
        ],
        &[("runtime::scenario", unit), ("tests::chat", integration)],
    )
}

// COMP-1: a component without `update` has no model and no `update`.
#[test]
fn a_component_without_update_has_no_shape() {
    assert_eq!(
        items(&without_update(), "tea_components_without_shape"),
        ["src/core/b.rs:1  core/b (no model, no `update`)"]
    );
}

// COMP-2: a child that names its parent is an edge past the parent.
#[test]
fn a_child_that_names_its_parent_is_past_the_parent() {
    let a = format!(
        "{}pub fn back() {{ let _ = crate::core::app::App::view; }}\n",
        part("A")
    );
    let graph = tree(&[("core::a", &a)], &[]);
    let past = items_of(&graph, "tea_edges_past_the_parent");
    assert_eq!(
        past.iter().map(Item::line).collect::<Vec<_>>(),
        ["src/core/a.rs:5  core::a::fn → core::app::App (uses)"]
    );
    assert_eq!(
        past[0].fix,
        "return an out-message to the parent `root` in place of naming its type (COMP-3)"
    );
}

// COMP-2, COMP-8: a sibling that names a sibling is an edge past the parent, also when a message
// of the source wraps the type of the sibling.
#[test]
fn a_sibling_edge_is_past_the_parent() {
    assert_eq!(
        items(&sibling(), "tea_edges_past_the_parent"),
        ["src/core/b.rs:5  core::b::Seen → core::a::Out (has)"]
    );
    let wraps = "pub struct B;\npub enum Msg { Go, FromA(crate::core::a::Out) }\n\
                 impl B { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let graph = tree(&[("core::b", wraps)], &[]);
    assert_eq!(
        items(&graph, "tea_edges_past_the_parent"),
        ["src/core/b.rs:2  core::b::Msg → core::a::Out (has)"]
    );
}

// COMP-7: the fix of an edge between two cousins names their nearest common parent.
#[test]
fn the_fix_of_a_cousin_edge_names_the_nearest_common_parent() {
    let a = "pub struct A { c: crate::core::c::C }\npub enum Msg { Go, C(crate::core::c::Msg) }\n\
             impl A { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let b = "pub struct B { d: crate::core::d::D }\npub enum Msg { Go, D(crate::core::d::Msg) }\n\
             impl B { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let c = format!(
        "{}pub struct Seen {{ d: crate::core::d::Out }}\n",
        part("C")
    );
    let d = part("D");
    let tests = [("core::c::tests", OWN_TEST), ("core::d::tests", OWN_TEST)];
    let graph = tree(
        &[
            ("core::a", a),
            ("core::b", b),
            ("core::c", &c),
            ("core::d", &d),
        ],
        &tests,
    );
    let past = items_of(&graph, "tea_edges_past_the_parent");
    assert_eq!(
        past.iter().map(Item::line).collect::<Vec<_>>(),
        ["src/core/c.rs:5  core::c::Seen → core::d::Out (has)"]
    );
    assert_eq!(
        past[0].fix,
        "send an out-message up to `root`, the nearest common parent of `c` and `d`, which sends a message down to `d` (COMP-7)"
    );
}

// COMP-1: a view draws into a frame, or reads its model and gives a value that is no reference,
// no option and no number: a getter named `view` is none.
#[test]
fn a_view_draws_a_frame_or_gives_a_value() {
    let with = |view: &str| {
        let b = format!(
            "pub struct B;\npub enum Msg {{ Go }}\nimpl B {{ pub fn update(&mut self, m: Msg) {{}} }}\n{view}\n"
        );
        items(
            &tree(&[("core::b", &b)], &[]),
            "tea_components_without_shape",
        )
    };
    let none = ["src/core/b.rs:1  core/b (no view)"];
    assert_eq!(
        with("impl B { pub fn view(&self) -> Option<usize> { None } }"),
        none
    );
    assert_eq!(with("impl B { pub fn view(&self) -> usize { 0 } }"), none);
    assert_eq!(with("impl B { pub fn draw(&self) -> usize { 0 } }"), none);
    assert_eq!(
        with("impl B { pub fn view(&mut self) -> Vec<u8> { todo!() } }"),
        none
    );
    assert_eq!(
        with("impl B { pub fn view(&self) -> Option<&u8> { None } }"),
        none
    );
    assert_eq!(
        with("pub fn draw(f: &mut ratatui::Frame, b: &B) {}"),
        Vec::<String>::new()
    );
    assert_eq!(
        with("pub fn view(b: &B) -> crate::view::Ui { todo!() }"),
        Vec::<String>::new()
    );
}

// COMP-1: a parent holds the model of a child in a field of a struct; a variant of an enum that
// carries the model holds none.
#[test]
fn a_variant_that_carries_a_model_makes_no_parent() {
    let b = format!("{}pub enum Kept {{ A(crate::core::a::A) }}\n", part("B"));
    let graph = tree(&[("core::b", &b)], &[]);
    let parents = super::tea::parents(&graph);
    assert_eq!(parents["a"], BTreeSet::from(["root".to_string()]));
}

// COMP-7: the parent of a component is the deepest one that holds its model; the root that names
// a grandchild goes past its parent, but for a message that a component under the root wraps.
#[test]
fn the_parent_is_the_deepest_holder_of_the_model() {
    let app = "pub struct App { a: crate::core::a::A, b: crate::core::b::B, c: crate::core::c::C }\n\
               pub enum Msg { A(crate::core::a::Msg), B(crate::core::b::Msg) }\n\
               impl App { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n\
               pub fn go() { let _ = crate::core::c::Msg::Go; }\n";
    let a = "pub struct A { c: crate::core::c::C }\npub enum Msg { Go, C(crate::core::c::Msg) }\n\
             impl A { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let c = part("C");
    let graph = tree(
        &[("core::app", app), ("core::a", a), ("core::c", &c)],
        &[("core::c::tests", OWN_TEST)],
    );
    let parents = super::tea::parents(&graph);
    assert_eq!(parents["c"], BTreeSet::from(["a".to_string()]));
    assert_eq!(parents["a"], BTreeSet::from(["root".to_string()]));
    let past = items_of(&graph, "tea_edges_past_the_parent");
    assert_eq!(
        past.iter().map(Item::line).collect::<Vec<_>>(),
        ["src/core/app.rs:1  core::app::App → core::c::C (has)"]
    );
    assert_eq!(
        past[0].fix,
        "give the message to `a`, the parent of `c`, which gives it to `c` (COMP-7)"
    );
}

// COMP-5: a variant of the message of a parent that wraps no type of a child is flat, unless the
// baseline keeps it by name; the message of another module that the parent brings with a `use` is
// not its own.
#[test]
fn a_flat_variant_of_a_parent_counts_unless_kept() {
    let app = format!("{APP}pub use crate::agent::Cmd;\n");
    let graph = tree(
        &[("core::app", &app), ("agent", "pub enum Cmd { Prompt }\n")],
        &[],
    );
    assert_eq!(items(&graph, "tea_flat_messages"), Vec::<String>::new());
    let mut graph = flat_key();
    assert_eq!(
        items(&graph, "tea_flat_messages"),
        ["src/core/app.rs:3  core::app::Msg::Key (flat)"]
    );
    graph.kept = BTreeSet::from(["core::app::Msg::Key".to_string()]);
    assert_eq!(items(&graph, "tea_flat_messages"), Vec::<String>::new());
}

// COMP-5 (#243): a variant wraps a child only when one field carries a message of the child, also
// in a `Box`, and no other field holds a type of a component other than the parent. A message of
// the child is an enum of it whose name ends with `Msg` or `Cmd`, or an enum that one of them
// carries directly, such as an answer. The `Out` of a child goes up to the parent, so a variant
// that carries it is flat. A dummy field of a type of a child, a model of a child, a `Vec` of
// messages of a child, an enum of a child that no message of it carries directly, or a message of
// a child beside a type of another component, leave the variant flat too; a command of a child
// beside data of the root (`Cmd::Tips { ask, layers }`) wraps it.
#[test]
fn a_variant_wraps_a_child_only_by_its_message_beside_root_data() {
    let app = "pub struct App { a: crate::core::a::A, b: crate::core::b::B }\n\
               pub enum Msg {\n\
               A(crate::core::a::Msg),\n\
               Boxed(Box<crate::core::b::Msg>),\n\
               Done(crate::core::a::Out),\n\
               Answer(crate::core::a::News),\n\
               Dummy { x: u8, d: crate::core::a::Seen },\n\
               Model(crate::core::a::A),\n\
               Many(Vec<crate::core::a::Msg>),\n\
               Mixed { go: crate::core::a::Msg, other: crate::core::b::B },\n\
               Kind(crate::core::a::Kind),\n\
               Deep(crate::core::a::Deeper),\n\
               }\n\
               pub enum Cmd { A { ask: crate::core::a::AskCmd, layers: crate::setup::Sources } }\n\
               impl App { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let a = part("A").replace("pub enum Msg { Go }", "pub enum Msg { Go, News(News) }")
        + "pub enum AskCmd { Ask }\npub enum News { Seen, Deep(Deeper) }\npub enum Deeper { Two }\n\
           pub enum Kind { One }\npub struct Seen;\n";
    let graph = tree(
        &[
            ("core::app", app),
            ("core::a", &a),
            ("setup", "pub struct Sources;\n"),
        ],
        &[],
    );
    assert_eq!(
        items(&graph, "tea_flat_messages"),
        [
            "src/core/app.rs:5  core::app::Msg::Done (flat)",
            "src/core/app.rs:7  core::app::Msg::Dummy (flat)",
            "src/core/app.rs:8  core::app::Msg::Model (flat)",
            "src/core/app.rs:9  core::app::Msg::Many (flat)",
            "src/core/app.rs:10  core::app::Msg::Mixed (flat)",
            "src/core/app.rs:11  core::app::Msg::Kind (flat)",
            "src/core/app.rs:12  core::app::Msg::Deep (flat)",
        ]
    );
}

// COMP-4: a component with no unit tests, and one whose unit tests name a type of another
// component, are not tested alone.
#[test]
fn a_test_that_names_another_component_is_not_alone() {
    assert_eq!(
        items(&not_alone(), "tea_components_without_alone_test"),
        [
            "src/core/a.rs:1  core/a (no unit tests)",
            "src/core/b_tests.rs:3  core/b (names `core::a::A`)",
        ]
    );
}

// CORE-3: a path of the runtime into the core counts, but the messages, the commands and what
// they carry, the seam of the root (`app::new::init`, `app::step::update`, the view) and the
// queries, with the types of their parameters and of their values; a part of the model, the
// `update` of a child with its `Out`, another `update` of the root, and a function that reads no
// model, count.
#[test]
fn a_runtime_path_past_update_counts() {
    assert_eq!(
        items(&past_update(), "tea_runtime_past_update"),
        [
            "src/runtime.rs:6  runtime → core::a::A (path)",
            "src/runtime.rs:7  runtime → core::a::Out (path)",
            "src/runtime.rs:7  runtime → core::a::update (path)",
            "src/runtime.rs:8  runtime → core::app::label (path)",
            "src/runtime.rs:4  runtime → core::app::poke (path)",
            "src/runtime.rs:9  runtime → core::app::tree::Typed (path)",
            "src/runtime.rs:9  runtime → core::app::tree::update (path)",
        ]
    );
}

// CORE-3 (plan of #188, D1 and section 5): the unit tests of the runtime and the integration
// tests count each call of a free function of the core past `update`, also of a helper that reads
// no model, by its name in a macro too, each distinct function of a file once at its first line.
// `init`, a query, a type and a constant count not. A `use` holds in its module or its function
// only, and a path of `crate` in an integration test names the test program, not zendo.
#[test]
fn a_test_call_past_update_counts() {
    let graph = tests_past_update();
    assert_eq!(
        items(&graph, "tea_tests_past_update"),
        [
            "src/runtime/scenario.rs:6  runtime::scenario → core::app::poke (call)",
            "tests/chat.rs:14  tests::chat → core::app::ask (call)",
            "tests/chat.rs:16  tests::chat → core::app::mark (call)",
            "tests/chat.rs:6  tests::chat → core::app::poke (call)",
            "tests/chat.rs:13  tests::chat → core::app::tree::shift (call)",
            "tests/chat.rs:12  tests::chat → core::app::tree::slide (call)",
            "tests/chat.rs:4  tests::chat → core::app::tree::update (call)",
        ]
    );
    assert_eq!(
        items(&graph, "tea_runtime_past_update"),
        Vec::<String>::new(),
        "the tests are no program of the runtime"
    );
}

// CORE-3 (plan of #188, D1): the key reads the unit tests of the runtime also where a `#[path]`
// gives their module another name than `tests`, and each integration test with the module of its
// file, where `mod.rs` is its folder.
#[test]
fn the_key_reads_each_unit_test_of_the_runtime_and_each_integration_test() {
    let tests = super::tests();
    let module = |file: &str| {
        let found = tests.iter().find(|t| t.file == file);
        found.map(|t| t.module.join("::"))
    };
    assert_eq!(
        module("src/runtime/terminal_scenario_tests.rs").as_deref(),
        Some("runtime::terminal::scenario")
    );
    assert_eq!(
        module("tests/common/mod.rs").as_deref(),
        Some("tests::common")
    );
}

// The check of the baseline fails on a line that names no key and on a kept name that is no flat
// variant; the check of the exceptions fails on a kept name with no reason or no end (#229).
#[test]
fn the_check_of_the_baseline_fails_on_unknown_and_wrong_names() {
    let text = "nope = 1\n[tea_flat_messages_kept]\n\
                \"core::app::Msg::Key\" = { reason = \"input\", issue = 187 }\n\
                \"core::app::Msg::A\" = { reason = \"a child\", issue = 187 }\n\
                \"core::app::Msg::Gone\" = { issue = 187 }\n\
                \"core::app::Msg::Noissue\" = { reason = \"x\" }\n";
    let table: toml::Table = text.parse().unwrap();
    let mut graph = flat_key();
    graph.kept = failure::kept(&table);
    let found = failure::check(&table, &keys(&graph), &graph, &Default::default());
    let kept = "in [tea_flat_messages_kept] of tests/graph-baseline.toml";
    for want in [
        "`nope` in tests/graph-baseline.toml is no key of the check: delete its line.".to_string(),
        format!("`core::app::Msg::A` {kept} is no flat variant of a parent: delete its line."),
    ] {
        assert!(found.contains(&want), "{want}: {found:#?}");
    }
    let wrong = exceptions::problems("tests/graph-baseline.toml", text);
    let named = |name: &str| {
        format!("`tea_flat_messages_kept.core::app::Msg::{name}` of tests/graph-baseline.toml")
    };
    for want in [
        format!("{} needs a `reason`", named("Gone")),
        format!("{} needs one end", named("Noissue")),
    ] {
        assert!(
            wrong.iter().any(|w| w.starts_with(&want)),
            "{want}: {wrong:#?}"
        );
    }
    assert!(
        !found.iter().any(|f| f.contains("`core::app::Msg::Key`")),
        "{found:#?}"
    );
}

// A key with no line in the baseline is strict at 0. A line at 0 is strict too: a key leaves a
// baseline only at 0 at the base (.githooks/baseline-check.sh, #227), so the pull request that
// drives a key to 0 keeps its line at 0, and a later one deletes it.
#[test]
fn a_key_at_0_is_strict() {
    let item = Item {
        at: "src/core/app.rs:3".into(),
        what: "core::app::Msg::Key".into(),
        detail: "flat".into(),
        fix: String::new(),
    };
    let none = BTreeSet::new();
    assert_eq!(
        failure::failure("tea_flat_messages", None, &[], &none),
        None
    );
    let strict = failure::failure("tea_flat_messages", None, slice::from_ref(&item), &none);
    assert!(strict.is_some_and(|text| {
        text.starts_with("`tea_flat_messages` is strict at 0, and the code has 1.")
    }));
    assert_eq!(
        failure::failure("tea_flat_messages", Some(0), &[], &none),
        None,
        "a line at 0 holds the key at 0"
    );
    let zero = failure::failure("tea_flat_messages", Some(0), slice::from_ref(&item), &none);
    assert!(
        zero.is_some_and(|text| text.contains("is 0 in")),
        "a line at 0 is strict"
    );
    let lower = failure::failure(
        "tea_flat_messages",
        Some(1),
        &[],
        &BTreeSet::from(["core::app::Msg::Key (flat)".to_string()]),
    )
    .unwrap();
    assert!(
        lower.contains("Removed:\n  core::app::Msg::Key (flat)")
            && lower.contains("lower `tea_flat_messages` to 0"),
        "{lower}"
    );
}

/// The failure of `key` with the first item of `graph` as new and a removed item `x (y)`, for a
/// key that is strict at 0.
fn failure_of(graph: &Graph, key: &str) -> String {
    let removed = BTreeSet::from(["x (y)".to_string()]);
    failure::failure(key, None, &items_of(graph, key)[..1], &removed).unwrap_or_default()
}

// The text of a failure of each TEA key: the requirement and its sentence, the new item at its
// place with its fix in one sentence, and the removed item.
#[test]
fn the_failure_text_names_the_requirement_the_place_and_the_fix() {
    let sentence = |id: &str| {
        let found = failure::SENTENCES.iter().find(|(i, _)| *i == id).unwrap();
        format!("{id}: {}", found.1)
    };
    let cases: [(&str, Graph, &[&str], &str, &str); 6] = [
        (
            "tea_components_without_shape",
            without_update(),
            &["COMP-1"],
            "src/core/b.rs:1  core/b (no model, no `update`)",
            "give `core/b` a model, an `update` of its own (COMP-1)",
        ),
        (
            "tea_edges_past_the_parent",
            sibling(),
            &["COMP-2", "COMP-7", "COMP-8"],
            "src/core/b.rs:5  core::b::Seen → core::a::Out (has)",
            "send an out-message to the parent `root`, which gives a message to `a` (COMP-3)",
        ),
        (
            "tea_flat_messages",
            flat_key(),
            &["COMP-5"],
            "src/core/app.rs:3  core::app::Msg::Key (flat)",
            "move `Key` into the `Msg` of the child of `root` that handles it, and wrap that `Msg` in one variant (COMP-5)",
        ),
        (
            "tea_components_without_alone_test",
            not_alone(),
            &["COMP-4"],
            "src/core/a.rs:1  core/a (no unit tests)",
            "add a `*_tests.rs` file to `core/a` that gives its model a message and checks its model, its commands and its out-messages (COMP-4)",
        ),
        (
            "tea_runtime_past_update",
            past_update(),
            &["CORE-3"],
            "src/runtime.rs:6  runtime → core::a::A (path)",
            "give the core a message and let `update` do the work, or read the model through a query that changes nothing (CORE-3)",
        ),
        (
            "tea_tests_past_update",
            tests_past_update(),
            &["CORE-3"],
            "src/runtime/scenario.rs:6  runtime::scenario → core::app::poke (call)",
            "send the message or press the key of the user, and read the model through a query that changes nothing (CORE-3)",
        ),
    ];
    for (key, graph, ids, line, fix) in cases {
        let ids: Vec<String> = ids.iter().map(|id| sentence(id)).collect();
        let want = format!(
            "`{key}` is strict at 0, and the code has 1.\n{}\nNew:\n  {line}\n    Fix: {fix}.\n\
             Removed:\n  x (y)\nFix each new item: a number of the baseline does not go up (#229).",
            ids.join("\n")
        );
        assert_eq!(failure_of(&graph, key), want, "{key}");
    }
}

// The sentences of the failures are those of the requirement tables of docs/zendo/internals.
#[test]
fn the_sentences_of_the_failures_are_those_of_the_requirements() {
    let docs = ["components.md", "core-and-runtime.md"]
        .map(|f| fs::read_to_string(format!("docs/zendo/internals/{f}")).unwrap())
        .concat();
    for (id, sentence) in failure::SENTENCES {
        let row = docs.lines().find(|l| l.starts_with(&format!("| {id} |")));
        assert!(
            row.is_some_and(|r| r.contains(sentence)),
            "{id}: {sentence}"
        );
    }
    for (key, ids, _) in failure::RULES {
        assert!(
            ids.iter()
                .all(|id| failure::SENTENCES.iter().any(|(i, _)| i == id)),
            "{key}"
        );
    }
}

// The report lists the items of each TEA key above 0, and the component tree gives the model,
// the messages, the out-messages and the parent of each component.
#[test]
fn the_report_lists_the_tea_items_and_the_parents() {
    let graph = flat_key();
    let text = report::markdown(&graph, &keys(&graph));
    assert!(
        text.contains("### `tea_flat_messages`\n\n- `core::app::Msg::Key` (flat)\n"),
        "{text}"
    );
    assert!(
        !text.contains("### `tea_runtime_past_update`"),
        "a key at 0 lists no items: {text}"
    );
    assert!(
        text.contains("  - **a**: model `A`; messages `Msg`; out-messages `Out`; parent `root`\n"),
        "{text}"
    );
    let listed = report::listed(&text);
    assert_eq!(
        listed["tea_flat_messages"],
        BTreeSet::from(["core::app::Msg::Key (flat)".to_string()])
    );
}

/// The pairs of `key` as `A → B (kinds)`, with no place.
pub(super) fn pairs_of(graph: &Graph, key: &str) -> Vec<String> {
    let items = items_of(graph, key);
    items.iter().map(failure::reported).collect()
}

// COMP-2, COMP-5, COMP-7 (issue #225): a parent that holds the model of its child, wraps its
// message, matches its out-messages and calls its `update` and its view delegates to it, and adds
// no pair to `graph_core_cross_edges` and no read to `graph_foreign_reads`; a call of a method
// that the child does not define as a query, also through a parameter, and a child that names its
// parent, still count.
#[test]
fn a_parent_that_delegates_to_its_child_is_no_cross_edge() {
    let app = "pub struct App { a: crate::core::a::A, b: crate::core::b::B }\n\
               pub enum Msg { A(crate::core::a::Msg), B(crate::core::b::Msg) }\n\
               impl App {\n\
               pub fn update(&mut self, m: Msg) { if let Msg::A(m) = m { \
               for out in self.a.update(m) { match out { crate::core::a::Out::Done => {} } } } }\n\
               pub fn view(&self) -> crate::view::Ui { self.a.view() }\n\
               pub fn size(&self) -> usize { self.b.size() } }\n\
               pub fn show(a: &crate::core::a::A) -> crate::view::Ui { a.view() }\n\
               pub fn peek(b: &crate::core::b::B) -> usize { b.size() }\n";
    let graph = tree(&[("core::app", app)], &[]);
    let read = [
        "core::app::App → core::b::B (reads)",
        "core::app::fn → core::b::B (reads)",
    ];
    assert_eq!(pairs_of(&graph, "graph_core_cross_edges"), read);
    assert_eq!(pairs_of(&graph, "graph_foreign_reads"), read);
    let a = format!(
        "{}pub fn back() {{ let _ = crate::core::app::App::view; }}\n",
        part("A")
    );
    let graph = tree(&[("core::a", &a)], &[]);
    assert_eq!(
        pairs_of(&graph, "graph_core_cross_edges"),
        ["core::a::fn → core::app::App (uses)"]
    );
}

// CORE-3 (issue #225): the runtime that names the messages, the commands and what they carry
// adds no pair to `graph_cross_edges`; a type of the core past them still counts.
#[test]
fn a_runtime_that_names_the_messages_and_the_commands_is_no_cross_edge() {
    let app = format!("{APP}pub enum Cmd {{ Go(Load) }}\npub struct Load;\npub struct Seen;\n");
    let runtime = "pub fn run(m: crate::core::app::Msg) {\n\
                   let _ = crate::core::app::Cmd::Go(crate::core::app::Load);\n\
                   let _: (crate::core::app::Seen, crate::core::a::Msg) = todo!(); }\n";
    let graph = tree(&[("core::app", &app), ("runtime", runtime)], &[]);
    assert_eq!(
        pairs_of(&graph, "graph_cross_edges"),
        ["runtime::fn → core::app::Seen (uses)"]
    );
}

// CORE-3 (issue #188): a call of the runtime into `core::app::query`, whose every function reads
// `&App`, changes nothing and gives a value, goes through the door of the seam and adds no pair to
// `graph_cross_edges`. A call into another function of the core still counts, and so does a call
// into the module of the queries once a function of it changes the model, reads another model, or
// gives a model that the graph cannot type (`Option<&A>`, a tuple, a slice).
#[test]
fn a_call_of_a_query_of_the_root_is_no_cross_edge() {
    let query = "pub fn quit(app: &crate::core::app::App) -> bool { todo!() }\n";
    let other = "pub fn count(app: &crate::core::app::App) -> usize { 0 }\n";
    let runtime = "pub fn run(app: &crate::core::app::App) {\n\
                   let _ = (crate::core::app::query::quit(app), crate::core::app::other::count(app)); }\n";
    let with = |query: &str| {
        let changed = [
            ("core::app::query", query),
            ("core::app::other", other),
            ("runtime", runtime),
        ];
        let mut pairs = pairs_of(&tree(&changed, &[]), "graph_cross_edges");
        pairs.sort();
        pairs
    };
    let other_pair = "runtime::fn → core::app::other::fn (uses)";
    let query_pair = "runtime::fn → core::app::query::fn (uses)";
    assert_eq!(with(query), [other_pair], "a query is the door");
    let poke = format!("{query}pub fn poke(app: &mut crate::core::app::App) {{}}\n");
    assert_eq!(
        with(&poke),
        [other_pair, query_pair],
        "a change is no query"
    );
    let child = format!("{query}pub fn a(a: &crate::core::a::A) -> usize {{ 0 }}\n");
    assert_eq!(
        with(&child),
        [other_pair, query_pair],
        "a read of a child is no query of the root"
    );
    let unit = format!("{query}pub fn look(app: &crate::core::app::App) {{}}\n");
    assert_eq!(
        with(&unit),
        [other_pair, query_pair],
        "a function with no value is no query"
    );
    for item in ["pub const N: usize = 1;", "pub static N: usize = 1;"] {
        assert_eq!(
            with(&format!("{query}{item}\n")),
            [other_pair, query_pair],
            "a constant or a static closes the door: {item}"
        );
    }
    // A model that the graph cannot type in the value of a query would hide each read through it.
    for value in [
        "Option<&crate::core::a::A>",
        "(&crate::core::a::A, usize)",
        "&[crate::core::a::A]",
    ] {
        let hidden =
            format!("{query}pub fn a(app: &crate::core::app::App) -> {value} {{ todo!() }}\n");
        assert_eq!(
            with(&hidden),
            [other_pair, query_pair],
            "a query that gives {value} closes the door"
        );
    }
}

// CORE-3 (issue #188, G4 of the review of step 10): the graph names each item of `core::app::query`
// that closes the door of the seam, so that the failure of the check names it too.
#[test]
fn the_graph_names_the_query_that_closes_the_door() {
    let query = "pub fn quit(app: &crate::core::app::App) -> bool { todo!() }\n\
                 pub fn a(app: &crate::core::app::App) -> Option<&crate::core::a::A> { todo!() }\n\
                 pub const N: usize = 1;\n";
    let runtime =
        "pub fn run(app: &crate::core::app::App) -> bool { crate::core::app::query::quit(app) }\n";
    let graph = tree(&[("core::app::query", query), ("runtime", runtime)], &[]);
    assert_eq!(
        graph.closers,
        ["core::app::query::a", "core::app::query::N"]
    );
    let open = tree(
        &[(
            "core::app::query",
            &query[..query.find("pub fn a").unwrap()],
        )],
        &[],
    );
    assert!(open.closers.is_empty(), "{:?}", open.closers);
}

// CORE-3 (issue #188): the door of the queries is a door of the runtime only: a call into
// `core::app::query` from another top module still counts in `graph_cross_edges`.
#[test]
fn a_call_of_a_query_from_another_top_module_counts() {
    let query = "pub fn quit(app: &crate::core::app::App) -> bool { todo!() }\n";
    let docs =
        "pub fn d(app: &crate::core::app::App) -> bool { crate::core::app::query::quit(app) }\n";
    let graph = tree(&[("core::app::query", query), ("docs", docs)], &[]);
    let pairs = pairs_of(&graph, "graph_cross_edges");
    assert!(
        pairs.contains(&"docs::fn → core::app::query::fn (uses)".to_string()),
        "{pairs:?}"
    );
}

// COMP-2, CORE-3 (issue #188): a method call or a field read on the value of a query of the root
// reads the type of that value, as the same read through the field of `App` does: it counts in
// `graph_cross_edges` and `graph_foreign_reads`, also through a name that a `use` gives the query,
// and a model that a query gives does not become a type of the seam. A query of a plain value adds
// no read.
#[test]
fn a_read_through_a_query_of_the_root_counts() {
    let query = "pub fn quit(app: &crate::core::app::App) -> bool { todo!() }\n\
                 pub fn a(app: &crate::core::app::App) -> &crate::core::a::A { todo!() }\n";
    let read = "runtime::fn → core::a::A (reads)";
    let pairs = |runtime: &str| {
        let graph = tree(&[("core::app::query", query), ("runtime", runtime)], &[]);
        let foreign = pairs_of(&graph, "graph_foreign_reads");
        (pairs_of(&graph, "graph_cross_edges"), foreign)
    };
    let plain =
        "pub fn run(app: &crate::core::app::App) -> bool { crate::core::app::query::quit(app) }\n";
    assert_eq!(pairs(plain), (vec![], vec![]), "a plain value is no read");
    let call = "pub fn run(app: &crate::core::app::App) -> usize { crate::core::app::query::a(app).count() }\n";
    let field =
        "pub fn run(app: &crate::core::app::App) -> usize { crate::core::app::query::a(app).n }\n";
    let bound = "pub fn run(app: &crate::core::app::App) -> usize {\n\
                 let a = crate::core::app::query::a(app); a.count() }\n";
    let renamed = "use crate::core::app::query::a as b;\n\
                   pub fn run(app: &crate::core::app::App) -> usize { b(app).count() }\n";
    for runtime in [call, field, bound, renamed] {
        let (cross, foreign) = pairs(runtime);
        assert_eq!(cross, [read], "{runtime}");
        assert_eq!(foreign, [read], "{runtime}");
    }
}

// COMP-2 (issue #225): a parent that calls a method of its child named `draw`, which changes the
// child and gives a number and so is no view and no query, reads the model of the child, also
// through a parameter.
#[test]
fn a_getter_named_draw_of_a_child_is_a_read() {
    let app = APP.replace(
        "pub fn view(&self) -> crate::view::Ui { todo!() } }",
        "pub fn view(&self) -> crate::view::Ui { todo!() }\n\
         pub fn count(&mut self) -> usize { self.b.draw() } }\n\
         pub fn total(b: &mut crate::core::b::B) -> usize { b.draw() }",
    );
    let b = format!(
        "{}impl B {{ pub fn draw(&mut self) -> usize {{ 0 }} }}\n",
        part("B")
    );
    let graph = tree(&[("core::app", &app), ("core::b", &b)], &[]);
    let read = [
        "core::app::App → core::b::B (reads)",
        "core::app::fn → core::b::B (reads)",
    ];
    assert_eq!(pairs_of(&graph, "graph_core_cross_edges"), read);
    assert_eq!(pairs_of(&graph, "graph_foreign_reads"), read);
}

// COMP-2 (issue #225): a parent names freely the messages, the commands and the out-messages of
// its child and what they carry; another type of the child, also one that a message of the parent
// wraps or an enum whose name ends with `Out`, counts.
#[test]
fn a_parent_names_freely_only_the_messages_of_its_child() {
    let app = APP.replace(
        "B(crate::core::b::Msg) }",
        "B(crate::core::b::Msg), Info(crate::core::b::Info) }\n\
         pub fn go() { let _ = (crate::core::b::Data, crate::core::b::LogOut::Y); }",
    );
    let b = "pub struct B;\npub struct Data;\npub enum Info { X }\npub enum LogOut { Y }\n\
             pub enum Msg { Go, Got(Data) }\npub enum Out { Done }\n\
             impl B { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let graph = tree(&[("core::app", &app), ("core::b", b)], &[]);
    assert_eq!(
        pairs_of(&graph, "graph_core_cross_edges"),
        [
            "core::app::Msg → core::b::Info (has)",
            "core::app::fn → core::b::LogOut (uses)",
        ]
    );
}

// COMP-2, COMP-7 (issue #225): two components at the same depth that both hold the model of a
// third are no parent of it: it stays a child of the root, and each hold is an edge past the
// parent.
#[test]
fn two_holders_at_the_same_depth_are_no_parent() {
    let app = "pub struct App { b: crate::core::b::B, c: crate::core::c::C }\n\
               pub enum Msg { B(crate::core::b::Msg), C(crate::core::c::Msg) }\n\
               impl App { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let holder = |name: &str| {
        part(name).replace(
            &format!("pub struct {name};"),
            &format!("pub struct {name} {{ a: crate::core::a::A }}"),
        )
    };
    let (b, c) = (holder("B"), holder("C"));
    let graph = tree(
        &[("core::app", app), ("core::b", &b), ("core::c", &c)],
        &[("core::c::tests", OWN_TEST)],
    );
    let parents = super::tea::parents(&graph);
    assert_eq!(parents["a"], BTreeSet::from(["root".to_string()]));
    assert_eq!(
        pairs_of(&graph, "tea_edges_past_the_parent"),
        [
            "core::b::B → core::a::A (has)",
            "core::c::C → core::a::A (has)"
        ]
    );
    let text = report::markdown(&graph, &keys(&graph));
    assert!(
        text.contains("  - **a**: model `A`; messages `Msg`; out-messages `Out`; parent `root`\n"),
        "{text}"
    );
}

/// A component with its model `name`, which holds `holds`, a public field `n` and a private field
/// `m`, its queries `ready`, `n` and `m`, of the names of the fields, a method `whole` that gives
/// the model, and a method `set` that changes it.
fn queried(name: &str, holds: &str) -> String {
    part(name).replace(
        &format!("pub struct {name};"),
        &format!(
            "pub struct {name} {{ pub n: usize, m: usize{holds} }}\n\
             impl {name} {{ pub fn ready(&self) -> bool {{ true }} pub fn n(&self) -> usize {{ self.n }} \
             pub fn m(&self) -> usize {{ self.m }} \
             pub fn whole(&self) -> &{name} {{ self }} pub fn set(&mut self) -> bool {{ true }} }}"
        ),
    )
}

/// The pairs of `graph_foreign_reads` and of `graph_core_cross_edges` of a tree where the root
/// holds `a` and `b`, `a` holds `c`, and `b` holds a `Held` that a code can declare, with each
/// code of `code` added to its module, or as a new module.
pub(super) fn reads_in(code: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
    let modules = [
        ("core::app", APP.to_string()),
        ("core::a", queried("A", ", c: crate::core::c::C")),
        ("core::b", queried("B", ", held: Held")),
        ("core::c", queried("C", "")),
    ];
    let texts = modules.map(|(m, text)| {
        let added = code.iter().filter(|(n, _)| *n == m);
        (m, added.fold(text, |t, (_, c)| t + c))
    });
    let new = code
        .iter()
        .filter(|(m, _)| !texts.iter().any(|(n, _)| n == m));
    let mut changed: Vec<(&str, &str)> = texts.iter().map(|(m, t)| (*m, t.as_str())).collect();
    changed.extend(new.copied());
    let graph = tree(&changed, &[("core::c::tests", OWN_TEST)]);
    let foreign = pairs_of(&graph, "graph_foreign_reads");
    (foreign, pairs_of(&graph, "graph_core_cross_edges"))
}

/// The same with `code` added to the module `module`.
fn reads_with(module: &str, code: &str) -> (Vec<String>, Vec<String>) {
    reads_in(&[(module, code)])
}

// COMP-2, COMP-7 (decision of 2026-12-18, pattern 1 of docs/guides/elm-refactoring.md): a parent
// holds the models of its children and reads a direct child through a query of the child: a
// method of the model of the child, in the code of the child, that takes `&self` and facts and
// gives a fact (`a_query_takes_and_gives_facts`). Such a read adds no pair to
// `graph_foreign_reads` and to `graph_core_cross_edges`; a private field of the name of a query
// is no door. A read of a public field, also of the name of a query, a call that changes the
// child or gives a model, and a query of a grandchild past its child, of a sibling, of the
// parent, or of a component outside the subtree still count.
#[test]
fn a_parent_reads_its_direct_child_through_a_query() {
    let none = (vec![], vec![]);
    let query = "impl App { pub fn ready(&self) -> bool { self.b.ready() } }\n\
                 pub fn peek(b: &crate::core::b::B) -> usize { b.m() }\n";
    assert_eq!(reads_with("core::app", query), none, "the root reads b");
    let deep = "impl A { pub fn deep(&self) -> bool { self.c.ready() } }\n";
    assert_eq!(reads_with("core::a", deep), none, "a reads its child c");
    let counted = [
        (
            "core::app",
            "impl App { pub fn n(&self) -> usize { self.b.n } }\n",
            "core::app::App → core::b::B",
        ),
        (
            "core::app",
            "pub fn poke(b: &mut crate::core::b::B) -> bool { b.set() }\n",
            "core::app::fn → core::b::B",
        ),
        (
            "core::app",
            "pub fn all(b: &crate::core::b::B) -> bool { b.whole().ready() }\n",
            "core::app::fn → core::b::B",
        ),
        (
            "core::app",
            "pub fn past(c: &crate::core::c::C) -> bool { c.ready() }\n",
            "core::app::fn → core::c::C",
        ),
        (
            "core::b",
            "pub fn sibling(a: &crate::core::a::A) -> bool { a.ready() }\n",
            "core::b::fn → core::a::A",
        ),
        (
            "core::c",
            "pub fn up(a: &crate::core::a::A) -> bool { a.ready() }\n",
            "core::c::fn → core::a::A",
        ),
        (
            "core::c",
            "pub fn out(b: &crate::core::b::B) -> bool { b.ready() }\n",
            "core::c::fn → core::b::B",
        ),
        (
            "core::app",
            "impl crate::core::b::B { pub fn sneak(&self) -> bool { true } }\n\
             pub fn sneak(b: &crate::core::b::B) -> bool { b.sneak() }\n",
            "core::app::fn → core::b::B",
        ),
    ];
    for (module, code, pair) in counted {
        let (foreign, cross) = reads_with(module, code);
        assert_eq!(foreign, [format!("{pair} (reads)")], "{code}");
        assert!(
            cross.iter().any(|p| p.starts_with(pair)),
            "{code}: {cross:?}"
        );
    }
    let past = "impl App { pub fn past(&self) -> bool { self.a.c.ready() } }\n";
    let (foreign, _) = reads_with("core::app", past);
    let grandchild = "core::app::App → core::c::C (reads)".to_string();
    assert!(foreign.contains(&grandchild), "{past}: {foreign:?}");
}

/// The pairs of the root that calls the method `f` that `code` gives `b`: the pairs of
/// `graph_foreign_reads` and of `graph_core_cross_edges`. `c` has a `Part`, and `shared` an `S`
/// that holds a number, a `Bad` that holds the model of `b`, and a `Far` that holds a `Part`.
fn reads_of_f(code: &str) -> (Vec<String>, Vec<String>) {
    let root = "pub fn r(b: &crate::core::b::B) -> usize { b.f(); 0 }\n";
    let shared = "pub struct S { pub y: usize }\npub struct Bad { pub b: crate::core::b::B }\n\
                  pub struct Far { pub p: crate::core::c::Part }\n";
    reads_in(&[
        ("core::b", code),
        ("core::app", root),
        ("core::c", "pub struct Part { pub y: usize }\n"),
        ("core::shared", shared),
    ])
}

/// Fails unless the read of the root through `f` of each code counts.
fn counted(codes: &[&str]) {
    for code in codes {
        let (foreign, _) = reads_of_f(code);
        let read = ["core::app::fn → core::b::B (reads)"];
        assert_eq!(foreign, read, "no fact: {code}");
    }
}

// COMP-2, COMP-7 (decision of 2026-12-18, pattern 4 of docs/guides/elm-refactoring.md): a query
// takes facts and gives a fact. A fact is a value of std: a flag, a number, a char, a text, a
// path, an instant, a system time, a date, a time of chrono in a time zone (step 4 of
// .skills/tea-component/SKILL.md: "a time, a date"), and an option, a result, a tuple, a slice, a
// `Vec`, a set or a map of facts; or a type of the child or of `shared`, by value, that holds no
// borrow, no trait and no function, and reaches no model, no type that the model holds but an enum
// with no field (`an_enum_with_no_field_is_a_fact`), and no type of another component through its
// fields. The read of the parent through such a query is no read.
#[test]
fn a_query_takes_and_gives_facts() {
    let facts = [
        "impl B { pub fn f(&self) -> Option<&str> { None } }",
        "impl B { pub fn f(&self) -> &[String] { &[] } }",
        "impl B { pub fn f(&self) -> Result<std::path::PathBuf, String> { todo!() } }",
        "impl B { pub fn f(&self) -> (bool, usize, Option<std::time::Instant>) { todo!() } }",
        "impl B { pub fn f(&self) -> std::time::SystemTime { todo!() } }",
        "impl B { pub fn f(&self) -> chrono::NaiveDate { todo!() } }",
        "impl B { pub fn f(&self) -> Option<chrono::DateTime<chrono::Local>> { None } }",
        "impl B { pub fn f(&self) -> DateTime<Utc> { todo!() } }",
        "impl B { pub fn f(&self, at: DateTime<FixedOffset>) -> bool { true } }",
        "impl B { pub fn f(&self) -> &BTreeSet<PathBuf> { todo!() } }",
        "impl B { pub fn f(&self) -> HashMap<String, Vec<u8>> { todo!() } }",
        "impl B { pub fn f(&self) -> crate::core::shared::S { todo!() } }",
        "impl B { pub fn f(&self, p: &Path, k: &str, n: usize) -> bool { true } }",
        "impl B { pub fn f<'a>(&'a self, k: &'a str) -> Option<&'a str> { None } }",
        "impl B { pub fn f(&self) -> Vec<Mode> { todo!() } }\npub enum Mode { On, Off }",
        "impl B { pub fn f(&self) -> Row { todo!() } }\npub struct Row { pub v: Vec<Mode> }\npub enum Mode { On }",
        "pub type Pair = (bool, usize);\nimpl B { pub fn f(&self) -> Pair { todo!() } }",
    ];
    for code in facts {
        assert_eq!(reads_of_f(code), (vec![], vec![]), "a fact: {code}");
    }
}

// COMP-2, COMP-7 (decision of 2026-12-18, pattern 4): a method of the child that gives a part of
// its model is no query: a reference to a type of the child, a type that holds the model or a
// borrow, a copy of a type that the model holds (but an enum with no field), a type of another
// component (the view of a grandchild that the child forwards), a type of `shared` that holds a
// model or another component, a trait object, or a method that changes what it gets. A
// `DateTime` is a fact only over a zone of chrono: over another type, with no zone, or over a zone
// that the program declares or names by an alias, it is none. A read on the value of such a method
// reads the type of that value too (#254).
#[test]
fn a_method_that_gives_a_part_of_the_model_is_no_query() {
    counted(&[
        "impl B { pub fn f(&self) -> &Inner { todo!() } }\npub struct Inner { pub x: usize }",
        "impl B { pub fn f(&self) -> Handle<'_> { Handle(self) } }\npub struct Handle<'a>(pub &'a B);",
        "impl B { pub fn f(&self) -> Snap { todo!() } }\npub struct Snap { pub b: B }",
        "impl B { pub fn f(&self) -> Wrap { todo!() } }\npub struct Wrap { pub all: Vec<Snap> }\npub struct Snap { pub b: Box<B> }",
        "impl B { pub fn f(&self) -> View<'_> { todo!() } }\npub struct View<'a> { pub n: &'a usize }",
        "impl B { pub fn f(&self) -> &Vec<Item> { todo!() } }\npub struct Item { pub v: usize }",
        "impl B { pub fn f(&self) -> &[Item] { todo!() } }\npub struct Item { pub v: usize }",
        "impl B { pub fn f(&self) -> Held { todo!() } }\npub struct Held { pub x: usize }",
        "impl B { pub fn f(&self) -> Row { todo!() } }\npub struct Row { pub h: Held }\npub struct Held { pub x: usize }",
        "impl B { pub fn f(&self) -> Box<dyn std::any::Any> { todo!() } }",
        "impl B { pub fn f(&self) -> DateTime<Local> { todo!() } }\npub struct Local { pub b: B }",
        "impl B { pub fn f(&self) -> DateTime<String> { todo!() } }",
        "impl B { pub fn f(&self) -> DateTime<Part> { todo!() } }\npub struct Part { pub x: usize }",
        "impl B { pub fn f(&self) -> DateTime { todo!() } }",
        "pub type Local = Held;\nimpl B { pub fn f(&self) -> DateTime<Local> { todo!() } }\n\
         pub struct Held { pub x: usize }",
        "impl B { pub fn f(&self) -> impl Iterator<Item = usize> { todo!() } }",
        "impl B { pub fn f(&self) -> crate::core::c::Part { todo!() } }",
        "impl B { pub fn f(&self) -> crate::core::shared::Bad { todo!() } }",
        "impl B { pub fn f(&self) -> crate::core::shared::Far { todo!() } }",
        "impl B { pub fn f(&self, out: &mut Vec<usize>) -> bool { true } }",
    ]);
    let forward = [
        ("core::c", "pub struct Part { pub y: usize }\n"),
        (
            "core::a",
            "impl A { pub fn part(&self) -> crate::core::c::Part { todo!() } }\n",
        ),
        (
            "core::app",
            "pub fn r(a: &crate::core::a::A) -> usize { a.part().y }\n",
        ),
    ];
    // The field read on the value of the method reads the type of the grandchild (#254).
    let (foreign, _) = reads_in(&forward);
    let read = [
        "core::app::fn → core::a::A (reads)",
        "core::app::fn → core::c::Part (reads)",
    ];
    assert_eq!(foreign, read, "a type of a grandchild");
}

// COMP-2, COMP-7 (decision of 2026-12-18, pattern 4): a method that takes a callback, a trait
// object, an `impl` trait, a function pointer or a type parameter, also of its `impl` block, is no
// query: the parent reads the model in its closure, where the graph sees no type.
#[test]
fn a_method_that_takes_a_callback_is_no_query() {
    counted(&[
        "impl B { pub fn f(&self, g: &dyn Fn(&B) -> bool) -> bool { g(self) } }",
        "impl B { pub fn f(&self, g: impl Fn(&Inner) -> bool) -> bool { todo!() } }\npub struct Inner { pub x: usize }",
        "impl B { pub fn f(&self, g: fn(&B) -> usize) -> usize { g(self) } }",
        "impl B { pub fn f<F: Fn(&B) -> bool>(&self, g: F) -> bool { g(self) } }",
        "impl B { pub fn f(&self, k: &Key) -> bool { true } }\npub struct Key { pub x: usize }",
        "pub trait Check<T> { fn f(&self, g: T) -> bool; }\n\
         impl<String: Fn(&B) -> bool> Check<String> for B { fn f(&self, g: String) -> bool { g(self) } }",
    ]);
}

// COMP-2, COMP-7 (decision of 2026-12-18, pattern 4): a type that only looks like a fact is none:
// a local alias of the name of a fact of std, an alias that hides a reference, a type parameter
// of the name of a fact, a type of the child with a trait object in a field, an alias that
// another module declares, and a name that a `use … as` gives another item. A model that
// implements `Deref` has no query: a read of a field of its target would pass as one. A name of a
// query that another method of the model has, which is no query, is no query either.
#[test]
fn a_disguised_type_is_no_fact() {
    counted(&[
        "pub type Path = Box<dyn std::any::Any>;\nimpl B { pub fn f(&self) -> Path { todo!() } }",
        "pub struct Inner { pub x: usize }\npub type R = &'static Inner;\n\
         impl B { pub fn f(&self) -> R { todo!() } }",
        "impl B { pub fn f<String: Default>(&self) -> String { todo!() } }",
        "pub struct Snap { pub x: Box<dyn std::any::Any> }\nimpl B { pub fn f(&self) -> Snap { todo!() } }",
        "pub struct Call { pub g: fn() -> usize }\nimpl B { pub fn f(&self) -> Call { todo!() } }",
        "pub type Opaque = Box<dyn std::any::Any>;\nuse self::Opaque as String;\n\
         impl B { pub fn f(&self) -> String { todo!() } }",
    ]);
    let alias = [
        (
            "core::b::kinds",
            "pub type String = Box<dyn std::any::Any>;\n",
        ),
        (
            "core::b",
            "use kinds::String;\nimpl B { pub fn f(&self) -> String { todo!() } }",
        ),
        (
            "core::app",
            "pub fn r(b: &crate::core::b::B) -> usize { b.f(); 0 }\n",
        ),
    ];
    let (foreign, _) = reads_in(&alias);
    let read = ["core::app::fn → core::b::B (reads)"];
    assert_eq!(foreign, read, "an alias of another module");
    // A model that derefs to a type gives the fields of that type: no method of it is a query.
    let deref = [
        (
            "core::b",
            "pub struct Held { pub x: usize }\nimpl B { pub fn x(&self) -> usize { 0 } }\n\
             impl std::ops::Deref for B { type Target = Held; fn deref(&self) -> &Held { todo!() } }",
        ),
        (
            "core::app",
            "pub fn r(b: &crate::core::b::B) -> usize { b.x }\n",
        ),
    ];
    let (foreign, _) = reads_in(&deref);
    assert_eq!(foreign, read, "a field through `Deref`");
    // Two methods of one name: the one that gives a part of the model keeps the name from the
    // queries, as the graph does not know which of them a call names.
    let clash = [
        (
            "core::b",
            "pub struct Inner { pub x: usize }\n\
             pub trait Good { fn f(&self) -> bool; }\npub trait Bad { fn f(&self) -> &Inner; }\n\
             impl Good for B { fn f(&self) -> bool { true } }\n\
             impl Bad for B { fn f(&self) -> &Inner { todo!() } }",
        ),
        (
            "core::app",
            "use crate::core::b::Bad;\npub fn r(b: &crate::core::b::B) -> usize { b.f().x }\n",
        ),
    ];
    let (foreign, _) = reads_in(&clash);
    assert_eq!(foreign, read, "a name of a query and of a part");
    // The same name from a default method of a trait, or from a blanket impl, also keeps it out.
    let good = "pub struct Inner { pub x: usize }\npub trait Good { fn f(&self) -> bool; }\n\
                impl Good for B { fn f(&self) -> bool { true } }\n";
    let hidden = [
        "pub trait Bad { fn f(&self) -> &Inner { todo!() } }\nimpl Bad for B {}",
        "pub trait Bad { fn f(&self) -> &Inner; }\n\
         impl<T: AsRef<B>> Bad for T { fn f(&self) -> &Inner { todo!() } }",
    ];
    for code in hidden {
        let child = format!("{good}{code}");
        let root =
            "use crate::core::b::Bad;\npub fn r(b: &crate::core::b::B) -> usize { b.f().x }\n";
        let (foreign, _) = reads_in(&[("core::b", &child), ("core::app", root)]);
        assert_eq!(foreign, read, "a name of a query and of a part: {code}");
    }
}

// COMP-2, COMP-7 (decision of 2026-12-18, pattern 4): an enum whose variants carry no field is a
// fact like a flag, also when the model holds it; an enum of the model with a field is a part of
// the model.
#[test]
fn an_enum_with_no_field_is_a_fact() {
    let flag = "pub enum Held { On, Off }\nimpl B { pub fn f(&self) -> Option<Held> { None } }";
    assert_eq!(reads_of_f(flag), (vec![], vec![]), "{flag}");
    counted(&[
        "pub enum Held { On(usize), Off }\nimpl B { pub fn f(&self) -> Option<Held> { None } }",
    ]);
}
