//! The key `graph_decisions_outside_owner` of the app graph
//! ([ADR 0048](../../../docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md),
//! rule 2: decisions live with their data).
//!
//! - **A decision** is a function of `src/core` (a free function, a method or a default method of
//!   a trait, without the unit tests) whose result or whose `&mut` parameter names a message or a
//!   sink of messages: a struct or an enum of the code whose name ends with `Cmd`, `Msg`, `Out`,
//!   `Cmds` or `Commands`, also inside a `Vec`, an `Option` or a tuple (`Vec<Cmd>`,
//!   `&mut Vec<Out>`, `&mut Commands`).
//! - **The state of a component X** of `src/core` (`tea::owner`: the root too, never `shared`) is
//!   each model of X (a type with an `update`, `Graph::models`) and each type of X that such a type
//!   holds in a field, also through another one (the edges `has` inside X).
//! - **A read of the state of X** is an edge `reads` of the function into a type of the state of
//!   X: a field, or a method, a query too (`reads.rs`). A call of `update` is the delegation of a
//!   parent (COMP-7), and no read. A call of a method that is itself a decision is a forward to
//!   the decision of its owner, and no read either: the fix of an item calls such a method.
//!
//! An item is a pair of a decision and a component X other than the component of the decision
//! (`app_graph::component`, `shared` too) whose state it reads. A function that reads X and gives
//! no message, such as a view or a query, is no decision; a read of a message or of another value
//! that no model holds is no read of the state. Two limits: the key counts a function that gives
//! a message and reads X, whether or not the message depends on the read; and the graph sees only
//! the reads that it can type (#251, #254), so a decision whose read it misses is no item.

use std::collections::{BTreeMap, BTreeSet};
use std::iter::successors;

use syn::visit::Visit;

use super::edges::{EdgeKind, Paths};
use super::nodes::{Index, Kind};
use super::tea::owner;
use super::{Graph, Item, component, top};

/// A function of the code with what it reads: its place, its module, its node (its type, or the
/// free code of its module), its name, the nodes that its result and its `&mut` parameters name,
/// and each node and member that it reads.
pub struct Function {
    pub at: String,
    pub module: Vec<String>,
    pub from: usize,
    pub name: String,
    pub gives: BTreeSet<usize>,
    pub reads: BTreeSet<(usize, String)>,
}

/// The nodes that the result and the `&mut` parameters of the function `sig` of `module` name;
/// `this` is the node of `Self`.
pub fn gives(
    index: &Index,
    module: &[String],
    this: Option<usize>,
    sig: &syn::Signature,
) -> BTreeSet<usize> {
    let mut paths = Paths::default();
    if let syn::ReturnType::Type(_, ty) = &sig.output {
        paths.visit_type(ty);
    }
    let changed = sig.inputs.iter().filter_map(|input| match input {
        syn::FnArg::Typed(typed) => match &*typed.ty {
            syn::Type::Reference(r) if r.mutability.is_some() => Some(&*r.elem),
            _ => None,
        },
        syn::FnArg::Receiver(_) => None,
    });
    changed.for_each(|ty| paths.visit_type(ty));
    let nodes = paths
        .0
        .iter()
        .flat_map(|(path, _)| index.resolve_all(module, path, this));
    nodes.collect()
}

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

/// The state of the components: their models, and each type of the same component that one of
/// them holds in a field, also through another type.
pub fn state(graph: &Graph) -> BTreeSet<usize> {
    let models = graph.models.iter().copied();
    let start: BTreeSet<usize> = models
        .filter(|&m| owner(&graph.nodes[m].module).is_some())
        .collect();
    let more = |held: &BTreeSet<usize>| -> BTreeSet<usize> {
        let inner = graph.edges.keys().filter(|e| {
            let (a, b) = (&graph.nodes[e.from], &graph.nodes[e.to]);
            e.kind == EdgeKind::Has
                && held.contains(&e.from)
                && b.kind != Kind::Free
                && owner(&a.module) == owner(&b.module)
        });
        held.iter().copied().chain(inner.map(|e| e.to)).collect()
    };
    let rounds = successors(Some(start), |held| {
        let next = more(held);
        (next.len() > held.len()).then_some(next)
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
    let state = state(graph);
    let decisions = graph.functions.iter().filter(|f| decides(graph, f));
    let forwards: BTreeSet<(usize, &str)> = decisions
        .clone()
        .map(|f| (f.from, f.name.as_str()))
        .collect();
    let decisions = decisions.filter(|f| top(&f.module) == "core");
    let reads = decisions.flat_map(|f| {
        let here = component(&f.module);
        let read = f.reads.iter().filter(|(to, via)| {
            state.contains(to) && via != "update" && !forwards.contains(&(*to, via.as_str()))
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
