//! The tests of the key `graph_decisions_outside_owner` (ADR 0048, rule 2) on small fixtures: the
//! root `App` with the components `a` and `b` of `tea_tests.rs`, where `b` has a query `ready`, a
//! public field `open` and a part `Part` that its model holds.

use super::tea_tests::tree;
use super::{Graph, Item, keys};

/// The lines of the items of `graph_decisions_outside_owner`.
fn items(graph: &Graph) -> Vec<String> {
    let found = keys(graph)
        .into_iter()
        .find(|(k, _)| *k == "graph_decisions_outside_owner");
    found.map_or_else(Vec::new, |(_, items)| {
        items.iter().map(Item::line).collect()
    })
}

/// The component `b`: its model holds a part with a private field, which is state, and both have
/// a query; `b` decides from its own state in `next`.
const B: &str = "pub struct B { pub open: bool, part: Part }\npub struct Part { pub on: bool, n: u8 }\n\
                 pub enum Msg { Go }\npub enum Out { Done }\n\
                 impl Part { pub fn on(&self) -> bool { self.on } }\n\
                 impl B {\n\
                 pub fn update(&mut self, m: Msg) {}\n\
                 pub fn view(&self) -> crate::view::Ui { todo!() }\n\
                 pub fn ready(&self) -> bool { self.open }\n\
                 pub fn part(&self) -> &Part { &self.part }\n\
                 pub fn next(&self) -> Vec<Out> { if self.ready() { vec![Out::Done] } else { vec![] } } }\n";

/// The root with `methods` in the block of `App`, a command, and `free` after it.
fn app(methods: &str, free: &str) -> String {
    format!(
        "pub struct App {{ a: crate::core::a::A, b: crate::core::b::B }}\n\
         pub enum Msg {{ A(crate::core::a::Msg), B(crate::core::b::Msg) }}\n\
         pub enum Cmd {{ Go }}\n\
         impl App {{ pub fn update(&mut self, m: Msg) {{}} pub fn view(&self) -> crate::view::Ui {{ todo!() }}\n\
         {methods} }}\n{free}"
    )
}

// ADR 0048, rule 2: a function outside `b` that gives a command, a message or an out-message and
// reads the state of `b` counts: through a query, through a public field, through a part that the
// model of `b` holds, and through a parameter, also with a `&mut` vector of commands.
#[test]
fn a_decision_outside_its_owner_counts_also_through_a_query() {
    let methods = "pub fn go(&self) -> Vec<Cmd> { if self.b.ready() { vec![Cmd::Go] } else { vec![] } }\n\
                   pub fn push(&self, cmds: &mut Vec<Cmd>) { if self.b.open { cmds.push(Cmd::Go) } }\n\
                   pub fn deep(&self) -> Option<Msg> { self.b.part().on().then(|| todo!()) }\n";
    let a = "pub struct A;\npub enum Msg { Go }\npub enum Out { Done }\n\
             impl A { pub fn update(&mut self, m: Msg) {} pub fn view(&self) -> crate::view::Ui { todo!() } }\n\
             pub fn pick(b: &crate::core::b::B) -> Out { if b.ready() { Out::Done } else { Out::Done } }\n";
    let graph = tree(
        &[
            ("core::app", &app(methods, "")),
            ("core::a", a),
            ("core::b", B),
        ],
        &[],
    );
    assert_eq!(
        items(&graph),
        [
            "src/core/a.rs:5  core::a::pick → core/b (B.ready)",
            "src/core/app.rs:7  core::app::App::deep → core/b (B.part, Part.on)",
            "src/core/app.rs:5  core::app::App::go → core/b (B.ready)",
            "src/core/app.rs:6  core::app::App::push → core/b (B.open)",
        ]
    );
}

