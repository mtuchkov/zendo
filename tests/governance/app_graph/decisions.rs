//! The key `graph_decisions_outside_owner` of the app graph
//! ([ADR 0048](../../../docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md),
//! rule 2: decisions live with their data).
//!
//! - **A decision about X** is a function of `src/core` (a free function, a method or a default
//!   method of a trait, without the unit tests) whose result or whose `&mut` parameter names a
//!   message or a sink of messages: a struct or an enum of a component, or an enum of `shared`,
//!   whose name ends with `Cmd`, `Msg`, `Out`, `Cmds` or `Commands`, also inside a `Vec`, an
//!   `Option` or a tuple (`Vec<Cmd>`, `&mut Vec<Out>`, `&mut Commands`), or an enum that wraps one
//!   in a variant (a result `Round::Asked(Out)` of the module). A function whose body builds a
//!   message of any component (an expression that names it, such as `y::Msg::Go`) decides too, also
//!   when it hands that message to an `update` with no message in its signature
//!   (`fit_chat::settle_tail`, `conflict::backup_failed`).
//! - **The state of a component X** of `src/core` (`tea::owner`: the root too, never `shared`) is
//!   each model of X (a type with an `update`, `Graph::models`) and each struct of X or of `shared`
//!   that a struct of the state holds in a field, also through another one, where it owns behaviour
//!   (a method that takes `&mut self`) or keeps a private field. A message, a command, a sink, an
//!   enum and what only they hold, and a plain value record (each field visible, no `&mut self`
//!   method), are no state: a record is a fact under rule 1.
//! - **A read of the state of X** is an edge `reads` of the function into a type of the state of
//!   X: a field, or a method, a query too (`reads.rs`). A call of `update` is the delegation of a
//!   parent (COMP-7), and no read. A call of a forward is no read either: a decision whose whole
//!   result is the message or the sink, or that gives nothing and takes a sink; a method that
//!   gives a flag, a tuple or a result enum beside the message is read as a query.
//!
//! An item is a pair of a decision and a component X other than the component of the decision
//! (`app_graph::component`, `shared` too) whose state it reads. A function that reads X and gives
//! no message, such as a view or a query, is no decision. A struct of `shared` in the state is
//! state of no component here: a read of it names no X. Limits: the key counts a function that
//! gives a message and reads X, whether or not the message depends on the read (a message sent on
//! each call before the read counts too); a read moved into a helper of the root that gives no
//! message, such as a query that a decision calls, hides it; and the graph sees only the reads that
//! it can type (#251, #254).

use std::collections::{BTreeMap, BTreeSet};
use std::iter::successors;

use super::decision_parts::Function;
use super::edges::EdgeKind;
use super::nodes::Kind;
use super::tea::owner;
use super::{Graph, Item, component, top};

/// The ends of the names of a message and of a sink of messages.
const MESSAGES: [&str; 5] = ["Cmd", "Msg", "Out", "Cmds", "Commands"];

/// True for a message or a sink of messages: a type whose name ends with `Cmd`, `Msg`, `Out`,
/// `Cmds` or `Commands`, a struct or an enum of a component, or an enum of `shared`
/// (`shared::agent::Cmd`). A struct of `shared` is a record, as a post of the board named `Msg`.
fn message(graph: &Graph, node: usize) -> bool {
    let node = &graph.nodes[node];
    let named = MESSAGES.iter().any(|end| node.name.ends_with(end));
    let typed = matches!(node.kind, Kind::Struct | Kind::Enum);
    let of_component = owner(&node.module).is_some() && typed;
    let shared_enum = component(&node.module) == Some("shared") && node.kind == Kind::Enum;
    named && (of_component || shared_enum)
}

/// The enums that wrap a message in a variant, such as a result `Round::Asked(Out)` of a module.
fn wrappers(graph: &Graph) -> BTreeSet<usize> {
    let wrap = graph.edges.keys().filter(|e| {
        let enumed = graph.nodes[e.from].kind == Kind::Enum;
        e.kind == EdgeKind::Has && enumed && message(graph, e.to)
    });
    wrap.map(|e| e.from).collect()
}

/// True for a node that gives a message: a message, a sink, or an enum that wraps one.
type Gives<'a> = dyn Fn(usize) -> bool + 'a;

/// True for a function whose result or `&mut` parameter gives a message.
fn decides(function: &Function, gives: &Gives) -> bool {
    function.gives.iter().any(|&n| gives(n))
}

/// True for a forward: a decision whose whole result is the message or the sink, or that gives
/// nothing and takes a sink as `&mut`. A flag, a tuple or a result enum beside the message makes it
/// no forward, so `gives` is the plain test of a message here.
fn forwards(function: &Function, gives: &Gives) -> bool {
    let whole = !function.whole.is_empty() && function.whole.iter().all(|&n| gives(n));
    whole || (function.unit && decides(function, gives))
}

