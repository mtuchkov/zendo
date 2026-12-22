//! The tests of the key `tea_edges_through_the_root` (issue #301) on small fixtures: a root `App`
//! that holds the children `a`, `b` and `d`, where `a` holds `c`; each test gives the root one
//! route, and the tests of the rules that cut the count break when their rule goes.

use super::keys;
use super::tea_tests::tree;

/// The key of the tests.
const KEY: &str = "tea_edges_through_the_root";

/// The root, in three lines: it holds `a`, `b` and `d`, and its message wraps theirs.
const APP: &str = "pub struct App { a: crate::core::a::A, b: crate::core::b::B, d: crate::core::d::D }\n\
                   pub enum Msg { A(crate::core::a::Msg), B(crate::core::b::Msg), Key }\n\
                   impl App { pub fn update(&mut self, m: Msg) {} \
                   pub fn view(&self) -> crate::view::Ui { todo!() } }\n";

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
pub(super) fn routed(route: &str) -> Vec<String> {
    routed_with(route, &[])
}

/// The items of the key where the root adds `route` to its module, with the modules of `other` in
/// place of the components of the same module or beside them.
fn routed_with(route: &str, other: &[(&str, &str)]) -> Vec<String> {
    let app = format!("{APP}{route}");
    let (a, b, c, d) = (
        part("A", "c: crate::core::c::C"),
        part("B", ""),
        part("C", ""),
        part("D", ""),
    );
    let base = [
        ("core::app", app.as_str()),
        ("core::a", a.as_str()),
        ("core::b", b.as_str()),
        ("core::c", c.as_str()),
        ("core::d", d.as_str()),
    ];
    let kept = base
        .iter()
        .filter(|(m, _)| !other.iter().any(|(o, _)| o == m));
    let changed: Vec<(&str, &str)> = kept.chain(other).copied().collect();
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
pub(super) fn a_to_b() -> Vec<String> {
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
// the root messages `b` (`theme_key` in `input.rs`), the edge goes from `a` to `b`, at the line of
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
    // The helper may reach the `update` through another helper (`theme_key` → `look_msg` in
    // `modes.rs`); the `update` in an arm on an out-message of another child is no part of it.
    let deeper = "fn feed(app: &mut App) -> bool { more(app) }\n\
                  pub fn route(app: &mut App) {\nif !feed(app) {\napp.b.put(); } }\n\
                  fn more(app: &mut App) -> bool { app.a.update(crate::core::a::Msg::Go); \
                  match o { crate::core::d::Out::Done => { app.d.update(crate::core::d::Msg::Go); } _ => {} } true }\n";
    assert_eq!(
        routed(deeper),
        vec!["src/core/app.rs:6 core/a → core/b".to_string()]
    );
    // An `update` that gives nothing decides nothing: a helper that also flashes the status line
    // gives a value of its own.
    let d = "pub struct D;\npub enum Msg { Go }\n\
             impl D { pub fn update(&mut self, m: Msg) {} \
             pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let unit = "fn feed(app: &mut App) -> bool { app.d.update(crate::core::d::Msg::Go); true }\n\
                pub fn route(app: &mut App) {\nif !feed(app) {\napp.b.put(); } }\n";
    assert_eq!(routed_with(unit, &[("core::d", d)]), Vec::<String>::new());
    // The value of the `update` reaches the condition only through helpers that give a value: a
    // helper that gives nothing drops it on the way.
    let dropped = "fn feed(app: &mut App) -> bool { write(app); true }\n\
                   pub fn route(app: &mut App) {\nif !feed(app) {\napp.b.put(); } }\n\
                   fn write(app: &mut App) { app.a.update(crate::core::a::Msg::Go); }\n";
    assert_eq!(routed(dropped), Vec::<String>::new());
    // The same where the condition calls the helper that gives nothing itself.
    let direct = "fn write(app: &mut App) { app.a.update(crate::core::a::Msg::Go); }\n\
                  pub fn route(app: &mut App, go: bool) {\nif (write(app), go).1 {\n\
                  app.b.put(); } }\n";
    assert_eq!(routed(direct), Vec::<String>::new());
}

// COMP-8 (issue #301): an `if let`, a let-chain and a `while` decide by the value of an `update`
// as a `match` and a plain `if` do.
#[test]
fn an_if_let_and_a_while_on_the_value_of_an_update_are_routes() {
    let if_let = "pub fn route(app: &mut App) {\n\
                  if let Some(_) = app.a.update(crate::core::a::Msg::Go).pop() {\napp.b.put(); } }\n";
    let chain = "pub fn route(app: &mut App, go: bool) {\n\
                 if go && let Some(_) = app.a.update(crate::core::a::Msg::Go).pop() {\n\
                 app.b.put(); } }\n";
    let plain_while = "pub fn route(app: &mut App) {\n\
                       while app.a.update(crate::core::a::Msg::Go).is_empty() {\napp.b.put(); } }\n";
    for route in [if_let, chain, plain_while] {
        let expected = vec!["src/core/app.rs:5 core/a → core/b".to_string()];
        assert_eq!(routed(route), expected, "{route}");
    }
}

// COMP-8 (issue #301): the parts of a let-chain after a `let` on an out-message run only when the
// pattern matches, as a guard of a `match` arm does: they belong to the arm.
#[test]
fn the_parts_of_a_let_chain_after_the_let_belong_to_the_arm() {
    let route = "fn put_ok(app: &mut App) -> bool { app.b.put(); true }\n\
                 pub fn route(app: &mut App, out: crate::core::a::Out) {\n\
                 if let crate::core::a::Out::Done = out && put_ok(app) {} }\n";
    assert_eq!(
        routed(route),
        vec!["src/core/app.rs:6 core/a → core/b".to_string()]
    );
    // The value of a second `let` runs only after the first pattern matched: it is arm code too.
    let second = "fn put_some(app: &mut App) -> Option<u8> { app.b.put(); None }\n\
                  pub fn route(app: &mut App, out: crate::core::a::Out) {\n\
                  if let crate::core::a::Out::Done = out && let Some(_) = put_some(app) {} }\n";
    assert_eq!(
        routed(second),
        vec!["src/core/app.rs:6 core/a → core/b".to_string()]
    );
}

// COMP-8 (issue #301): each part of a let-chain is decided by the parts before it, never by itself:
// a guard that calls the `update` of `a` and changes `b` is no route from `a` to `b`, and a guard
// after a `let` on the value of the `update` of `a` that changes `b` is one.
#[test]
fn a_part_of_a_let_chain_is_decided_by_the_parts_before_it() {
    let route = "fn both(app: &mut App) -> bool { app.a.update(crate::core::a::Msg::Go); \
                 app.b.put(); true }\n\
                 pub fn route(app: &mut App, x: Option<u8>) {\n\
                 if let Some(_) = x && both(app) {} }\n";
    assert_eq!(routed(route), Vec::<String>::new());
    // A part is decided by the update values of the parts before it, as a nested `if` and a
    // `match` guard are: the value of `a` in the first `let` decides a guard or a later `let`.
    let decided = ["put_ok(app)", "let Some(_) = put_some(app)"];
    for part in decided {
        let route = format!(
            "fn put_ok(app: &mut App) -> bool {{ app.b.put(); true }}\n\
             fn put_some(app: &mut App) -> Option<u8> {{ app.b.put(); None }}\n\
             pub fn route(app: &mut App) {{\n\
             if let Some(_) = app.a.update(crate::core::a::Msg::Go).pop() && {part} {{}} }}\n"
        );
        let expected = vec!["src/core/app.rs:7 core/a → core/b".to_string()];
        assert_eq!(routed(&route), expected, "{part}");
    }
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

// COMP-8 (issue #301): an `if let` on an out-message of `a` is an arm, also in a chain of `&&`,
// and so are the body of a `while let` and the statements after a `let … else` on one.
#[test]
fn let_patterns_on_an_out_message_are_arms() {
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
    let chain = "pub fn route(app: &mut App, out: crate::core::a::Out, go: bool) {\n\
                 if go && let crate::core::a::Out::Done = out {\napp.b.put(); } }\n";
    assert_eq!(
        routed(chain),
        vec!["src/core/app.rs:5 core/a → core/b".to_string()]
    );
    let while_let = "pub fn route(app: &mut App, mut outs: Vec<crate::core::a::Out>) {\n\
                     while let Some(crate::core::a::Out::Done) = outs.pop() {\napp.b.put(); } }\n";
    assert_eq!(
        routed(while_let),
        vec!["src/core/app.rs:5 core/a → core/b".to_string()]
    );
}

// COMP-8 (issue #301): a `match` on the value of a helper that calls the `update` of `a` is a route
// from `a` into its arms, as an `if` on that value is.
#[test]
fn a_match_on_the_value_of_an_update_is_a_route() {
    let decide = "fn feed(app: &mut App) -> bool { app.a.update(crate::core::a::Msg::Go); true }\n\
                  pub fn route(app: &mut App) {\nmatch feed(app) {\n\
                  true => app.b.put(),\nfalse => {} } }\n";
    assert_eq!(
        routed(decide),
        vec!["src/core/app.rs:6 core/a → core/b".to_string()]
    );
}

// COMP-8 (issue #301): the out-message of a child is the enum that its `update` gives, whatever its
// name: an arm on `Step`, which the `update` of `b` gives, is a route from `b`.
#[test]
fn the_out_message_of_a_child_is_what_its_update_gives() {
    let b = "pub struct B;\npub enum Msg { Go }\npub enum Step { Act, Wait }\n\
             impl B { pub fn update(&mut self, m: Msg) -> Option<Step> { None } \
             pub fn view(&self) -> crate::view::Ui { todo!() } }\n";
    let route = "pub fn route(app: &mut App, s: crate::core::b::Step) {\nmatch s {\n\
                 crate::core::b::Step::Act => app.d.put(),\n_ => {} } }\n";
    assert_eq!(
        routed_with(route, &[("core::b", b)]),
        vec![format!("{ARM} core/b → core/d")]
    );
}

// COMP-8 (issue #301): a helper that takes the `Msg` of the root counts with all that it does but
// its arms on the variants of that `Msg`: the root routes such a message by its content, so the
// arm that gives the message of `b` to `b` is no route of `a`, and the change of `d` before the
// `match` is one.
#[test]
fn the_arms_on_the_message_of_the_root_are_not_followed() {
    let route = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
                 crate::core::a::Out::Done => dispatch(app, Msg::Key),\n_ => {} } }\n\
                 fn dispatch(app: &mut App, m: Msg) {\napp.d.put();\nmatch m {\n\
                 Msg::B(x) => { app.b.update(x); }\n_ => {} } }\n";
    assert_eq!(routed(route), vec![format!("{ARM} core/a → core/d")]);
}

