//! The tests of the delegation interface of a child (issue #254, the comment on `side::Screen`):
//! the types that a view or a query of a child takes as a parameter are part of it, as the
//! payloads of its `Msg`, `Cmd` and `Out` are, where the parameter is a fact (`facts.rs`).

use super::tea_tests::{APP, pairs_of, tree};

/// The model `name` of a component that holds `holds`, with its messages, its out-messages, its
/// `update` and a view with no parameter.
fn model(name: &str, holds: &str) -> String {
    format!(
        "pub struct {name} {{ {holds} }}\npub enum Msg {{ Go }}\npub enum Out {{ Done }}\n\
         impl {name} {{ pub fn update(&mut self, m: Msg) {{}} \
         pub fn view(&self) -> crate::view::Ui {{ todo!() }} }}\n"
    )
}

/// A component `c`, the child of `a`. Its view takes a `Screen`, which holds a `Row`, a `Lens`
/// that holds a borrow, a `Wrap` that holds a part of the model, and a `Far` behind a reference;
/// its query `rows` takes a `Cell`. Its method `put`, which changes it, takes an `Input`; its view
/// `draw` of the unit tests takes a `Mode`; its method `view` of the trait `Show`, which is no
/// view, takes an `Odd`; and its method `view` of the trait `Count`, which is no view and has the
/// signature of a query, takes a `Pin`: each of the four is plain data of `c`. A second model `C2`
/// holds a `Held`, which the query `peek` gives for a `Peg` and the query `hq` takes.
const CHILD: &str = "pub struct C { kept: Kept }\n\
                     pub struct Kept { pub n: usize }\n\
                     pub enum Msg { Go }\n\
                     pub enum Out { Done }\n\
                     pub struct Screen { pub rows: usize, pub row: Row }\n\
                     pub struct Row { pub n: u16 }\n\
                     pub struct Cell { pub x: u16 }\n\
                     pub struct Lens<'a> { pub s: &'a str }\n\
                     pub struct Wrap { pub k: Kept }\n\
                     pub struct Far { pub n: u16 }\n\
                     pub struct Input { pub n: u16 }\n\
                     pub struct Mode { pub n: u16 }\n\
                     pub struct Odd { pub n: u16 }\n\
                     pub struct Pin { pub n: u16 }\n\
                     pub struct Peg { pub n: u16 }\n\
                     pub struct Held { pub n: u16 }\n\
                     pub struct C2 { held: Held }\n\
                     impl C2 { pub fn update(&mut self, m: Msg) {} }\n\
                     pub trait Show { fn view(&self, o: Odd); }\n\
                     pub trait Count { fn view(&self, p: Pin) -> usize; }\n\
                     impl C { pub fn update(&mut self, m: Msg) {}\n\
                     pub fn view(&self, s: Screen, l: Lens<'_>, w: Wrap, f: &Far) \
                     -> crate::view::Ui { todo!() }\n\
                     pub fn rows(&self, at: Cell) -> usize { 0 }\n\
                     pub fn peek(&self, p: Peg) -> Held { todo!() }\n\
                     pub fn hq(&self, h: Held) -> usize { 0 }\n\
                     pub fn put(&mut self, i: Input) {}\n\
                     #[cfg(test)] pub fn draw(&self, m: Mode) -> crate::view::Ui { todo!() } }\n\
                     impl Show for C { fn view(&self, o: Odd) {} }\n\
                     impl Count for C { fn view(&self, p: Pin) -> usize { 0 } }\n";

/// The pairs of `graph_core_cross_edges` and of `graph_foreign_reads` of the tree where the root
/// holds `a` and `b`, and `a` holds `c`, with `code` added to `module`.
fn pairs(module: &str, code: &str) -> (Vec<String>, Vec<String>) {
    let (a, b) = (model("A", "c: crate::core::c::C"), model("B", ""));
    let texts = [
        ("core::app", APP),
        ("core::a", a.as_str()),
        ("core::b", b.as_str()),
        ("core::c", CHILD),
    ];
    let texts = texts.map(|(m, t)| {
        let added = if m == module { code } else { "" };
        (m, format!("{t}{added}"))
    });
    let mut changed: Vec<(&str, &str)> = texts.iter().map(|(m, t)| (*m, t.as_str())).collect();
    if !texts.iter().any(|(m, _)| *m == module) {
        changed.push((module, code));
    }
    let graph = tree(&changed, &[]);
    let cross = pairs_of(&graph, "graph_core_cross_edges");
    (cross, pairs_of(&graph, "graph_foreign_reads"))
}

