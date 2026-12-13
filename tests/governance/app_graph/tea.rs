//! The TEA keys of the app graph (issue #223): the rules of the components of `src/core` checked
//! on the graph. Each component has its model, its messages, its `update` and its view (COMP-1);
//! an edge between two components starts at the parent of its target (COMP-2, COMP-7, COMP-8); a
//! parent wraps the message of each child (COMP-5); each component has unit tests of its own
//! (COMP-4); the runtime calls the core only through its seam (CORE-3). The parent of a component
//! is the deepest component that holds a model of it in a field; a component that no other one
//! holds is a child of the root.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::Visit;

use super::edges::{EdgeKind, Paths};
use super::nodes::{Index, Kind, Source, inner_path, walk};
use super::{Graph, Item, component, names, pairs};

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

/// The ancestors of `c`: its parents, their parents, up to the root.
fn ancestors(parents: &BTreeMap<String, BTreeSet<String>>, c: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut next: Vec<String> = parents.get(c).into_iter().flatten().cloned().collect();
    while let Some(p) = next.pop() {
        if found.insert(p.clone()) {
            next.extend(parents.get(&p).into_iter().flatten().cloned());
        }
    }
    found
}

/// The components under `c`: its children, their children, and so on.
fn descendants(parents: &BTreeMap<String, BTreeSet<String>>, c: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut next: Vec<String> = children(parents, c).into_iter().collect();
    while let Some(d) = next.pop() {
        if found.insert(d.clone()) {
            next.extend(children(parents, &d));
        }
    }
    found
}

/// The nearest common parent of `x` and `y`: the first component up the first parents of `x`
/// that is an ancestor of `y`, else the root.
fn nearest_common(parents: &BTreeMap<String, BTreeSet<String>>, x: &str, y: &str) -> String {
    let of_y = ancestors(parents, y);
    let mut at = x.to_string();
    for _ in 0..=parents.len() {
        let up = parent_of(parents, &at).to_string();
        if of_y.contains(&up) || up == "root" {
            return up;
        }
        at = up;
    }
    "root".to_string()
}

/// The first parent of `c`, `root` for the root.
fn parent_of<'a>(parents: &'a BTreeMap<String, BTreeSet<String>>, c: &str) -> &'a str {
    let first = parents.get(c).and_then(|p| p.iter().next());
    first.map_or("root", String::as_str)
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
        && crate::core_update::type_name(&r.elem).is_some_and(|name| name == "Frame"))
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
            crate::core_update::type_name(ty).is_some_and(|name| !NO_VIEW.contains(&name.as_str()))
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