// COMP-8 (issue #301): what an arm on the out-message of `b` does counts for `b` only, also in a
// helper that an arm of `a` calls: `a` reaches `b`, and `b` reaches `d`, but `a` does not reach `d`.
#[test]
fn an_arm_on_another_child_counts_for_that_child_only() {
    let route = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
                 crate::core::a::Out::Done => tell(app),\n_ => {} } }\n\
                 fn tell(app: &mut App) {\nfor out in app.b.update(crate::core::b::Msg::Go) {\n\
                 match out {\ncrate::core::b::Out::Done => app.d.put(),\n_ => {} } } }\n";
    let expected = [
        format!("{ARM} core/a → core/b"),
        "src/core/app.rs:11 core/b → core/d".to_string(),
    ];
    assert_eq!(routed(route), expected);
}

// COMP-8 (issue #301): a method of the root is followed only on `self` and on `app`: the call of
// `more` on another name is no route.
#[test]
fn a_method_of_the_root_is_followed_only_on_self_and_app() {
    let other = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
                 crate::core::a::Out::Done => { let x = &mut *app; x.more(); }\n_ => {} } }\n\
                 impl App { fn more(&mut self) { self.b.put(); } }\n";
    assert_eq!(routed(other), Vec::<String>::new());
    let on_app = other.replace("let x = &mut *app; x.more();", "app.more();");
    assert_eq!(routed(&on_app), a_to_b());
}

