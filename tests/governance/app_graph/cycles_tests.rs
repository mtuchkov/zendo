//! Tests of the cycles of the app graph (issue #307, ADR 0047): the sets of groups that reach each
//! other, and the fewest pairs whose removal leaves no cycle, on small sources.

use super::cycles::{BOUND, Between, Cycles, components, fewest, tops};
use super::{Graph, fixture, keys, report, report_cycles};

/// The names of `sets`, each set joined with `, `.
fn sets(cycles: &Cycles) -> Vec<String> {
    cycles.sets.iter().map(|set| set.join(", ")).collect()
}

/// The arcs of the cut, each as `x → y`.
fn cut(cycles: &Cycles) -> Vec<String> {
    let arcs = cycles.cut.iter().map(|(x, y)| format!("{x} → {y}"));
    arcs.collect()
}

/// The items of the key `name`, each as `A → B`.
fn items(graph: &Graph, name: &str) -> Vec<String> {
    let found = keys(graph).into_iter().find(|(key, _)| *key == name);
    let items = found.map(|(_, items)| items).unwrap_or_default();
    items.into_iter().map(|item| item.what).collect()
}

// Issue #307: two top modules that name each other are one cycle, and its fewest cut is the pairs
// of one of them into the other.
#[test]
fn two_groups_that_name_each_other_are_a_cycle() {
    let graph = fixture(&[
        ("a", "pub struct A { b: crate::b::B }\n"),
        ("b", "pub struct B { a: Option<crate::a::A> }\n"),
    ]);
    let cycles = tops(&graph).unwrap();
    assert_eq!(sets(&cycles), ["a, b"]);
    assert_eq!(cut(&cycles), ["b → a"], "a tie keeps the first order");
    assert_eq!(items(&graph, "graph_top_cycle_cut"), ["b::B → a::A"]);
}

// Issue #307: three components of the core in a ring are one cycle; a component outside the ring
// that one of them names is in no cycle.
#[test]
fn three_groups_in_a_ring_are_a_cycle() {
    let graph = fixture(&[
        ("core::a", "pub struct A { b: crate::core::b::B }\n"),
        ("core::b", "pub struct B { c: crate::core::c::C }\n"),
        (
            "core::c",
            "pub struct C { a: Box<crate::core::a::A>, d: crate::core::d::D }\n",
        ),
        ("core::d", "pub struct D;\n"),
    ]);
    let cycles = components(&graph).unwrap();
    assert_eq!(sets(&cycles), ["a, b, c"]);
    assert_eq!(
        cycles.cut.len(),
        1,
        "one pair breaks a ring: {:?}",
        cut(&cycles)
    );
    assert_eq!(items(&graph, "graph_component_cycle_cut").len(), 1);
}

// Issue #307: a chain of groups has no cycle and no cut.
#[test]
fn a_chain_has_no_cycle() {
    let graph = fixture(&[
        ("a", "pub struct A { b: crate::b::B }\n"),
        ("b", "pub struct B { c: crate::c::C }\n"),
        ("c", "pub struct C;\n"),
    ]);
    let cycles = tops(&graph).unwrap();
    assert!(cycles.sets.is_empty(), "{:?}", sets(&cycles));
    assert!(cycles.cut.is_empty());
    assert!(items(&graph, "graph_top_cycle_cut").is_empty());
}

// Issue #307: the fewest cut of a cycle with one weak edge removes the weak edge: one pair of `c`
// into `a`, not the two pairs of `a` into `b` or of `b` into `c`.
#[test]
fn the_fewest_cut_removes_the_weak_edge() {
    let graph = fixture(&[
        (
            "core::a",
            "pub struct A { x: crate::core::b::X, y: crate::core::b::Y }\n",
        ),
        (
            "core::b",
            "pub struct X { c: crate::core::c::C }\npub struct Y { c: crate::core::c::C }\n",
        ),
        ("core::c", "pub struct C { a: Vec<crate::core::a::A> }\n"),
    ]);
    let cycles = components(&graph).unwrap();
    assert_eq!(cut(&cycles), ["c → a"]);
    assert_eq!(
        items(&graph, "graph_component_cycle_cut"),
        ["core::c::C → core::a::A"]
    );
}

// Issue #307: the top modules set the pairs of the core into a module that does IO aside
// (`graph_core_to_io` counts them); the components count every pair.
#[test]
fn the_top_modules_set_the_pairs_of_the_core_into_io_aside() {
    let graph = fixture(&[
        ("core::app", "pub struct App { c: crate::runtime::Cmd }\n"),
        ("runtime", "pub struct Cmd { a: crate::core::app::App }\n"),
    ]);
    assert!(tops(&graph).unwrap().sets.is_empty());
    let graph = fixture(&[
        ("core::app", "pub struct App { c: crate::text::Line }\n"),
        ("text", "pub struct Line { a: crate::core::app::App }\n"),
    ]);
    assert_eq!(sets(&tops(&graph).unwrap()), ["core, text"]);
}

