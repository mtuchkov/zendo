//! The TEA keys of the app graph (issue #223): the rules of the components of `src/core` checked
//! on the graph. Each component has its model, its messages, its `update` and its view (COMP-1);
//! an edge between two components starts at the parent of its target (COMP-2, COMP-7, COMP-8,
//! `tea_past.rs`, information since ADR 0048); each component has unit tests of its own (COMP-4);
//! the runtime calls the core only through its seam (CORE-3); the root routes the out-messages of
//! few pairs of its children, as each group gets a parent (COMP-8, `tea_root.rs`).
//! The parent of a component is the deepest component that holds a model of it in a field; a
//! component that no other one holds is a child of the root.

use std::collections::{BTreeMap, BTreeSet};

use super::edges::EdgeKind;
use super::nodes::{Index, Kind, Source, walk};
use super::{Graph, Item, component};
use crate::{core_update, pillars};

/// The component of the core that a module belongs to, without `shared`, which every component
/// may name.
pub fn owner(module: &[String]) -> Option<&str> {
    component(module).filter(|c| *c != "shared")
}

/// The components that hold a model of each component in a field of a struct: an edge `has` from
/// a struct into a model. A variant of an enum that carries a model holds none.
fn holders(graph: &Graph) -> BTreeMap<String, BTreeSet<String>> {
    let mut holders: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let held = graph.edges.keys().filter(|e| {
        let of_a_struct = graph.nodes[e.from].kind == Kind::Struct;
        e.kind == EdgeKind::Has && of_a_struct && graph.models.contains(&e.to)
    });
    for edge in held {
        let (a, b) = (&graph.nodes[edge.from].module, &graph.nodes[edge.to].module);
        if let (Some(a), Some(b)) = (owner(a), owner(b))
            && a != b
            && b != "root"
        {
            holders
                .entry(b.to_string())
                .or_default()
                .insert(a.to_string());
        }
    }
    holders
}

/// The components of the core: each one that has a node, without `shared`.
pub fn components(graph: &Graph) -> BTreeSet<String> {
    let all = graph.nodes.iter().filter_map(|n| owner(&n.module));
    all.map(str::to_string).collect()
}

/// The parent of each component but the root: the holders of a model of it with the longest path
/// from the root; the root when no other component holds it.
pub fn parents(graph: &Graph) -> BTreeMap<String, BTreeSet<String>> {
    let holders = holders(graph);
    let all = components(graph);
    let mut depth: BTreeMap<&str, usize> = BTreeMap::from([("root", 0)]);
    // The longest paths: one round for each component is enough without a cycle, and stops one.
    for _ in 0..all.len() {
        for (b, by) in &holders {
            let deepest = by.iter().filter_map(|a| depth.get(a.as_str())).max();
            if let Some(d) = deepest.map(|d| d + 1) {
                let at = depth.entry(b.as_str()).or_insert(d);
                *at = (*at).max(d);
            }
        }
    }
    let of = |c: &String| {
        let by = holders.get(c).cloned().unwrap_or_default();
        let deepest = by.iter().filter_map(|a| depth.get(a.as_str())).max();
        let found: BTreeSet<String> = by
            .iter()
            .filter(|a| depth.get(a.as_str()) == deepest)
            .cloned()
            .collect();
        // Two holders at the same depth are no parent: each hold is then an edge past the parent.
        let found = if found.len() == 1 {
            found
        } else {
            BTreeSet::from(["root".to_string()])
        };
        (c.clone(), found)
    };
    all.iter().filter(|c| *c != "root").map(of).collect()
}

/// The children of `parent`.
pub fn children(parents: &BTreeMap<String, BTreeSet<String>>, parent: &str) -> BTreeSet<String> {
    let of = parents.iter().filter(|(_, p)| p.contains(parent));
    of.map(|(c, _)| c.clone()).collect()
}

/// What the code of each component has: an `update`, a view (`view` or `draw` that gives no
/// reference), and the place of its first file.
#[derive(Default)]
struct Shape {
    update: bool,
    view: bool,
    at: Option<(usize, String)>,
}

/// The names of the types that a view does not give: a number, a flag, a text, an option.
const NO_VIEW: [&str; 17] = [
    "Option", "bool", "char", "str", "String", "u8", "u16", "u32", "u64", "u128", "usize", "i8",
    "i16", "i32", "i64", "i128", "isize",
];

/// True if `ty` is `&mut Frame`.
fn a_frame(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Reference(r) if r.mutability.is_some()
        && core_update::type_name(&r.elem).is_some_and(|name| name == "Frame"))
}

/// True if the function is a view (VIEW-1): `view` or `draw` that draws into a `&mut Frame`, or
/// that reads its model (`&self` or a first parameter `&Model`) and gives a value that is no
/// reference, no option, no number and no text.
pub fn is_view(sig: &syn::Signature) -> bool {
    let name = sig.ident.to_string();
    let typed = |input: &syn::FnArg| match input {
        syn::FnArg::Typed(t) => Some((*t.ty).clone()),
        syn::FnArg::Receiver(_) => None,
    };
    let draws = sig.inputs.iter().filter_map(typed).any(|ty| a_frame(&ty));
    let reads = match sig.inputs.first() {
        Some(syn::FnArg::Receiver(r)) => r.reference.is_some() && r.mutability.is_none(),
        Some(syn::FnArg::Typed(t)) => {
            matches!(&*t.ty, syn::Type::Reference(r) if r.mutability.is_none())
        }
        None => false,
    };
    let gives = match &sig.output {
        syn::ReturnType::Type(_, ty) => {
            core_update::type_name(ty).is_some_and(|name| !NO_VIEW.contains(&name.as_str()))
        }
        syn::ReturnType::Default => false,
    };
    (name == "view" || name == "draw") && (draws || (reads && gives))
}

