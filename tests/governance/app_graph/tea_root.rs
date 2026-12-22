//! The key `tea_edges_through_the_root` (issue #301; the user chose the key on 2026-12-14): the
//! directed pairs (A, B) of the children of the root component (`core::app`, `App`) such that the
//! root routes an out-message of A to B (COMP-8). Each group of children that exchange
//! out-messages through the root gets a parent of its own, and each such group lowers the key.
//!
//! The root routes an out-message of A to B where an arm in a function of a module of
//! `core::app` (a `match`, an `if let`, or the statements after a `let … else`) matches a variant
//! of an `Out` of A, or of a component under A, and the arm leads, directly or through the
//! functions of the root that it calls (transitively), to a message of B (a path into an enum
//! `…Msg` of B or of a component under B), a call of `update` on a field that holds a model of B,
//! or a call of a method of B that takes `&mut self` on such a field. The value
//! of an `update` routes too: an `if` whose condition calls a helper of the root that calls the
//! `update` of A, and whose branches lead to B (`fonts_msg` in `modes.rs`). A component under a
//! child of the root counts for that child, so `terms_io` counts as `agent`; a read through a
//! method that takes `&self` (a query) counts not. What an arm on an out-message does belongs to
//! that arm only, not to the function around it: a route through a helper that routes the
//! out-messages of another child counts for that child. A call into a function that takes the
//! `Msg` of the root (its `update`) is not followed: the root routes that message by its content,
//! and a message of B in it counts where it is built. Each pair is listed at the first place that
//! routes it.
//!
//! Known limits: the scan follows no local name bound to a field (`let d = &mut app.docs`), no
//! value of an `update` bound by `let` before the `if`, and only the helpers that call the `update`
//! of A themselves for the condition of an `if`.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::Visit;

use super::nodes::{Index, Source, inner_path, walk};
use super::queries::methods;
use super::tea::{children, enum_of, owner, parents};
use super::tea_root_scan::{Fun, Known, Route, Scan, Touch};
use super::{Graph, Item};
use crate::core_update::of_tests;

/// True for a module of `core::app`, the code of the root that the key reads.
fn of_the_root(module: &[String]) -> bool {
    module.starts_with(&["core".to_string(), "app".to_string()])
}

/// The child of the root of each component under the root, itself for a child.
fn ups(graph: &Graph) -> BTreeMap<String, String> {
    let parents = parents(graph);
    let first = |c: &str| {
        let parent = parents.get(c).and_then(|p| p.iter().next());
        parent.map_or("root", String::as_str).to_string()
    };
    let up = |c: &String| {
        let mut at = c.clone();
        for _ in 0..=parents.len() {
            let next = first(&at);
            if next == "root" {
                break;
            }
            at = next;
        }
        (c.clone(), at)
    };
    let under: BTreeSet<String> = children(&parents, "root");
    parents
        .keys()
        .map(up)
        .filter(|(_, child)| under.contains(child))
        .collect()
}

/// The models of the children of the root, and of the components under them, that each field of
/// a struct of the root holds, by the name of the field.
fn fields(known: &Known, sources: &[Source]) -> BTreeMap<String, BTreeSet<usize>> {
    let mut found: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    let under =
        |n: &usize| owner(&known.graph.nodes[*n].module).is_some_and(|c| known.up.contains_key(c));
    for source in sources.iter().filter(|s| of_the_root(&s.module)) {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Struct(s) = item else { return };
            for field in &s.fields {
                let Some(name) = &field.ident else { continue };
                let node =
                    inner_path(&field.ty).and_then(|p| known.index.resolve(module, &p, None));
                let model = node.filter(|n| known.graph.models.contains(n) && under(n));
                found.entry(name.to_string()).or_default().extend(model);
            }
        });
    }
    found
}

/// The methods that take `&mut self` on a model, each with its model, and the methods of the
/// types of the root.
fn changers_and_methods(known: &mut Known, sources: &[Source]) {
    let by_mut = |sig: &syn::Signature| {
        let receiver = sig.receiver();
        receiver.is_some_and(|r| r.reference.is_some() && r.mutability.is_some())
    };
    let models = |node: usize| known.graph.models.contains(&node);
    let keep = |(_, node, _): (&[String], usize, &syn::ItemImpl), sig: &syn::Signature| {
        models(node) && by_mut(sig)
    };
    let changers = methods(known.index, sources, &keep);
    let rooted = |(module, _, _): (&[String], usize, &syn::ItemImpl), _: &syn::Signature| {
        of_the_root(module)
    };
    known.methods = methods(known.index, sources, &rooted);
    known.changers = changers;
}

/// A function of the root: its name, the type of its block `impl`, its signature and its body.
type Function<'a> = (Fun, Option<usize>, &'a syn::Signature, &'a syn::Block);