// COMP-8 (issue #301): a pair is listed at its first place: the least file, then the least line.
#[test]
fn a_pair_is_listed_at_its_first_place() {
    let route = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
                 crate::core::a::Out::Done => app.b.put(),\n\
                 crate::core::a::Out::Asked => app.b.put() } }\n";
    let other = "use super::App;\n\
                 pub fn more(app: &mut App, out: crate::core::a::Out) { match out {\n\
                 crate::core::a::Out::Done => app.b.put(),\n_ => {} } }\n";
    assert_eq!(routed_with(route, &[("core::app::other", other)]), a_to_b());
}

// COMP-8 (issue #301): a component that two components hold at the same depth has no parent but
// the root (`tea::parents`), so it counts as a child of the root of its own.
#[test]
fn a_component_held_by_two_at_one_depth_counts_as_a_child_of_the_root() {
    let b = part("B", "c: crate::core::c::C");
    let route = "pub fn route(app: &mut App, out: crate::core::c::Out) {\nmatch out {\n\
                 crate::core::c::Out::Done => app.d.put(),\n_ => {} } }\n";
    assert_eq!(
        routed_with(route, &[("core::b", &b)]),
        vec![format!("{ARM} core/c → core/d")]
    );
}

// COMP-8 (issue #301): a call that enters the update of the root again (`step::update` and each
// function of `core::app::step` that takes the `Msg` of the root and that `update` reaches, such as
// `update_into`) is set apart: the work that the root does after each message is no route of `a`.
// Another function of `step`, and a helper elsewhere that takes the `Msg`, count with what they do
// outside their arms on that `Msg`.
#[test]
fn a_call_that_enters_the_update_of_the_root_again_is_set_apart() {
    let step = "use super::{App, Msg};\npub fn update(app: &mut App, m: Msg) { update_into(app, m); }\n\
                pub fn update_into(app: &mut App, m: Msg) { app.d.put(); }\n\
                pub fn helper(app: &mut App, m: &Msg) { app.d.put(); }\n";
    let route = "pub fn route(app: &mut App, out: crate::core::a::Out) {\nmatch out {\n\
                 crate::core::a::Out::Done => step::update_into(app, Msg::Key),\n_ => {} } }\n\
                 pub mod step;\n";
    assert_eq!(
        routed_with(route, &[("core::app::step", step)]),
        Vec::<String>::new()
    );
    // A function of `step` that the `update` of the root does not call counts.
    let helper = route.replace(
        "step::update_into(app, Msg::Key)",
        "step::helper(app, &Msg::Key)",
    );
    assert_eq!(
        routed_with(&helper, &[("core::app::step", step)]),
        vec![format!("{ARM} core/a → core/d")]
    );
    let elsewhere = route.replace("step::update_into", "other::update_into");
    let elsewhere = elsewhere.replace("pub mod step;", "pub mod other;");
    assert_eq!(
        routed_with(&elsewhere, &[("core::app::other", step)]),
        vec![format!("{ARM} core/a → core/d")]
    );
}