/// The parts of `sig` that make a function of the shape: `update`, or a view.
fn mark(shape: &mut Shape, sig: &syn::Signature) {
    shape.update |= sig.ident == "update";
    shape.view |= is_view(sig);
}

/// True for a file that only declares and re-exports modules, as the `mod.rs` of a pillar with no
/// group (ADR 0048 rule 3): it gives its component no part of the shape and no place.
fn only_declares(source: &Source) -> bool {
    let declares = |item: &syn::Item| matches!(item, syn::Item::Mod(_) | syn::Item::Use(_));
    source.tree.items.iter().all(declares)
}

/// The shape of each component from its code; a component whose files only declare modules has
/// none.
fn shapes(sources: &[Source]) -> BTreeMap<String, Shape> {
    let mut shapes: BTreeMap<String, Shape> = BTreeMap::new();
    for source in sources.iter().filter(|s| !only_declares(s)) {
        let Some(c) = owner(&source.module) else {
            continue;
        };
        let shape = shapes.entry(c.to_string()).or_default();
        let here = (source.module.len(), format!("{}:1", source.file));
        shape.at = Some(shape.at.take().map_or(here.clone(), |at| at.min(here)));
        walk(
            &source.tree.items,
            &source.module,
            &mut |item, _| match item {
                syn::Item::Fn(f) => mark(shape, &f.sig),
                syn::Item::Impl(i) => i.items.iter().for_each(|inner| match inner {
                    syn::ImplItem::Fn(f) if !core_update::of_tests(&f.attrs) => {
                        mark(shape, &f.sig);
                    }
                    _ => {}
                }),
                _ => {}
            },
        );
    }
    shapes
}

/// COMP-1: the components that lack a model, a `Msg` enum, an `update` or a view.
fn without_shape(graph: &Graph, sources: &[Source]) -> Vec<Item> {
    let has = |c: &str, test: &dyn Fn(usize) -> bool| {
        let mut all = (0..graph.nodes.len()).filter(|&n| owner(&graph.nodes[n].module) == Some(c));
        all.any(test)
    };
    let shapes = shapes(sources);
    let item = |(c, shape): (&String, &Shape)| {
        let model = has(c, &|n| graph.models.contains(&n));
        let node = |n: usize| &graph.nodes[n];
        let msg = has(c, &|n| {
            node(n).kind == Kind::Enum && node(n).name.ends_with("Msg")
        });
        let parts = [
            (model, "model", "a model"),
            (msg, "`Msg`", "a `Msg` enum"),
            (shape.update, "`update`", "an `update`"),
            (shape.view, "view", "a view"),
        ];
        let missing: Vec<_> = parts.iter().filter(|(has, _, _)| !has).collect();
        let short: Vec<String> = missing.iter().map(|p| format!("no {}", p.1)).collect();
        let long: Vec<&str> = missing.iter().map(|p| p.2).collect();
        (!missing.is_empty()).then(|| Item {
            at: shape.at.clone().map(|at| at.1).unwrap_or_default(),
            what: format!("core/{c}"),
            detail: short.join(", "),
            fix: format!("give `core/{c}` {} of its own (COMP-1)", long.join(", ")),
        })
    };
    shapes.iter().filter_map(item).collect()
}

/// The enum `name` of the component `c`, as its module exports it: `core::app::Msg` for the root.
pub fn enum_of(graph: &Graph, index: &Index, c: &str, name: &str) -> Option<usize> {
    let module = if c == "root" { "app" } else { c };
    let module = pillars::module_of(module);
    let path: Vec<String> = ["crate", "core"]
        .into_iter()
        .map(str::to_string)
        .chain(module)
        .chain([name.to_string()])
        .collect();
    let found = index.resolve(&[], &path, None)?;
    let node = &graph.nodes[found];
    (node.kind == Kind::Enum && owner(&node.module) == Some(c)).then_some(found)
}

/// The items of the TEA keys.
pub fn keys(
    graph: &Graph,
    index: &Index,
    sources: &[Source],
    tests: &[Source],
) -> Vec<(&'static str, Vec<Item>)> {
    let parents = parents(graph);
    let places = shapes(sources).into_iter();
    let places = places
        .filter_map(|(c, shape)| Some((c, shape.at?.1)))
        .collect();
    let seam = super::tea_paths::Seam::of(graph, index, sources);
    vec![
        (
            "tea_components_without_shape",
            without_shape(graph, sources),
        ),
        (
            "tea_edges_past_the_parent",
            super::tea_past::past_the_parent(graph, index, sources),
        ),
        (
            "tea_components_without_alone_test",
            super::tea_alone::without_alone_test(graph, index, &parents, tests, &places),
        ),
        (
            "tea_runtime_past_update",
            super::tea_paths::runtime_past_update(graph, index, &seam, sources),
        ),
        (
            "tea_tests_past_update",
            super::tea_test_paths::tests_past_update(graph, index, &seam, tests),
        ),
        (
            "tea_edges_through_the_root",
            super::tea_root::through_the_root(graph, index, sources),
        ),
    ]
}
