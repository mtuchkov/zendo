//! The key `graph_decisions_outside_owner` of the app graph
//! ([ADR 0048](../../../docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md),
//! rule 2: decisions live with their data).
//!
//! - **A decision about X** is a function of `src/core` (a free function, a method or a default
//!   method of a trait, without the unit tests) whose result or whose `&mut` parameter names a
//!   message or a sink of messages: a struct or an enum of the code whose name ends with `Cmd`,
//!   `Msg`, `Out`, `Cmds` or `Commands`, also inside a `Vec`, an `Option` or a tuple (`Vec<Cmd>`,
//!   `&mut Vec<Out>`, `&mut Commands`). A function whose body builds a message of X (an expression
//!   that names it, such as `x::Msg::Go`) decides about X too, also when it hands that message to
//!   the `update` of X with no message in its signature (`fit_chat::settle_tail`).
//! - **The state of a component X** of `src/core` (`tea::owner`: the root too, never `shared`) is
//!   each model of X (a type with an `update`, `Graph::models`) and each struct of X that a struct
//!   of the state holds in a field, also through another one, where that struct owns behaviour (a
//!   method that takes `&mut self`) or keeps a private field. A message, a command, a sink, an
//!   enum and what only they hold, and a plain value record (each field visible, no `&mut self`
//!   method), are no state: a record is a fact under rule 1.
//! - **A read of the state of X** is an edge `reads` of the function into a type of the state of
//!   X: a field, or a method, a query too (`reads.rs`). A call of `update` is the delegation of a
//!   parent (COMP-7), and no read. A call of a forward is no read either: a decision whose whole
//!   result is the message or the sink, or that gives nothing and takes a sink; a method that
//!   gives a flag or a tuple beside the message is read as a query.
//!
//! An item is a pair of a decision about X and a component X other than the component of the
//! decision (`app_graph::component`, `shared` too) whose state it reads. A function that reads X
//! and gives no message, such as a view or a query, is no decision. Limits: the key counts a
//! function that gives a message and reads X, whether or not the message depends on the read; a
//! read moved into a helper of the root that gives no message, such as a query that a decision
//! calls, hides it; and the graph sees only the reads that it can type (#251, #254).

use std::collections::{BTreeMap, BTreeSet};
use std::iter::successors;

use super::decision_parts::Function;
use super::edges::EdgeKind;
use super::nodes::Kind;
use super::tea::owner;
use super::{Graph, Item, component, top};

/// The ends of the names of a message and of a sink of messages.
const MESSAGES: [&str; 5] = ["Cmd", "Msg", "Out", "Cmds", "Commands"];

/// True for a message or a sink of messages: a struct or an enum whose name ends with `Cmd`, `Msg`,
/// `Out`, `Cmds` or `Commands`.
fn message(graph: &Graph, node: usize) -> bool {
    let node = &graph.nodes[node];
    let typed = matches!(node.kind, Kind::Struct | Kind::Enum);
    typed && MESSAGES.iter().any(|end| node.name.ends_with(end))
}

/// True for a decision: a function that gives a message or a sink of messages.
fn decides(graph: &Graph, function: &Function) -> bool {
    function.gives.iter().any(|&n| message(graph, n))
}

/// True for a forward: a decision whose whole result is the message or the sink, or that gives
/// nothing and takes a sink as `&mut`; a flag or a tuple beside the message makes it no forward.
fn forwards(graph: &Graph, function: &Function) -> bool {
    let whole = !function.whole.is_empty() && function.whole.iter().all(|&n| message(graph, n));
    whole || (function.unit && decides(graph, function))
}

/// True when `function` builds a message of the component `x`, such as `x::Msg::Go`.
fn builds(graph: &Graph, function: &Function, x: &str) -> bool {
    let of_x = |n: &usize| message(graph, *n) && owner(&graph.nodes[*n].module) == Some(x);
    function.builds.iter().any(of_x)
}

/// The state of the components: their models, and each struct of the same component that a struct
/// of the state holds in a field, also through another one, where that struct owns behaviour (a
/// method that takes `&mut self`) or keeps a field (`closed`, `public_fields.rs`). A message, a
/// sink, an enum and what only they hold, and a plain value record, are no state.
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
                && owner(&a.module) == owner(&b.module)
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
fn path(graph: &Graph, function: &Function) -> String {
    let node = &graph.nodes[function.from];
    let base = if node.kind == Kind::Free {
        function.module.join("::")
    } else {
        node.id()
    };
    format!("{base}::{}", function.name)
}

/// The items of `graph_decisions_outside_owner`: each decision and component X other than its
/// own whose state it reads, with the members that it reads; a call of a method that is itself a
/// decision is a forward to it, and no read.
pub fn outside_owner(graph: &Graph) -> Vec<Item> {
    let state = &graph.state;
    let forward: BTreeSet<(usize, &str)> = graph
        .functions
        .iter()
        .filter(|f| forwards(graph, f))
        .map(|f| (f.from, f.name.as_str()))
        .collect();
    let functions = graph.functions.iter().filter(|f| top(&f.module) == "core");
    let reads = functions.flat_map(|f| {
        let here = component(&f.module);
        let decides = decides(graph, f);
        let read = f.reads.iter().filter(|(to, via)| {
            state.contains(to) && via != "update" && !forward.contains(&(*to, via.as_str()))
        });
        let foreign = read.filter_map(move |(to, via)| {
            let node = &graph.nodes[*to];
            let x = owner(&node.module).filter(|x| Some(*x) != here)?;
            if !decides && !builds(graph, f, x) {
                return None;
            }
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