/// The functions of an item of the root.
fn functions<'a>(known: &Known, item: &'a syn::Item, module: &[String]) -> Vec<Function<'a>> {
    match item {
        syn::Item::Fn(f) => {
            let fun = Fun::Free(module.to_vec(), f.sig.ident.to_string());
            vec![(fun, None, &f.sig, &*f.block)]
        }
        syn::Item::Impl(block) => {
            let path = inner_path(&block.self_ty);
            let Some(this) = path.and_then(|p| known.index.resolve(module, &p, None)) else {
                return Vec::new();
            };
            let fns = block.items.iter().filter_map(|inner| match inner {
                syn::ImplItem::Fn(f) if !of_tests(&f.attrs) => Some(f),
                _ => None,
            });
            let each = |f: &'a syn::ImplItemFn| {
                let fun = Fun::Method(this, f.sig.ident.to_string());
                (fun, Some(this), &f.sig, &f.block)
            };
            fns.map(each).collect()
        }
        _ => Vec::new(),
    }
}

/// True if `sig` takes the `Msg` of the root, `root`: the function is the `update` of the root,
/// and a call of it gives a message to the root, which routes it by its content. The scan does
/// not follow such a call, else each route that gives the root a message would reach each child.
fn of_the_update(known: &Known, module: &[String], sig: &syn::Signature, root: usize) -> bool {
    let typed = sig.inputs.iter().filter_map(|input| match input {
        syn::FnArg::Typed(t) => inner_path(&t.ty),
        syn::FnArg::Receiver(_) => None,
    });
    typed
        .filter_map(|p| known.index.resolve(module, &p, None))
        .any(|n| n == root)
}

/// What each function of the root touches, and all routes of the root, each with its file.
fn scan(known: &Known, sources: &[Source]) -> (BTreeMap<Fun, Touch>, Vec<(String, Route)>) {
    let (mut touches, mut routes) = (BTreeMap::<Fun, Touch>::new(), Vec::new());
    let root = enum_of(known.graph, known.index, "root", "Msg");
    for source in sources.iter().filter(|s| of_the_root(&s.module)) {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            for (fun, this, sig, body) in functions(known, item, module) {
                let mut each = Scan::new(known, module, this);
                each.visit_block(body);
                routes.extend(each.routes.into_iter().map(|r| (source.file.clone(), r)));
                if root.is_some_and(|root| of_the_update(known, module, sig, root)) {
                    continue;
                }
                let touch = touches.entry(fun).or_default();
                touch.targets.extend(each.touch.targets);
                touch.updates.extend(each.touch.updates);
                touch.calls.extend(each.touch.calls);
            }
        });
    }
    (touches, routes)
}

/// The children of the root that each function of the root reaches, through the functions that it
/// calls too: a fixpoint.
fn reach(touches: &BTreeMap<Fun, Touch>) -> BTreeMap<Fun, BTreeSet<String>> {
    let mut reach: BTreeMap<Fun, BTreeSet<String>> = touches
        .iter()
        .map(|(f, t)| (f.clone(), t.targets.clone()))
        .collect();
    let mut changed = true;
    while changed {
        changed = false;
        for (fun, touch) in touches {
            let more: BTreeSet<String> = touch
                .calls
                .iter()
                .filter_map(|g| reach.get(g))
                .flatten()
                .cloned()
                .collect();
            let at = reach.entry(fun.clone()).or_default();
            let before = at.len();
            at.extend(more);
            changed |= at.len() > before;
        }
    }
    reach
}

/// The children of the root that a route comes from, and the ones that its branch reaches.
fn ends(
    route: &Route,
    touches: &BTreeMap<Fun, Touch>,
    reach: &BTreeMap<Fun, BTreeSet<String>>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let updated = route.cond.calls.iter().filter_map(|g| touches.get(g));
    let from = route.from.iter().chain(&route.cond.updates);
    let from = from
        .chain(updated.flat_map(|t| &t.updates))
        .cloned()
        .collect();
    let called = route
        .touch
        .calls
        .iter()
        .filter_map(|g| reach.get(g))
        .flatten();
    let to = route.touch.targets.iter().chain(called).cloned().collect();
    (from, to)
}

/// COMP-8: the pairs (A, B) of the children of the root where the root routes an out-message or
/// the value of an `update` of A to B, each at the first place that routes it.
pub fn through_the_root(graph: &Graph, index: &Index, sources: &[Source]) -> Vec<Item> {
    let mut known = Known {
        graph,
        index,
        up: ups(graph),
        fields: BTreeMap::new(),
        changers: BTreeSet::new(),
        methods: BTreeSet::new(),
        app: index.resolve(
            &[],
            &["crate", "core", "app", "App"].map(str::to_string),
            None,
        ),
    };
    known.fields = fields(&known, sources);
    changers_and_methods(&mut known, sources);
    let (touches, routes) = scan(&known, sources);
    let reach = reach(&touches);
    let mut found: BTreeMap<(String, String), (String, usize)> = BTreeMap::new();
    for (file, route) in &routes {
        let (from, to) = ends(route, &touches, &reach);
        let pairs = from.iter().flat_map(|a| to.iter().map(move |b| (a, b)));
        for (a, b) in pairs.filter(|(a, b)| a != b) {
            let here = (file.clone(), route.line);
            let at = found.entry((a.clone(), b.clone())).or_insert(here.clone());
            *at = (*at).clone().min(here);
        }
    }
    let item = |((a, b), (file, line)): ((String, String), (String, usize))| Item {
        at: format!("{file}:{line}"),
        what: format!("core/{a} → core/{b}"),
        detail: "routed".to_string(),
        fix: String::new(),
    };
    found.into_iter().map(item).collect()
}