// ADR 0048, rules 1 and 2: a read for the view, a read through a `pub fn` that gives no message,
// the call of the `update` of a child, and a decision of `b` from its own state do not count.
#[test]
fn a_read_for_the_view_or_through_a_pub_fn_is_no_decision() {
    let methods = "pub fn title(&self) -> crate::view::Ui { if self.b.ready() { todo!() } else { todo!() } }\n\
                   pub fn size(&self) -> usize { usize::from(self.b.part().on()) }\n\
                   pub fn route(&mut self, m: crate::core::b::Msg) -> Vec<Cmd> { self.b.update(m); vec![] }\n";
    let graph = tree(&[("core::app", &app(methods, "")), ("core::b", B)], &[]);
    assert_eq!(items(&graph), Vec::<String>::new());
}

// ADR 0048, rule 2 (round 1 of the review): a function that only forwards to the decision of `b`,
// a method of `b` that gives a message, reads nothing of the state of `b` and is no item, as the
// forwarders `Docs::*_in` of `core::docs` to `Writer`; a function that reads more of `b` beside the
// forward still counts, with the reads that are no forward.
#[test]
fn a_forward_to_the_decision_of_the_owner_is_no_decision() {
    let methods = "pub fn fwd(&self) -> Vec<crate::core::b::Out> { self.b.next() }\n\
                   pub fn mixed(&self) -> Vec<crate::core::b::Out> { if self.b.ready() { self.b.next() } else { vec![] } }\n";
    let graph = tree(&[("core::app", &app(methods, "")), ("core::b", B)], &[]);
    assert_eq!(
        items(&graph),
        ["src/core/app.rs:6  core::app::App::mixed → core/b (B.ready)"]
    );
}

// ADR 0048, rule 2 (round 1 of the review): a function that pushes commands or messages into a
// sink that it takes as `&mut` decides too: a type whose name ends with `Commands` or `Cmds`, or a
// `Vec` of messages, as `code_search::open_query` pushes into `&mut Commands`.
#[test]
fn a_decision_through_a_sink_of_commands_counts() {
    let free = "pub struct Commands { all: Vec<Cmd> }\npub struct Cmds;\n\
                pub fn open(app: &App, cmds: &mut Commands) { if app.b.ready() {} }\n\
                pub fn short(app: &App, cmds: &mut Cmds) { if app.b.open {} }\n\
                pub fn many(app: &App, out: &mut Vec<Msg>) { if app.b.ready() {} }\n\
                pub fn count(app: &App, n: &mut usize) { if app.b.ready() {} }\n";
    let graph = tree(&[("core::app", &app("", free)), ("core::b", B)], &[]);
    assert_eq!(
        items(&graph),
        [
            "src/core/app.rs:10  core::app::many → core/b (B.ready)",
            "src/core/app.rs:8  core::app::open → core/b (B.ready)",
            "src/core/app.rs:9  core::app::short → core/b (B.open)",
        ]
    );
}

// ADR 0048, rule 2 (rounds 2 and 3 of the review): a function that builds a message from the state
// of `b` and gives it to an `update`, directly or through a helper of the root, decides too, with
// no message in its signature (`fit_chat::settle_tail`): a message of `b`, and a message of another
// component (`conflict::backup_failed`, `CodeNav::hover`).
#[test]
fn a_message_of_the_owner_built_from_its_state_and_sent_is_a_decision() {
    let methods = "pub fn settle(&mut self) { let on = self.b.ready(); self.b.update(crate::core::b::Msg::Go); }\n\
                   pub fn other(&mut self) { if self.b.ready() { self.a.update(crate::core::a::Msg::Go) } }\n";
    let free = "fn send(app: &mut App, m: crate::core::b::Msg) { app.b.update(m) }\n\
                pub fn tail(app: &mut App) { if app.b.open { send(app, crate::core::b::Msg::Go) } }\n";
    let graph = tree(&[("core::app", &app(methods, free)), ("core::b", B)], &[]);
    assert_eq!(
        items(&graph),
        [
            "src/core/app.rs:6  core::app::App::other → core/b (B.ready)",
            "src/core/app.rs:5  core::app::App::settle → core/b (B.ready)",
            "src/core/app.rs:9  core::app::tail → core/b (B.open)",
        ]
    );
}