/// The state of the components: their models, and each struct of the same component or of
/// `shared` that a struct of the state holds in a field, also through another one, where that
/// struct owns behaviour (a method that takes `&mut self`) or keeps a field (`closed`,
/// `public_fields.rs`). A message, a sink, an enum and what only they hold, and a plain value
/// record, are no state.
pub fn state(graph: &Graph, closed: &BTreeSet<usize>) -> BTreeSet<usize> {
    let behaves: BTreeSet<usize> = graph
        .functions
        .iter()
        .filter(|f| f.mutates)
        .map(|f| f.from)
        .collect();
    let held = |n: usize| {
        let node = &graph.nodes[n];
        node.kind == Kind::Struct
            && !message(graph, n)
            && (behaves.contains(&n) || closed.contains(&n))
    };
    let models = graph.models.iter().copied();
    let start: BTreeSet<usize> = models
        .filter(|&m| owner(&graph.nodes[m].module).is_some())
        .collect();
    let more = |known: &BTreeSet<usize>| -> BTreeSet<usize> {
        let inner = graph.edges.keys().filter(|e| {
            let (a, b) = (&graph.nodes[e.from], &graph.nodes[e.to]);
            e.kind == EdgeKind::Has
                && known.contains(&e.from)
                && a.kind == Kind::Struct
                && held(e.to)
                && (owner(&a.module) == owner(&b.module) || component(&b.module) == Some("shared"))
        });
        known.iter().copied().chain(inner.map(|e| e.to)).collect()
    };
    let rounds = successors(Some(start), |known| {
        let next = more(known);
        (next.len() > known.len()).then_some(next)
    });
    rounds.last().unwrap_or_default()
}

/// The path of a function: `core::a::A::go` for a method, `core::a::go` for a free function.
pub fn path(graph: &Graph, function: &Function) -> String {
    let node = &graph.nodes[function.from];
    let base = if node.kind == Kind::Free {
        function.module.join("::")
    } else {
        node.id()
    };
    format!("{base}::{}", function.name)
}

/// The decisions of `src/core`: each function whose result or `&mut` parameter gives a message, a
/// sink or an enum that wraps one, or whose body builds one (see the module).
pub fn decisions(graph: &Graph) -> Vec<&Function> {
    let wraps = wrappers(graph);
    let gives = |n: usize| message(graph, n) || wraps.contains(&n);
    let decision = |f: &&Function| {
        let builds = f.builds.iter().any(|&n| gives(n));
        top(&f.module) == "core" && (decides(f, &gives) || builds)
    };
    graph.functions.iter().filter(decision).collect()
}

/// The items of `graph_decisions_outside_owner`: each decision and component X other than its
/// own whose state it reads, with the members that it reads; a call of a method that is itself a
/// decision is a forward to it, and no read.
pub fn outside_owner(graph: &Graph) -> Vec<Item> {
    let state = &graph.state;
    let forward: BTreeSet<(usize, &str)> = graph
        .functions
        .iter()
        .filter(|f| forwards(f, &|n| message(graph, n)))
        .map(|f| (f.from, f.name.as_str()))
        .collect();
    let reads = decisions(graph).into_iter().flat_map(|f| {
        let here = component(&f.module);
        let read = f.reads.iter().filter(|(to, via)| {
            state.contains(to) && via != "update" && !forward.contains(&(*to, via.as_str()))
        });
        let foreign = read.filter_map(move |(to, via)| {
            let node = &graph.nodes[*to];
            let x = owner(&node.module).filter(|x| Some(*x) != here)?;
            Some((
                (path(graph, f), x.to_string()),
                (f.at.clone(), format!("{}.{via}", node.name)),
            ))
        });
        foreign.collect::<Vec<_>>()
    });
    let mut found: BTreeMap<(String, String), (String, BTreeSet<String>)> = BTreeMap::new();
    reads.for_each(|(pair, (at, member))| {
        let entry = found.entry(pair).or_insert_with(|| (at, BTreeSet::new()));
        entry.1.insert(member);
    });
    let item = |((function, x), (at, members)): ((String, String), (String, BTreeSet<String>))| {
        Item {
            at,
            what: format!("{function} → core/{x}"),
            detail: members.into_iter().collect::<Vec<_>>().join(", "),
            fix: format!(
                "move the decision into `core/{x}`: a function of `core/{x}` gives the message, and the caller calls it (ADR 0048, rule 2)"
            ),
        }
    };
    found.into_iter().map(item).collect()
}
