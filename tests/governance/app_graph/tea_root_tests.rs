//! The tests of the key `tea_edges_through_the_root` (issue #301) on small fixtures: a root `App`
//! that holds the children `a` and `b`, where `a` holds `c`; each test gives the root one route.

use super::keys;
use super::tea_tests::{APP, tree};

/// The key of the tests.
const KEY: &str = "tea_edges_through_the_root";

/// A component with its model `name`, which holds `holds`: its messages, its out-messages, its
/// `update`, a query `size`, a method `put` that changes it, and its view.
fn part(name: &str, holds: &str) -> String {
    format!(
        "pub struct {name} {{ {holds} }}\npub enum Msg {{ Go }}\npub enum Out {{ Done, Asked }}\n\
         impl {name} {{ pub fn update(&mut self, m: Msg) -> Vec<Out> {{ Vec::new() }} \
         pub fn size(&self) -> usize {{ 0 }} pub fn put(&mut self) {{}} \
         pub fn view(&self) -> crate::view::Ui {{ todo!() }} }}\n"
    )
}

/// The items of the key, each `file:line what`, where the root adds `route` to its module.
fn routed(route: &str) -> Vec<String> {
    let app = format!("{APP}{route}");
    let (a, b, c) = (
        part("A", "c: crate::core::c::C"),
        part("B", ""),
        part("C", ""),
    );
    let changed = [
        ("core::app", app.as_str()),
        ("core::a", a.as_str()),
        ("core::b", b.as_str()),
        ("core::c", c.as_str()),
    ];
    let graph = tree(&changed, &[]);
    let found = keys(&graph).into_iter().find(|(key, _)| *key == KEY);
    let items = found.map(|(_, items)| items).unwrap_or_default();
    items
        .iter()
        .map(|item| format!("{} {}", item.at, item.what))
        .collect()
}

/// The line of the arm in each route: `APP` has three lines, then `fn route` and `match`.
const ARM: &str = "src/core/app.rs:6";

/// The one item `a → b` at the arm.
fn a_to_b() -> Vec<String> {
    vec![format!("{ARM} core/a → core/b")]
}

// COMP-8 (issue #301): an arm on an out-message of `a` that gives a message to `b`, or calls the
// `update` of `b`, is an edge through the root from `a` to `b`, at the line of the arm.
#[test]
fn an_arm_on_an_out_message_that_messages_a_sibling_is_an_edge() {
    let message = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
                   crate::core::a::Out::Done => { let _ = crate::core::b::Msg::Go; }\n\
                   _ => {} } }\n";
    assert_eq!(routed(message), a_to_b());
    let update = "use crate::core::a::Out as AOut;\npub fn route(app: &mut App) {\n\
                  for out in app.a.update(crate::core::a::Msg::Go) { match out {\n\
                  AOut::Done => { app.b.update(crate::core::b::Msg::Go); }\n\
                  AOut::Asked => {} } } }\n";
    assert_eq!(
        routed(update),
        vec!["src/core/app.rs:7 core/a → core/b".to_string()]
    );
}

// COMP-8 (issue #301): an arm that calls a helper of the root, which calls a method of the root,
// which messages `b`, is an edge through the root: the helpers count transitively.
#[test]
fn a_chain_of_helpers_of_the_root_carries_the_edge() {
    let chain = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
                 crate::core::a::Out::Done => tell(app),\n_ => {} } }\n\
                 fn tell(app: &mut App) { app.more(); }\n\
                 impl App { fn more(&mut self) { last(self); } }\n\
                 fn last(app: &mut App) { app.b.put(); }\n";
    assert_eq!(routed(chain), a_to_b());
}

// COMP-8 (issue #301): an out-message of `c`, a child of `a`, counts for `a`, and a message to `c`
// counts for `a` too: an arm on the out-message of `c` that messages `c` is no edge.
#[test]
fn a_grandchild_counts_for_its_child_of_the_root() {
    let to_b = "pub fn route(app: &mut App, out: crate::core::c::Out) {\nmatch out {\n\
                crate::core::c::Out::Done => { let _ = crate::core::b::Msg::Go; }\n\
                _ => {} } }\n";
    assert_eq!(routed(to_b), a_to_b());
    let to_c = "pub fn route(app: &mut App, out: crate::core::c::Out) {\nmatch out {\n\
                crate::core::c::Out::Done => { let _ = crate::core::c::Msg::Go; }\n\
                _ => {} } }\n";
    assert_eq!(routed(to_c), Vec::<String>::new());
}

// COMP-8 (issue #301): a read of `b` through a query (`&self`) is no edge; a method of `b` that
// takes `&mut self` changes `b` and is one.
#[test]
fn a_query_of_a_sibling_is_no_edge_and_a_change_is_one() {
    let read = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
                crate::core::a::Out::Done => { let _ = app.b.size(); }\n_ => {} } }\n";
    assert_eq!(routed(read), Vec::<String>::new());
    let change = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
                  crate::core::a::Out::Done => app.b.put(),\n_ => {} } }\n";
    assert_eq!(routed(change), a_to_b());
}

// COMP-8 (issue #301): where the value of a helper that calls the `update` of `a` decides whether
// the root messages `b` (`fonts_msg` in `modes.rs`), the edge goes from `a` to `b`, at the line of
// the `if`.
#[test]
fn the_value_of_an_update_that_decides_a_message_is_an_edge() {
    let decide = "fn feed(app: &mut App) -> bool { app.a.update(crate::core::a::Msg::Go); true }\n\
                  pub fn route(app: &mut App) {\nif !feed(app) {\n\
                  app.b.update(crate::core::b::Msg::Go); } }\n";
    assert_eq!(
        routed(decide),
        vec!["src/core/app.rs:6 core/a → core/b".to_string()]
    );
}

// COMP-8 (issue #301): an arm on an out-message of `a` that only messages `a`, and an `if` on a
// query, are no edge.
#[test]
fn an_arm_that_touches_only_its_own_child_is_no_edge() {
    let own = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
               crate::core::a::Out::Done => { app.a.update(crate::core::a::Msg::Go); }\n\
               crate::core::a::Out::Asked => app.a.put() } }\n";
    assert_eq!(routed(own), Vec::<String>::new());
    let query = "pub fn route(app: &mut App) {\nif app.a.size() > 0 { app.b.put(); } }\n";
    assert_eq!(routed(query), Vec::<String>::new());
}

// COMP-8 (issue #301): an `if let` on an out-message of `a` is an arm, and so are the statements
// after a `let … else` on one.
#[test]
fn an_if_let_and_a_let_else_on_an_out_message_are_arms() {
    let if_let = "pub fn route(app: &mut App, out: crate::core::a::Out) {\n\
                  if let crate::core::a::Out::Done = out {\napp.b.put(); } }\n";
    assert_eq!(
        routed(if_let),
        vec!["src/core/app.rs:5 core/a → core/b".to_string()]
    );
    let let_else = "pub fn route(app: &mut App, out: crate::core::a::Out) {\n\
                    let crate::core::a::Out::Done = out else { return };\napp.b.put(); }\n";
    assert_eq!(
        routed(let_else),
        vec!["src/core/app.rs:5 core/a → core/b".to_string()]
    );
}