// ADR 0048, rule 2 (rounds 2 and 4 of the review): a method of `b` is a forward only when its
// whole result is the message (or unit, with a `&mut` sink): a method that gives a flag or a tuple
// beside the message, or a result enum that wraps it beside other data, is read like a query.
#[test]
fn a_forward_gives_only_the_message() {
    let b = B.replace(
        "pub fn next(&self)",
        "pub fn pair(&self) -> (bool, Vec<Out>) { todo!() }\n\
         pub fn flag(&self, out: &mut Vec<Out>) -> bool { todo!() }\n\
         pub fn push(&self, out: &mut Vec<Out>) {}\n\
         pub fn r(&self) -> R { todo!() }\n\
         pub fn next(&self)",
    ) + "pub enum R { Done(bool), Asked(Out) }\n";
    let methods = "pub fn p(&self) -> Vec<Cmd> { if self.b.pair().0 { vec![] } else { vec![] } }\n\
                   pub fn f(&self) -> Vec<Cmd> { let mut o = vec![]; if self.b.flag(&mut o) {} vec![] }\n\
                   pub fn q(&self, out: &mut Vec<crate::core::b::Out>) { self.b.push(out) }\n\
                   pub fn w(&self) -> Vec<Cmd> { let _ = self.b.r(); vec![] }\n";
    let graph = tree(&[("core::app", &app(methods, "")), ("core::b", &b)], &[]);
    assert_eq!(
        items(&graph),
        [
            "src/core/app.rs:6  core::app::App::f → core/b (B.flag)",
            "src/core/app.rs:5  core::app::App::p → core/b (B.pair)",
            "src/core/app.rs:8  core::app::App::w → core/b (B.r)",
        ]
    );
}

// ADR 0048, rule 2 (round 3 of the review): a result enum of the module that wraps a message
// (`ChatView::round` gives `Round::Asked(Out)`) gives that message.
#[test]
fn a_message_wrapped_in_a_result_enum_is_a_decision() {
    let methods =
        "pub fn round(&self) -> Round { if self.b.ready() { Round::Done } else { Round::Done } }\n";
    let free = "pub enum Round { Asked(crate::core::b::Out), Done }\n";
    let graph = tree(&[("core::app", &app(methods, free)), ("core::b", B)], &[]);
    assert_eq!(
        items(&graph),
        ["src/core/app.rs:5  core::app::App::round → core/b (B.ready)"]
    );
}

// ADR 0048, rule 2 (round 4 of the review): a message is a type of a component; a record of
// `shared` whose name ends with `Msg` (a post of the board) is none, and an enum that wraps it is
// no result that gives a message.
#[test]
fn a_record_of_shared_named_like_a_message_is_no_message() {
    let methods = "pub fn ev(&self) -> crate::core::shared::Event { if self.b.ready() { todo!() } else { todo!() } }\n\
                   pub fn post(&self) -> crate::core::shared::Msg { if self.b.open { todo!() } else { todo!() } }\n";
    let shared = "pub struct Msg { pub text: String }\npub enum Event { Posted(Msg) }\n";
    let graph = tree(
        &[
            ("core::app", &app(methods, "")),
            ("core::b", B),
            ("core::shared", shared),
        ],
        &[],
    );
    assert_eq!(items(&graph), Vec::<String>::new());
}

// ADR 0048, rule 2 (round 5 of the review): an enum of `shared` named as a command, a message or
// an out-message (`shared::agent::Cmd`) is a message, unlike a record struct of `shared`.
#[test]
fn a_command_enum_of_shared_is_a_message() {
    let methods = "pub fn c(&self) -> crate::core::shared::Cmd { if self.b.ready() { todo!() } else { todo!() } }\n";
    let shared = "pub enum Cmd { Go }\n";
    let graph = tree(
        &[
            ("core::app", &app(methods, "")),
            ("core::b", B),
            ("core::shared", shared),
        ],
        &[],
    );
    assert_eq!(
        items(&graph),
        ["src/core/app.rs:5  core::app::App::c → core/b (B.ready)"]
    );
}