/// The shape of each component from its code.
fn shapes(sources: &[Source]) -> BTreeMap<String, Shape> {
    let mut shapes: BTreeMap<String, Shape> = BTreeMap::new();
    for source in sources {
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
                    syn::ImplItem::Fn(f) if !crate::core_update::of_tests(&f.attrs) => {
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

/// The types that the variants of the messages and the commands of each component wrap.
fn wrapped(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeMap<String, BTreeSet<usize>> {
    let mut wrapped: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Enum(e) = item else { return };
            let name = e.ident.to_string();
            let Some(c) = owner(module).filter(|_| name.ends_with("Msg") || name.ends_with("Cmd"))
            else {
                return;
            };
            let mut paths = Paths::default();
            e.variants
                .iter()
                .for_each(|v| paths.visit_fields(&v.fields));
            let found = paths
                .0
                .iter()
                .filter_map(|(p, _)| index.resolve(module, p, None));
            let found = found.filter(|&n| graph.nodes[n].kind != Kind::Free);
            wrapped.entry(c.to_string()).or_default().extend(found);
        });
    }
    wrapped
}

/// COMP-2, COMP-7, COMP-8: the edges between two components whose source is not the parent of
/// the target, but from an ancestor into a type of a component under it that a message or a
/// command of the source, or of a component under it, wraps: the source builds a message that
/// goes down its tree. A parent or a sibling is never under the source.
fn past_the_parent(graph: &Graph, index: &Index, sources: &[Source]) -> Vec<Item> {
    let parents = parents(graph);
    let wrapped = wrapped(graph, index, sources);
    let down = |c: &str| {
        let tree = descendants(&parents, c).into_iter().chain([c.to_string()]);
        let types = tree.filter_map(|d| wrapped.get(&d)).flatten().copied();
        (c.to_string(), types.collect::<BTreeSet<usize>>())
    };
    let down: BTreeMap<String, BTreeSet<usize>> =
        components(graph).iter().map(|c| down(c)).collect();
    let keep = |e: &super::Edge, a: &super::Node, b: &super::Node| {
        let (Some(x), Some(y)) = (owner(&a.module), owner(&b.module)) else {
            return false;
        };
        let parent = parents.get(y).is_some_and(|p| p.contains(x));
        let under = descendants(&parents, x).contains(y);
        let wraps = under && down.get(x).is_some_and(|w| w.contains(&e.to));
        names(e.kind) && x != y && !parent && !wraps
    };
    let fix = |a: &super::Node, b: &super::Node| {
        let (x, y) = (owner(&a.module).unwrap(), owner(&b.module).unwrap());
        let up = parent_of(&parents, x);
        if y == up {
            format!(
                "return an out-message to the parent `{up}` in place of naming its type (COMP-3)"
            )
        } else if ancestors(&parents, x).contains(y) {
            format!("send an out-message to the parent `{up}` in place of naming `{y}` (COMP-3)")
        } else if ancestors(&parents, y).contains(x) {
            let down = parent_of(&parents, y);
            format!(
                "give the message to `{down}`, the parent of `{y}`, which gives it to `{y}` (COMP-7)"
            )
        } else if nearest_common(&parents, x, y) == up {
            format!(
                "send an out-message to the parent `{up}`, which gives a message to `{y}` (COMP-3)"
            )
        } else {
            let common = nearest_common(&parents, x, y);
            format!(
                "send an out-message up to `{common}`, the nearest common parent of `{x}` and `{y}`, which sends a message down to `{y}` (COMP-7)"
            )
        }
    };
    pairs(graph, &keep, &fix)
}

/// The enum `name` of the component `c`, as its module exports it: `core::app::Msg` for the root.
pub fn enum_of(graph: &Graph, index: &Index, c: &str, name: &str) -> Option<usize> {
    let module = if c == "root" { "app" } else { c };
    let path = ["crate", "core", module, name].map(str::to_string);
    let found = index.resolve(&[], &path, None)?;
    let node = &graph.nodes[found];
    (node.kind == Kind::Enum && owner(&node.module) == Some(c)).then_some(found)
}

/// The names that end the messages and the commands of a component. The `Out` of a child goes up
/// to its parent, so a variant of the parent that carries it is flat (COMP-5).
const MESSAGES: [&str; 2] = ["Msg", "Cmd"];

/// The messages of the components `kids`: each enum of a kid whose name ends with one of
/// `MESSAGES`, and each enum of the same kid that one of them carries directly, such as an answer
/// (`lsp::News` in `lsp::Msg::News`). A struct, a model too, is none. The limit of the measure:
/// any enum of a kid with such a name passes, a data enum too, and a variant of the parent that
/// carries it beside data of its own (`Foo { x: u32, _d: tips::Msg }`) has the shape of a command
/// with data of the root (`Cmd::Tips { ask, layers }`).
fn messages_of(graph: &Graph, kids: &BTreeSet<String>) -> BTreeSet<usize> {
    let kid = |n: usize| owner(&graph.nodes[n].module).filter(|c| kids.contains(*c));
    let an_enum = |n: usize| graph.nodes[n].kind == Kind::Enum && !graph.models.contains(&n);
    let named = |n: &usize| {
        MESSAGES
            .iter()
            .any(|end| graph.nodes[*n].name.ends_with(end))
    };
    let all = (0..graph.nodes.len()).filter(|&n| an_enum(n) && kid(n).is_some());
    let named: BTreeSet<usize> = all.filter(named).collect();
    let carried = graph.edges.keys().filter(|e| {
        let from_a_message = e.kind == EdgeKind::Has && named.contains(&e.from);
        from_a_message && an_enum(e.to) && kid(e.to) == kid(e.from)
    });
    let carried: Vec<usize> = carried.map(|e| e.to).collect();
    named.into_iter().chain(carried).collect()
}

/// COMP-5 (#243): true if the variant `v` of the enum of `parent` in `module` wraps a message of
/// a child: one field carries one of `messages`, also in a `Box`, an `Rc` or an `Arc`, and no other
/// field holds a type of a component other than `parent`, such as a model or a message of a
/// component; a type of `shared` is of no component. The other fields carry data of the parent
/// beside the message (`Cmd::Tips { ask, layers }`).
fn wraps_a_child(
    graph: &Graph,
    index: &Index,
    (module, parent): (&[String], &str),
    v: &syn::Variant,
    messages: &BTreeSet<usize>,
) -> bool {
    let carries = |f: &syn::Field| {
        let path = inner_path(&f.ty);
        let found = path.and_then(|p| index.resolve(module, &p, None));
        found.is_some_and(|n| messages.contains(&n))
    };
    let of_a_component = |f: &syn::Field| {
        let mut paths = Paths::default();
        paths.visit_type(&f.ty);
        let mut types = paths
            .0
            .iter()
            .filter_map(|(p, _)| index.resolve(module, p, None));
        types.any(|n| owner(&graph.nodes[n].module).is_some_and(|c| c != parent))
    };
    let Some(at) = v.fields.iter().position(carries) else {
        return false;
    };
    let others = v.fields.iter().enumerate().filter(|(i, _)| *i != at);
    !others.map(|(_, f)| f).any(of_a_component)
}

/// COMP-5: the variants of the `Msg` and the `Cmd` of each parent that wrap no message of a
/// child (`wraps_a_child`).
fn flat(graph: &Graph, index: &Index, sources: &[Source]) -> Vec<Item> {
    let parents = parents(graph);
    let mut found = Vec::new();
    let parent_names: BTreeSet<&String> = parents.values().flatten().collect();
    for p in parent_names {
        let messages = messages_of(graph, &children(&parents, p));
        let enums = ["Msg", "Cmd"].map(|name| enum_of(graph, index, p, name));
        for n in enums.into_iter().flatten() {
            let node = &graph.nodes[n];
            let holds = sources
                .iter()
                .filter(|s| node.module.starts_with(&s.module));
            let Some(source) = holds.max_by_key(|s| s.module.len()) else {
                continue;
            };
            walk(&source.tree.items, &source.module, &mut |item, module| {
                let syn::Item::Enum(e) = item else { return };
                if module != node.module.as_slice() || e.ident != node.name {
                    return;
                }
                let wraps =
                    |v: &&syn::Variant| wraps_a_child(graph, index, (module, p), v, &messages);
                for v in e.variants.iter().filter(|v| !wraps(v)) {
                    found.push(Item {
                        at: format!("{}:{}", source.file, v.ident.span().start().line),
                        what: format!("{}::{}", node.id(), v.ident),
                        detail: "flat".into(),
                        fix: format!(
                            "move `{}` into the `{}` of the child of `{p}` that handles it, and wrap that `{}` in one variant (COMP-5)",
                            v.ident, node.name, node.name
                        ),
                    });
                }
            });
        }
    }
    found
}

/// The items of the TEA keys, but the names of `tea_flat_messages` that the baseline keeps.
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
    vec![
        (
            "tea_components_without_shape",
            without_shape(graph, sources),
        ),
        (
            "tea_edges_past_the_parent",
            past_the_parent(graph, index, sources),
        ),
        ("tea_flat_messages", flat(graph, index, sources)),
        (
            "tea_components_without_alone_test",
            super::tea_paths::without_alone_test(graph, index, &parents, tests, &places),
        ),
        (
            "tea_runtime_past_update",
            super::tea_paths::runtime_past_update(graph, index, sources),
        ),
    ]
}
