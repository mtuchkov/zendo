//! The delegations of a parent to its children (issue #225): the edges that a parent needs to run
//! a child in TEA (COMP-5, COMP-7), which the cohesion keys `graph_core_cross_edges` and
//! `graph_foreign_reads` do not count. A parent holds and names the model of its child, names the
//! `Msg`, the `Cmd` and the `Out` of the child and what they carry (COMP-3, COMP-5), calls the
//! view of the child, and reads the child through its queries (pattern 1 and pattern 4 of
//! docs/guides/elm-refactoring.md, `queries.rs`), also on the value that a view or a query of the
//! model of the child gives where that value is plain data of the child by the rule of a fact
//! (`facts.rs`, issue #254): each read of the edge reads the value of such a call (`origins.rs`).
//! Any other edge from a parent into its child counts: a read of a field, a call that changes the
//! child, a call that gives no fact, a read of a copy of a type that a model of the child holds
//! that a view gives, or a read of a plain value of the child that another method gives. The types
//! that a view or a query of the child takes as a parameter that is a fact belong to its interface
//! as the payloads of its messages do (`parameters`, the comment on `side::Screen` of #254).

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::{self, Visit};

use crate::core_update::of_tests;

use super::Graph;
use super::edges::{Edge, EdgeKind};
use super::facts::Facts;
use super::nodes::{Index, Source, inner_path, walk};
use super::queries::{methods, queries};
use super::returns::Returns;
use super::tea::{enum_of, is_view, owner, parents};
use super::type_marks::{Has, Types, reach};

/// Methods, each with its type.
type Methods = BTreeSet<(usize, String)>;

/// The types of the component `c` that its parent names freely: its models, and its `Msg`, `Cmd`
/// and `Out` with each type of `c` that they carry, also inside another one, but not through a
/// model.
fn interface(graph: &Graph, index: &Index, has: &Has, c: &str) -> Vec<usize> {
    let enums = ["Msg", "Cmd", "Out"].into_iter();
    let mut found: BTreeSet<usize> = enums
        .filter_map(|name| enum_of(graph, index, c, name))
        .collect();
    let mut next: Vec<usize> = found.iter().copied().collect();
    while let Some(n) = next.pop() {
        let carried = has.get(&n).into_iter().flatten().copied();
        for to in carried.filter(|&to| owner(&graph.nodes[to].module) == Some(c)) {
            if found.insert(to) && !graph.models.contains(&to) {
                next.push(to);
            }
        }
    }
    let models = graph
        .models
        .iter()
        .filter(|&&m| owner(&graph.nodes[m].module) == Some(c));
    found.extend(models);
    found.into_iter().collect()
}

/// The views and the queries of the models whose value is plain data of the component of the
/// model by the rule of a fact (`Facts::value`): a value of the component or of `shared` that holds
/// no borrow, no trait and no function, and reaches no model and no type that a model of the
/// component holds but an enum with no field. A copy of the state of a model (`Gesture`) is none.
fn plain_values(
    graph: &Graph,
    index: &Index,
    sources: &[Source],
    types: &Types,
    doors: &BTreeSet<(usize, String)>,
) -> BTreeSet<(usize, String)> {
    let returns = Returns::of(index, sources);
    let plain = |&&(model, ref name): &&(usize, String)| {
        let part = parts(graph, types.has, model);
        let facts = Facts {
            graph,
            index,
            types,
            module: &graph.nodes[model].module,
            model,
            part: &part,
        };
        let given = returns.method(model, name);
        graph.models.contains(&model) && given.is_some_and(|node| facts.value(node))
    };
    doors.iter().filter(plain).cloned().collect()
}