// Issue #307: the search of the fewest cut is exact up to the bound, and a cycle of more groups
// fails with a message that names its size and the bound.
#[test]
fn a_cycle_above_the_bound_fails_with_a_clear_message() {
    let n = BOUND + 1;
    let texts: Vec<(String, String)> = (0..n)
        .map(|i| {
            let next = (i + 1) % n;
            let text = format!("pub struct S{i} {{ x: crate::m{next}::S{next} }}\n");
            (format!("m{i}"), text)
        })
        .collect();
    let files: Vec<(&str, &str)> = texts
        .iter()
        .map(|(m, t)| (m.as_str(), t.as_str()))
        .collect();
    let graph = fixture(&files);
    let error = tops(&graph).err().unwrap_or_default();
    assert!(
        error.contains(&format!("{n} groups")) && error.contains(&format!("bound of {BOUND}")),
        "{error}"
    );
}

/// The pairs of groups of `arcs`, each `(x, y, n)` with `n` distinct pairs of nodes.
fn between_of(arcs: &[(&str, &str, usize)]) -> Between {
    let arc = |&(x, y, n): &(&str, &str, usize)| {
        let pairs = (0..n).map(|i| (i, i + 1000));
        ((x.to_string(), y.to_string()), pairs.collect())
    };
    arcs.iter().map(arc).collect()
}

// Issue #307: on two cycles of two that share `a`, the cut takes the cheaper arc of each: 3 pairs.
#[test]
fn the_fewest_cut_breaks_each_cycle() {
    let between = between_of(&[("a", "b", 2), ("b", "a", 3), ("a", "c", 4), ("c", "a", 1)]);
    let set = ["a", "b", "c"].map(String::from);
    let cut = fewest(&set, &between).unwrap();
    assert_eq!(
        cut,
        [("a".to_string(), "b".to_string()), ("c".into(), "a".into())]
    );
}

// Issue #307: the search is exact where the cheapest arc of each cycle is no fewest cut. Three
// cycles `u → v → pᵢ → u` share the arc `u → v` (3 pairs): a cut of the cheapest arc of each
// cycle, each `v → pᵢ` (2 pairs), removes 6 pairs, and the fewest cut removes `u → v` alone.
#[test]
fn the_fewest_cut_is_exact_where_the_cheapest_arcs_are_not() {
    let mut arcs = vec![("u", "v", 3)];
    for p in ["p1", "p2", "p3"] {
        arcs.extend([("v", p, 2), (p, "u", 5)]);
    }
    let between = between_of(&arcs);
    let set = ["p1", "p2", "p3", "u", "v"].map(String::from);
    let cut = fewest(&set, &between).unwrap();
    assert_eq!(cut, [("u".to_string(), "v".to_string())]);
}

// Issue #307: the report lists the cycles of both graphs with the pairs of one fewest cut, and
// the items of the key of the cut.
#[test]
fn the_report_lists_the_cycles_and_the_fewest_cut() {
    let graph = fixture(&[
        (
            "core::a",
            "pub struct A { b: crate::core::b::B, c: crate::core::b::C }\n",
        ),
        (
            "core::b",
            "pub struct B { a: crate::core::a::A }\npub struct C;\n",
        ),
    ]);
    let text = report::markdown(&graph, &keys(&graph));
    let want = "\n## Cycles\n\n";
    let at = text
        .find(want)
        .unwrap_or_else(|| panic!("{want} in {text}"));
    let section = &text[at..];
    for line in [
        "### Components of `src/core`\n\n- 2 groups, 3 pairs inside: `a`, `b`\n",
        "\nOne fewest cut (`graph_component_cycle_cut`); its pairs of nodes: 1.\n\n",
        "| `b` → `a` | 1 |\n",
        "### Top modules of `src/`, without the pairs of `graph_core_to_io`\n\nNo cycle.\n",
        "### `graph_component_cycle_cut`\n\n- `core::b::B → core::a::A` (has), weight 4\n",
    ] {
        assert!(section.contains(line), "{line} in {section}");
    }
}

// ADR 0047: the test of the graph compares the section `Cycles` of the report with the code; the
// section ends where "Items of the keys" starts.
#[test]
fn the_section_of_the_cycles_is_read_back_from_the_report() {
    let graph = fixture(&[
        ("a", "pub struct A { b: crate::b::B }\n"),
        ("b", "pub struct B { a: Option<crate::a::A> }\n"),
    ]);
    let text = report::markdown(&graph, &keys(&graph));
    let section = report_cycles::section(&graph);
    assert_eq!(report_cycles::section_of(&text), Some(section.as_str()));
    assert_eq!(report_cycles::section_of("# No cycles\n"), None);
}
