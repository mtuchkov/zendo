//! The tests of the key `graph_public_model_fields` (ADR 0048, rule 1) on small fixtures: the
//! root `App` with the components `a` and `b` of `tea_tests.rs`.

use super::tea_tests::tree;
use super::{Graph, Item, keys};

/// The lines of the items of `graph_public_model_fields`.
fn items(graph: &Graph) -> Vec<String> {
    let found = keys(graph)
        .into_iter()
        .find(|(k, _)| *k == "graph_public_model_fields");
    found.map_or_else(Vec::new, |(_, items)| {
        items.iter().map(Item::line).collect()
    })
}

/// A component `b` whose model has a field of each visibility, beside a struct that is no model.
const OPEN: &str = "pub struct B { pub open: u8, pub(crate) half: u8, pub(super) up: u8, \
                    pub(in crate::core) inner: u8, pub(self) mine: u8, pub(in crate::core::b) own: u8, shut: u8 }\n\
                    pub struct Seen { pub x: u8 }\n\
                    pub enum Msg { Go }\npub enum Out { Done }\n\
                    impl B { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";

// ADR 0048, rule 1: each field of a model of the core that its module does not keep counts; a
// private field, a field `pub(self)` or `pub(in <its module>)`, and a public field of a struct that
// is no model do not.
#[test]
fn a_public_field_of_a_model_counts() {
    let graph = tree(&[("core::b", OPEN)], &[]);
    assert_eq!(
        items(&graph),
        [
            "src/core/b.rs:1  core::b::B.open (pub)",
            "src/core/b.rs:1  core::b::B.half (pub(crate))",
            "src/core/b.rs:1  core::b::B.up (pub(super))",
            "src/core/b.rs:1  core::b::B.inner (pub(in crate::core))",
        ]
    );
}

// ADR 0048, rule 1: a model with private fields, read through its `pub fn`s, has no item; nor has
// a model outside `src/core`.
#[test]
fn a_model_with_private_fields_or_outside_the_core_has_no_item() {
    let b = OPEN
        .replace("pub open", "open")
        .replace("pub(crate) half", "half");
    let b = b
        .replace("pub(super) up", "up")
        .replace("pub(in crate::core) inner", "inner");
    let docs = "pub struct Docs { pub open: u8 }\nimpl Docs { pub fn update(&mut self) {} }\n";
    let graph = tree(&[("core::b", &b), ("docs", docs)], &[]);
    assert_eq!(items(&graph), Vec::<String>::new());
}

// ADR 0048, rule 1 (round 1 of the review): a public field of a type that the model holds, also
// through another one, in its own component counts as a field of the model; a type of another
// component that the model holds is that component's.
#[test]
fn a_public_field_of_the_state_that_a_model_holds_counts() {
    let b = "pub struct B { part: Part, a: crate::core::a::Seen }\npub struct Part { pub on: bool, deep: Deep }\n\
             pub struct Deep { pub(super) n: u8 }\npub struct Loose { pub x: u8 }\n\
             pub enum Msg { Go }\npub enum Out { Done }\n\
             impl B { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let a = "pub struct A;\npub struct Seen { pub y: u8 }\npub enum Msg { Go }\npub enum Out { Done }\n\
             impl A { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let graph = tree(&[("core::b", b), ("core::a", a)], &[]);
    assert_eq!(
        items(&graph),
        [
            "src/core/b.rs:2  core::b::Part.on (pub)",
            "src/core/b.rs:3  core::b::Deep.n (pub(super))",
        ]
    );
}
