//! The key `tea_edges_through_the_root` (issue #301; the user chose the key on 2026-12-14): the
//! directed pairs (A, B) of the children of the root component (`core::app`, `App`) such that the
//! root routes an out-message of A to B (COMP-8). Each group of children that exchange
//! out-messages through the root gets a parent of its own, and each such group lowers the key.
//!
//! The root routes an out-message of A to B where an arm in a function of a module of
//! `core::app` (a `match`, an `if let`, or the statements after a `let … else`) matches a variant
//! of an out-message of A, or of a component under A, and the arm leads, directly or through the
//! functions of the root that it calls (transitively), to a message of B (a path into an enum
//! `…Msg` of B or of a component under B), a call of `update` on a field that holds a model of B,
//! or a call of a method of B that takes `&mut self` on such a field. An out-message is an enum
//! `…Out`, or an enum that an `update` of the component gives (`-> E`, `Vec<E>`, `Option<E>`). The
//! value of an `update` routes too: an `if` or a `match` whose condition calls the `update` of A,
//! or a helper of the root that calls it (also through other helpers), where that `update` gives
//! a value (an `update` that gives nothing decides nothing), routes from A into its branches
//! (`fonts_msg` in `modes.rs`, `key_seq` and `theme_key` in `input.rs`). A component under a child
//! of the root counts for that child, so `terms_io` counts as `agent`; a component that two
//! components hold at the same depth has no parent but the root (`tea::parents`), so it is a child
//! of the root of its own. A read through a method that takes `&self` (a query) counts not. Each
//! pair is listed at the first place that routes it: the least file, then the least line.
//!
//! Three rules keep a route to what it routes. What an arm on an out-message does belongs to that
//! arm only, not to the function around it: a route through a helper that routes the out-messages
//! of another child counts for that child. An arm on a variant of the `Msg` of the root is set
//! apart the same way: the root routes that message by its content, and a message of B in it
//! counts where it is built. A method of the root is followed only on `self` and on `app`.
//!
//! Known limits (each a hidden route, `.skills/tea-component/SKILL.md` section 11): the scan
//! follows no local name bound to `app` or to a field (`let d = &mut app.docs`), no value of an
//! `update` bound by `let` before the `if` or the `match` (`let used = fonts_msg(..)`), no method
//! of a struct of the root called through a field (`app.machine.x()`), no call by path of a
//! method (`App::m(app)`, `Self::m(..)`), and nothing in a macro (`matches!`). It counts no
//! assignment to a public field of a model of B (`app.b.x = ..`) and no free function of B that
//! takes `&mut` a model of B (`b::f(&mut app.b)`).

use std::collections::{BTreeMap, BTreeSet};
use std::iter::successors;

use syn::visit::Visit;

use super::edges::Paths;
use super::nodes::{Index, Kind, Source, inner_path, walk};
use super::queries::methods;
use super::tea::{children, enum_of, parents};
use super::tea_root_known::{Fun, Known, Route, Touch, of_the_root};
use super::tea_root_scan::Scan;
use super::{Graph, Item};
use crate::core_update::of_tests;

/// The child of the root of each component under the root, itself for a child. A component has
/// one parent (`tea::parents`).
fn ups(graph: &Graph) -> BTreeMap<String, String> {
    let parents = parents(graph);
    let parent = |c: &String| parents.get(c).and_then(|p| p.first()).cloned();
    let under = children(&parents, "root");
    let up = |c: &String| {
        let chain = successors(Some(c.clone()), |at| parent(at).filter(|p| p != "root"));
        (c.clone(), chain.take(parents.len() + 1).last())
    };
    let found = parents.keys().map(up);
    let found = found.filter_map(|(c, child)| Some((c, child?)));
    found.filter(|(_, child)| under.contains(child)).collect()
}

/// The models of the components under the root that each field of a struct of the root holds, by
/// the name of the field; a field that holds none has no entry.
fn fields(known: &Known, sources: &[Source]) -> BTreeMap<String, BTreeSet<usize>> {
    let mut found: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    let model = |module: &[String], ty: &syn::Type| {
        let node = inner_path(ty).and_then(|p| known.index.resolve(module, &p, None))?;
        let held = known.graph.models.contains(&node) && known.child_of(node).is_some();
        held.then_some(node)
    };
    for source in sources.iter().filter(|s| of_the_root(&s.module)) {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Struct(s) = item else { return };
            let named = s
                .fields
                .iter()
                .filter_map(|f| Some((f.ident.as_ref()?, &f.ty)));
            let held = named.filter_map(|(name, ty)| Some((name.to_string(), model(module, ty)?)));
            held.for_each(|(name, node)| {
                found.entry(name).or_default().insert(node);
            });
        });
    }
    found
}

/// The methods that take `&mut self` on a model, each with its model, the methods of the types of
/// the root, and the models whose `update` gives a value.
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
    let gives = |(_, node, _): (&[String], usize, &syn::ItemImpl), sig: &syn::Signature| {
        let valued = !matches!(sig.output, syn::ReturnType::Default);
        models(node) && sig.ident == "update" && valued
    };
    let valued = methods(known.index, sources, &gives);
    known.methods = methods(known.index, sources, &rooted);
    known.changers = changers;
    known.valued = valued.into_iter().map(|(node, _)| node).collect();
}

