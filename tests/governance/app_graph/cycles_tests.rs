//! Tests of the cycles of the app graph (issue #307, ADR 0047): the sets of groups that reach each
//! other, and the fewest pairs whose removal leaves no cycle, on small sources.

use super::cycles::{BOUND, Between, Cycles, components, fewest, tops};
use super::{Graph, fixture, keys, report};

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

// Issue #307: the search is exact: on a cycle where no single arc is the cheapest, the cut is the
// set of arcs with the fewest pairs in total.
#[test]
fn the_fewest_cut_is_exact() {
    let mut between = Between::new();
    let mut arc = |x: &str, y: &str, n: usize| {
        let pairs = (0..n).map(|i| (i, i + 100 * x.len() + y.len()));
        between.insert((x.into(), y.into()), pairs.collect());
    };
    // a ⇄ b and a ⇄ c: two cycles of two that share `a`.
    arc("a", "b", 2);
    arc("b", "a", 3);
    arc("a", "c", 4);
    arc("c", "a", 1);
    let set = ["a", "b", "c"].map(String::from);
    let cut = fewest(&set, &between).unwrap();
    assert_eq!(
        cut,
        [("a".to_string(), "b".to_string()), ("c".into(), "a".into())]
    );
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