/// The types that a view or a query of a model takes as a parameter that is a fact
/// (`Facts::fact`): a value of the component of the model or of `shared`, not behind a reference,
/// that holds no borrow, no trait and no function, and reaches no model and no type that a model of
/// the component holds but an enum with no field; with each type that they hold. A parameter that
/// is no fact gives none of its types, and neither does a method of the unit tests or another
/// method with the name of a view that is no view itself. Each method with the name of a query is
/// a query (`queries`).
fn parameters(
    graph: &Graph,
    index: &Index,
    sources: &[Source],
    types: &Types,
    views: &Methods,
    queries: &Methods,
) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Impl(block) = item else { return };
            let resolved = inner_path(&block.self_ty).and_then(|p| index.resolve(module, &p, None));
            let Some(model) = resolved.filter(|m| graph.models.contains(m)) else {
                return;
            };
            let part = parts(graph, types.has, model);
            let facts = Facts {
                graph,
                index,
                types,
                module,
                model,
                part: &part,
            };
            let signatures = block.items.iter().filter_map(|inner| match inner {
                syn::ImplItem::Fn(f) if !of_tests(&f.attrs) => Some(&f.sig),
                _ => None,
            });
            // The view or the query itself, not another method of the name of a view.
            let door = |sig: &&syn::Signature| {
                let key = (model, sig.ident.to_string());
                (views.contains(&key) && is_view(sig)) || queries.contains(&key)
            };
            let doors = signatures.filter(door);
            let typed = doors
                .flat_map(|sig| &sig.inputs)
                .filter_map(|input| match input {
                    syn::FnArg::Typed(t) => Some(&*t.ty),
                    syn::FnArg::Receiver(_) => None,
                });
            let named = typed
                .filter(|ty| facts.fact(ty, false))
                .flat_map(|ty| named(ty).into_iter())
                .filter_map(|path| index.resolve(module, &path, Some(model)));
            found.extend(named.flat_map(|node| reach(types.has, node)));
        });
    }
    found
}

/// The paths of the types that `ty` names, also inside another type.
fn named(ty: &syn::Type) -> Vec<Vec<String>> {
    #[derive(Default)]
    struct Paths(Vec<Vec<String>>);
    impl<'a> Visit<'a> for Paths {
        fn visit_type_path(&mut self, p: &'a syn::TypePath) {
            let segments = p.path.segments.iter();
            self.0.push(segments.map(|s| s.ident.to_string()).collect());
            visit::visit_type_path(self, p);
        }
    }
    let mut paths = Paths::default();
    paths.visit_type(ty);
    paths.0
}

/// The models of the component of `model` and each type that they hold.
fn parts(graph: &Graph, has: &Has, model: usize) -> BTreeSet<usize> {
    let of = owner(&graph.nodes[model].module);
    let models = graph.models.iter();
    let kin = models.filter(|&&m| owner(&graph.nodes[m].module) == of);
    kin.flat_map(|&m| reach(has, m)).collect()
}

/// The edges by which a parent delegates to a child: an edge `has` or `uses` into the interface
/// of the child or into a plain parameter type of a view or a query of the child, a read of the
/// child through a method that is a view or a query, and a read of the plain value that such a
/// method gives.
pub fn delegations(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeSet<Edge> {
    let parents = parents(graph);
    let views = methods(index, sources, &|_, sig| is_view(sig));
    let mut has: Has = BTreeMap::new();
    let held = graph.edges.keys().filter(|e| e.kind == EdgeKind::Has);
    held.for_each(|e| has.entry(e.from).or_default().push(e.to));
    let queries = queries(graph, index, sources, &has);
    let doors: BTreeSet<(usize, String)> = views.union(&queries).cloned().collect();
    let types = Types::of(index, sources, &has);
    let plain = plain_values(graph, index, sources, &types, &doors);
    let taken = parameters(graph, index, sources, &types, &views, &queries);
    // Each read of the edge reads the plain value of a view or of a query.
    let plain_origin = |o: &Option<(usize, String)>| o.as_ref().is_some_and(|d| plain.contains(d));
    let through = |e: &Edge| {
        graph
            .origins
            .get(e)
            .is_some_and(|o| o.iter().all(plain_origin))
    };
    let interfaces: BTreeMap<&String, Vec<usize>> = parents
        .keys()
        .map(|c| (c, interface(graph, index, &has, c)))
        .collect();
    let delegates = |e: &Edge| {
        let (a, b) = (&graph.nodes[e.from].module, &graph.nodes[e.to].module);
        let (Some(x), Some(y)) = (owner(a), owner(b)) else {
            return false;
        };
        let parent = x != y && parents.get(y).is_some_and(|p| p.contains(x));
        let delegated = match e.kind {
            EdgeKind::Reads => {
                let method = (e.to, e.via.clone());
                doors.contains(&method) || through(e)
            }
            _ => {
                let interface = interfaces.get(&y.to_string());
                taken.contains(&e.to) || interface.is_some_and(|i| i.contains(&e.to))
            }
        };
        parent && delegated
    };
    graph
        .edges
        .keys()
        .filter(|e| delegates(e))
        .cloned()
        .collect()
}