/// The code of a function `g` of `a` that builds `value` and passes it to `call` of its `c`.
fn passes(call: &str, value: &str) -> String {
    format!("impl A {{ pub fn g(&self) -> usize {{ let v = {value}; self.c.{call}; 0 }} }}\n")
}

/// A `Screen` that holds a `Row`.
const SCREEN: &str = "crate::core::c::Screen { rows: 1, row: crate::core::c::Row { n: 2 } }";

// COMP-2, COMP-3, COMP-7 (issue #254, decision of 2026-12-18, skill step 4): the types that a
// view or a query of a child takes as a parameter are part of its delegation interface, as the
// payloads of its `Msg`, `Cmd` and `Out` are, where the parameter is a fact: a value of the child
// or of `shared` with no borrow, no trait and no function, that reaches no model and no type that
// a model of the child holds but an enum with no field. The direct parent that builds such a
// value and passes it to the view (`Screen` with its `Row`) or to the query (`Cell`) adds no pair
// to `graph_core_cross_edges` and no read to `graph_foreign_reads`, also for a query that gives a
// type that another model of the child holds (`peek` gives `Held` of `C2` for a `Peg`).
#[test]
fn a_parent_builds_the_plain_parameters_of_the_view_and_the_query_of_its_child_freely() {
    let codes = [
        passes("view(v, todo!(), todo!(), todo!())", SCREEN),
        passes("rows(v)", "crate::core::c::Cell { x: 3 }"),
        passes("peek(v)", "crate::core::c::Peg { n: 3 }"),
        "pub fn g() -> crate::core::c::Screen { todo!() }\n".to_string(),
        "pub struct Holds { s: crate::core::c::Screen }\n".to_string(),
    ];
    for code in codes {
        assert_eq!(pairs("core::a", &code), (vec![], vec![]), "{code}");
    }
}

// COMP-2, COMP-7 (issue #254, decision of 2026-12-18): the parameter types of a view or a query
// of a child are free only for its direct parent and only where they are plain values. A
// grandparent, a sibling or the runtime that names them counts; so does the parent that names a
// parameter type that holds a borrow (`Lens`), a part of the model (`Wrap` that holds `Kept`), or
// that the view takes only behind a reference (`Far`), and a plain parameter type of a method that
// is no view and no query: a method that changes the child (`Input`), a view of the unit tests
// (`Mode`), and a method of a trait with the name of the view that is no view itself, also where
// its signature is that of a query (`Odd`, `Pin`). A parameter of a query that another model of
// the child holds (`hq` takes `Held` of `C2`) counts too.
#[test]
fn a_parameter_type_of_a_view_counts_past_the_parent_and_when_it_is_no_plain_value() {
    let others = [
        ("core::app", "core::app::fn → core::c::Screen (uses)"),
        ("core::b", "core::b::fn → core::c::Screen (uses)"),
    ];
    for (module, pair) in others {
        let code = "pub fn g() -> crate::core::c::Screen { todo!() }\n";
        let (cross, _) = pairs(module, code);
        assert!(cross.contains(&pair.to_string()), "{module}: {cross:?}");
    }
    let runtime = "pub fn g() -> crate::core::c::Cell { todo!() }\n";
    let graph_cross = {
        let (a, b) = (model("A", "c: crate::core::c::C"), model("B", ""));
        let changed = [
            ("core::a", a.as_str()),
            ("core::b", b.as_str()),
            ("core::c", CHILD),
            ("runtime", runtime),
        ];
        pairs_of(&tree(&changed, &[]), "graph_cross_edges")
    };
    assert!(
        graph_cross.contains(&"runtime::fn → core::c::Cell (uses)".to_string()),
        "{graph_cross:?}"
    );
    let plain_not = [
        ("Lens", "crate::core::c::Lens { s: \"x\" }"),
        (
            "Wrap",
            "crate::core::c::Wrap { k: crate::core::c::Kept { n: 1 } }",
        ),
        ("Far", "crate::core::c::Far { n: 1 }"),
        ("Input", "crate::core::c::Input { n: 1 }"),
        ("Odd", "crate::core::c::Odd { n: 1 }"),
        ("Pin", "crate::core::c::Pin { n: 1 }"),
        ("Held", "crate::core::c::Held { n: 1 }"),
        ("Mode", "crate::core::c::Mode { n: 1 }"),
    ];
    for (name, value) in plain_not {
        let code = passes("view(todo!(), todo!(), todo!(), todo!())", value);
        let (cross, _) = pairs("core::a", &code);
        let pair = format!("core::a::A → core::c::{name} (uses)");
        assert!(cross.contains(&pair), "{name}: {cross:?}");
    }
}
