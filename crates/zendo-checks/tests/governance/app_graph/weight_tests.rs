//! Tests of the weight of a pair of the app graph (issue #307, ADR 0047): each level of the
//! strength and of the distance on small sources, and the order of the items of a key in the
//! report.

use super::weight::Weights;
use super::{Graph, fixture, keys, report};

/// A component with its model `name` that holds `holds`, its messages, its `update`, and a type
/// `P` of plain data, which no model holds: a pair into `P` makes no parent.
fn part(name: &str, holds: &str) -> String {
    format!(
        "pub struct {name} {{ {holds} }}\npub enum Msg {{ Go }}\n\
         impl {name} {{ pub fn update(&mut self, m: Msg) {{}} }}\npub struct P {{ pub n: usize }}\n"
    )
}

/// The tree: the root holds `a` and `b`, `a` holds `c`; `code` is added to the module `at`.
fn tree(at: &str, code: &str) -> Graph {
    let texts = [
        (
            "core::app",
            part("App", "a: crate::core::a::A, b: crate::core::b::B"),
        ),
        ("core::a", part("A", "c: crate::core::c::C")),
        ("core::b", part("B", "")),
        ("core::c", part("C", "")),
        (
            "core::shared",
            "pub struct S { pub n: usize }\n".to_string(),
        ),
        ("text", "pub struct Line { pub n: usize }\n".to_string()),
        ("runtime", "pub struct Cmd;\n".to_string()),
    ];
    let texts: Vec<(&str, String)> = texts
        .into_iter()
        .map(|(m, t)| (m, if m == at { format!("{t}{code}") } else { t }))
        .collect();
    let files: Vec<(&str, &str)> = texts.iter().map(|(m, t)| (*m, t.as_str())).collect();
    fixture(&files)
}

/// The strength and the distance of the pair `what` of `graph`.
fn pair(graph: &Graph, what: &str) -> (usize, usize) {
    let found = Weights::of(graph).pair(what);
    found.unwrap_or_else(|| panic!("no pair {what}"))
}

// Issue #307: the strength of a pair is 1 for a delegation of a parent to its child, 2 for `has`,
// `uses` and `implements`, and 3 for `reads`, the strongest edge of the pair.
#[test]
fn each_level_of_the_strength() {
    let graph = tree("core::app", "");
    assert_eq!(
        pair(&graph, "core::app::App → core::a::A").0,
        1,
        "a delegation"
    );
    let code = "pub struct H { s: crate::core::shared::S }\n\
                pub fn u(l: crate::text::Line) {}\n\
                pub trait T {}\nimpl T for crate::core::shared::S {}\n\
                pub fn r(s: &crate::core::shared::S) -> usize { s.n }\n";
    let graph = tree("core::b", code);
    assert_eq!(pair(&graph, "core::b::H → core::shared::S").0, 2, "has");
    assert_eq!(pair(&graph, "core::b::fn → text::Line").0, 2, "uses");
    assert_eq!(
        pair(&graph, "core::shared::S → core::b::T").0,
        2,
        "implements"
    );
    assert_eq!(
        pair(&graph, "core::b::fn → core::shared::S").0,
        3,
        "reads, also used"
    );
}

// Issue #307: the distance of a pair is 1 between a parent and its child or into `shared`, 2
// between two children of one parent, 3 between two other components, 4 between two top modules,
// 5 from the core into a module that does IO, and 0 inside one group.
#[test]
fn each_level_of_the_distance() {
    let code = "pub struct X { s: crate::core::shared::S, a: crate::core::a::P, \
                b: crate::core::b::P, l: crate::text::Line, m: crate::runtime::Cmd }\n";
    let graph = tree("core::c", code);
    assert_eq!(
        pair(&graph, "core::a::A → core::c::C").1,
        1,
        "parent into child"
    );
    assert_eq!(
        pair(&graph, "core::c::X → core::a::P").1,
        1,
        "child into parent"
    );
    assert_eq!(
        pair(&graph, "core::c::X → core::shared::S").1,
        1,
        "into shared"
    );
    assert_eq!(
        pair(&graph, "core::c::X → core::b::P").1,
        3,
        "two other components"
    );
    assert_eq!(
        pair(&graph, "core::c::X → text::Line").1,
        4,
        "two top modules"
    );
    assert_eq!(
        pair(&graph, "core::c::X → runtime::Cmd").1,
        5,
        "the core into IO"
    );
    let graph = tree("core::b", "pub struct Y { a: crate::core::a::P }\n");
    assert_eq!(
        pair(&graph, "core::b::Y → core::a::P").1,
        2,
        "two children of the root"
    );
    let graph = tree("core::c", "pub struct Z { c: crate::core::c::C }\n");
    assert_eq!(
        pair(&graph, "core::c::Z → core::c::C").1,
        0,
        "inside one component"
    );
    let graph = tree("text", "pub struct Z { l: Line }\n");
    assert_eq!(
        pair(&graph, "text::Z → text::Line").1,
        0,
        "inside one top module"
    );
}

// Issue #307: the report lists the pairs of each key by their weight, the largest first, each
// with its weight; an item that is no pair keeps its place after them.
#[test]
fn the_report_lists_the_pairs_of_a_key_by_their_weight() {
    let code = "pub struct X { p: crate::core::b::P }\n\
                pub fn r(p: &crate::core::b::P) -> usize { p.n }\n";
    let graph = tree("core::c", code);
    let text = report::markdown(&graph, &keys(&graph));
    let at = text.find("### `graph_core_cross_edges`").expect("the key");
    let section = &text[at..];
    let read = section.find("- `core::c::fn → core::b::P` (reads, uses), weight 9");
    let held = section.find("- `core::c::X → core::b::P` (has), weight 6");
    assert!(read.is_some() && held.is_some(), "{section}");
    assert!(read < held, "the largest first: {section}");
}

// Issue #307: the items that the report lists are read back without their weight, so that a new
// weight is no new item of a key.
#[test]
fn the_listed_items_have_no_weight() {
    let text = "## Items of the keys\n\n### `k`\n\n- `a::A → b::B` (has, reads), weight 9\n\
                - `core/b` (no model)\n";
    let listed = report::listed(text);
    let items: Vec<&String> = listed["k"].iter().collect();
    assert_eq!(items, ["a::A → b::B (has, reads)", "core/b (no model)"]);
}