/// The out-messages of the components under the root: each enum `…Out` of one of them, and each
/// enum of one of them that an `update` of it gives, a free one or a method of a model.
fn outs(known: &Known, sources: &[Source]) -> BTreeSet<usize> {
    let under = |n: usize| known.child_of(n).is_some();
    let named = (0..known.graph.nodes.len()).filter(|&n| {
        let node = &known.graph.nodes[n];
        node.kind == Kind::Enum && node.name.ends_with("Out") && under(n)
    });
    let mut found: BTreeSet<usize> = named.collect();
    let mut given = |module: &[String], sig: &syn::Signature, this: Option<usize>| {
        let mut paths = Paths::default();
        paths.visit_return_type(&sig.output);
        let nodes = paths.0.iter();
        let nodes = nodes.filter_map(|(p, _)| known.index.resolve(module, p, this));
        let enums = nodes.filter(|&n| known.graph.nodes[n].kind == Kind::Enum && under(n));
        found.extend(enums);
    };
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            for (_, this, sig, _) in functions(known.index, item, module) {
                let model = this.is_none_or(|t| known.graph.models.contains(&t));
                if sig.ident == "update" && model {
                    given(module, sig, this);
                }
            }
        });
    }
    found
}

/// A function: its name, the type of its block `impl`, its signature and its body.
type Function<'a> = (Fun, Option<usize>, &'a syn::Signature, &'a syn::Block);

/// The functions of an item.
fn functions<'a>(index: &Index, item: &'a syn::Item, module: &[String]) -> Vec<Function<'a>> {
    match item {
        syn::Item::Fn(f) => {
            let fun = Fun::Free(module.to_vec(), f.sig.ident.to_string());
            vec![(fun, None, &f.sig, &*f.block)]
        }
        syn::Item::Impl(block) => {
            let path = inner_path(&block.self_ty);
            let Some(this) = path.and_then(|p| index.resolve(module, &p, None)) else {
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

/// What each function of the root touches, and all routes of the root, each with its file.
fn scan(known: &Known, sources: &[Source]) -> (BTreeMap<Fun, Touch>, Vec<(String, Route)>) {
    let (mut touches, mut routes) = (BTreeMap::<Fun, Touch>::new(), Vec::new());
    for source in sources.iter().filter(|s| of_the_root(&s.module)) {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let each = functions(known.index, item, module).into_iter();
            each.for_each(|(fun, this, _, body)| {
                let mut each = Scan::new(known, module, this);
                each.visit_block(body);
                routes.extend(each.routes.into_iter().map(|r| (source.file.clone(), r)));
                let touch = touches.entry(fun).or_default();
                touch.targets.extend(each.touch.targets);
                touch.updates.extend(each.touch.updates);
                touch.calls.extend(each.touch.calls);
            });
        });
    }
    (touches, routes)
}

/// The children of the root that each function of the root reaches by `of` (what it gives a
/// message or changes, or whose `update` it calls), through the functions that it calls too: a
/// fixpoint.
fn reach(
    touches: &BTreeMap<Fun, Touch>,
    of: fn(&Touch) -> &BTreeSet<String>,
) -> BTreeMap<Fun, BTreeSet<String>> {
    let own = touches.iter().map(|(f, t)| (f.clone(), of(t).clone()));
    let mut reach: BTreeMap<Fun, BTreeSet<String>> = own.collect();
    let mut changed = true;
    while changed {
        changed = false;
        for (fun, touch) in touches {
            let called = touch.calls.iter().filter_map(|g| reach.get(g)).flatten();
            let more: BTreeSet<String> = called.cloned().collect();
            let at = reach.entry(fun.clone()).or_default();
            let before = at.len();
            at.extend(more);
            changed |= at.len() > before;
        }
    }
    reach
}

/// What each function of the root reaches: the children that it gives a message or changes, and
/// the children whose `update` it calls.
struct Reach {
    targets: BTreeMap<Fun, BTreeSet<String>>,
    updates: BTreeMap<Fun, BTreeSet<String>>,
}

/// The children of the root that a route comes from, and the ones that its branch reaches.
fn ends(route: &Route, reach: &Reach) -> (BTreeSet<String>, BTreeSet<String>) {
    let updated = route.cond.calls.iter().filter_map(|g| reach.updates.get(g));
    let from = route.from.iter().chain(&route.cond.updates);
    let from = from.chain(updated.flatten());
    let called = route
        .touch
        .calls
        .iter()
        .filter_map(|g| reach.targets.get(g));
    let to = route.touch.targets.iter().chain(called.flatten());
    (from.cloned().collect(), to.cloned().collect())
}

/// COMP-8: the pairs (A, B) of the children of the root where the root routes an out-message or
/// the value of an `update` of A to B, each at the first place that routes it.
pub fn through_the_root(graph: &Graph, index: &Index, sources: &[Source]) -> Vec<Item> {
    let app = ["crate", "core", "app", "App"].map(str::to_string);
    let mut known = Known {
        graph,
        index,
        up: ups(graph),
        fields: BTreeMap::new(),
        changers: BTreeSet::new(),
        methods: BTreeSet::new(),
        outs: BTreeSet::new(),
        valued: BTreeSet::new(),
        app: index.resolve(&[], &app, None),
        root_msg: enum_of(graph, index, "root", "Msg"),
    };
    known.fields = fields(&known, sources);
    known.outs = outs(&known, sources);
    changers_and_methods(&mut known, sources);
    let (touches, routes) = scan(&known, sources);
    let reach = Reach {
        targets: reach(&touches, |t| &t.targets),
        updates: reach(&touches, |t| &t.updates),
    };
    let mut found: BTreeMap<(String, String), (String, usize)> = BTreeMap::new();
    for (file, route) in &routes {
        let (from, to) = ends(route, &reach);
        let pairs = from.iter().flat_map(|a| to.iter().map(move |b| (a, b)));
        for (a, b) in pairs.filter(|(a, b)| a != b) {
            let here = (file.clone(), route.line);
            found
                .entry((a.clone(), b.clone()))
                .and_modify(|at| *at = at.clone().min(here.clone()))
                .or_insert(here);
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
