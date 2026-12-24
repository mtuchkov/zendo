//! The TEA keys of the app graph that read the paths of a file (issue #223): the runtime calls the
//! core only through its messages, its commands and its subscriptions with what they carry,
//! `init`, `update` and the view of the root, and the queries that read a model (CORE-3, phase 3 of
//! the structural refactor). The seam that this file finds serves the key of the tests too
//! (`tea_test_paths.rs`).

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::Visit;

use super::edges::{Locals, Paths};
use super::nodes::{Index, Kind, Node, Source, inner_path, walk};
use super::{Graph, Item, top};
use syn::visit;

/// The functions of the root of the core that the runtime may call, each with its module: `init`,
/// `update`, the view and the subscriptions. The view is `ui::draw` with its wrapper `fit::draw`,
/// which the runtime calls: it draws with `ui::draw` and gives the places of the frame to the
/// runtime (`frame_reads` of tests/core-baseline.toml).
const SEAM: [(&str, &str); 5] = [
    ("core::app::new", "init"),
    ("core::app::step", "update"),
    ("core::ui", "draw"),
    // The wrapper of the view leaves the seam with `frame_reads` (#160).
    ("core::app::fit", "draw"),
    ("core::app::sub", "subscriptions"),
];

/// True for a function of the seam, by its module and its name. The `update` of a child or of a
/// part of the root is no seam: the runtime gives each message to the root (CORE-3).
fn seam(module: &[String], name: &str) -> bool {
    let module = module.join("::");
    SEAM.iter().any(|(m, n)| *m == module && *n == name)
}

/// The ends of the names of the types of the core that the runtime may name: the messages, the
/// commands and the subscriptions.
const SEAM_TYPES: [&str; 3] = ["Msg", "Cmd", "Sub"];

/// True if a function takes a `&mut` or a `mut self`: it can change what it gets.
pub fn changes(sig: &syn::Signature) -> bool {
    #[derive(Default)]
    struct Mut(bool);
    impl<'ast> Visit<'ast> for Mut {
        fn visit_type_reference(&mut self, r: &'ast syn::TypeReference) {
            self.0 |= r.mutability.is_some();
            visit::visit_type_reference(self, r);
        }
        fn visit_receiver(&mut self, r: &'ast syn::Receiver) {
            self.0 |= r.mutability.is_some();
            visit::visit_receiver(self, r);
        }
    }
    let mut found = Mut::default();
    sig.inputs
        .iter()
        .for_each(|input| found.visit_fn_arg(input));
    found.0
}

/// True if a parameter of `sig` is a shared reference to a model, such as `&App`.
fn reads_a_model(graph: &Graph, index: &Index, module: &[String], sig: &syn::Signature) -> bool {
    let model = |input: &syn::FnArg| match input {
        syn::FnArg::Typed(t) => match &*t.ty {
            syn::Type::Reference(r) if r.mutability.is_none() => inner_path(&r.elem)
                .and_then(|path| index.resolve(module, &path, None))
                .is_some_and(|n| graph.models.contains(&n)),
            _ => false,
        },
        syn::FnArg::Receiver(_) => false,
    };
    sig.inputs.iter().any(model)
}

/// The queries of the core: each free function that reads a model, changes nothing that it gets
/// and gives a value, by its module and its name.
fn queries(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeSet<(Vec<String>, String)> {
    let mut found = BTreeSet::new();
    for source in sources.iter().filter(|s| top(&s.module) == "core") {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            if let syn::Item::Fn(f) = item
                && !changes(&f.sig)
                && !matches!(f.sig.output, syn::ReturnType::Default)
                && reads_a_model(graph, index, module, &f.sig)
            {
                found.insert((module.to_vec(), f.sig.ident.to_string()));
            }
        });
    }
    found
}

/// The module of the queries of the root: the door through which the runtime reads the model.
const QUERY_MODULE: [&str; 3] = ["core", "app", "query"];

/// True if a parameter of `sig` is a shared reference to `App`, the model of the root.
fn reads_the_root(index: &Index, module: &[String], sig: &syn::Signature) -> bool {
    let root = |input: &syn::FnArg| match input {
        syn::FnArg::Typed(t) => match &*t.ty {
            syn::Type::Reference(r) if r.mutability.is_none() => inner_path(&r.elem)
                .and_then(|path| index.resolve(module, &path, None))
                .is_some_and(|n| {
                    let node = &index.nodes[n];
                    node.name == "App" && node.module == ["core", "app"]
                }),
            _ => false,
        },
        syn::FnArg::Receiver(_) => false,
    };
    sig.inputs.iter().any(root)
}

/// True if the value of `sig` names a model that the graph cannot type by the outer path of the
/// value (`Option<&A>`, a tuple, a slice): a read through it would count nowhere (COMP-2).
fn hides_a_model(graph: &Graph, index: &Index, module: &[String], sig: &syn::Signature) -> bool {
    let syn::ReturnType::Type(_, ty) = &sig.output else {
        return false;
    };
    let typed = inner_path(ty).and_then(|path| index.resolve(module, &path, None));
    let mut named = Paths::default();
    named.visit_type(ty);
    named
        .0
        .iter()
        .filter_map(|(path, _)| index.resolve(module, path, None))
        .any(|n| graph.models.contains(&n) && Some(n) != typed)
}

/// The items of `core::app::query` that close the door (`query_door`), each by name, and whether
/// the module has a function at all: a function that is no query of the root, that hides a model
/// in its value, a constant or a static.
fn door_closers(
    graph: &Graph,
    index: &Index,
    sources: &[Source],
    queries: &BTreeSet<(Vec<String>, String)>,
) -> (bool, Vec<String>) {
    let (mut any, mut closers) = (false, Vec::new());
    for source in sources.iter().filter(|s| s.module == QUERY_MODULE) {
        walk(
            &source.tree.items,
            &source.module,
            &mut |item, module| match item {
                syn::Item::Fn(f) => {
                    let query = queries.contains(&(module.to_vec(), f.sig.ident.to_string()));
                    any = true;
                    let open = query
                        && reads_the_root(index, module, &f.sig)
                        && !hides_a_model(graph, index, module, &f.sig);
                    if !open {
                        closers.push(format!("{}::{}", module.join("::"), f.sig.ident));
                    }
                }
                syn::Item::Const(c) => closers.push(format!("{}::{}", module.join("::"), c.ident)),
                syn::Item::Static(c) => closers.push(format!("{}::{}", module.join("::"), c.ident)),
                _ => {}
            },
        );
    }
    (any, closers)
}

/// The free node of `core::app::query` when each of its functions is a query of the root: it
/// reads `&App`, changes nothing and gives a value (CORE-3). `graph_cross_edges` does not count a
/// call of the runtime into it, as it does not count a type of the seam: it is the door of the
/// seam. A function of another kind, a function that hides a model in its value, a constant or a
/// static in the module closes the door: the free node stands for them too.
fn query_door(
    graph: &Graph,
    index: &Index,
    sources: &[Source],
    queries: &BTreeSet<(Vec<String>, String)>,
) -> Option<usize> {
    let (any, closers) = door_closers(graph, index, sources, queries);
    let free = |n: &Node| n.kind == Kind::Free && n.module == QUERY_MODULE;
    (any && closers.is_empty()).then(|| graph.nodes.iter().position(free))?
}

/// The items of `core::app::query` that close the door of the seam, by name (G4 of #188): the
/// failure of the graph check names them, as the door closing adds a pair for each call of the
/// runtime into the queries.
pub fn closers_of_the_door(graph: &Graph, index: &Index, sources: &[Source]) -> Vec<String> {
    let queries = queries(graph, index, sources);
    door_closers(graph, index, sources, &queries).1
}

/// The paths of one item of the program, without its local names and its inline modules, which
/// the walk gives on their own.
fn paths_of(item: &syn::Item) -> Vec<(Vec<String>, usize)> {
    if matches!(item, syn::Item::Mod(_)) {
        return Vec::new();
    }
    let (mut paths, mut locals) = (Paths::default(), Locals::default());
    paths.visit_item(item);
    locals.visit_item(item);
    paths
        .0
        .retain(|(path, _)| !matches!(&path[..], [name] if locals.0.contains(name)));
    paths.0
}

/// The types that the signatures of the seam functions and of the queries of the core name: the
/// model that the runtime holds to call `update` and the view, the arguments of `init` (CORE-6),
/// and the values of the queries, but a model that a query gives.
fn signature_types(
    graph: &Graph,
    index: &Index,
    sources: &[Source],
    queries: &BTreeSet<(Vec<String>, String)>,
) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    for source in sources.iter().filter(|s| top(&s.module) == "core") {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Fn(f) = item else { return };
            let name = f.sig.ident.to_string();
            let query = !seam(module, &name);
            if query && !queries.contains(&(module.to_vec(), name)) {
                return;
            }
            let (mut inputs, mut output) = (Paths::default(), Paths::default());
            f.sig.inputs.iter().for_each(|i| inputs.visit_fn_arg(i));
            output.visit_return_type(&f.sig.output);
            let resolve = |(p, _): &(Vec<String>, usize)| index.resolve(module, p, None);
            let types = inputs.0.iter().filter_map(resolve);
            // A model that a query gives is no type of the seam: a read of it counts (COMP-2).
            let given = output.0.iter().filter_map(resolve);
            let given = given.filter(|n| !(query && graph.models.contains(n)));
            found.extend(
                types
                    .chain(given)
                    .filter(|&n| graph.nodes[n].kind != Kind::Free),
            );
        });
    }
    found
}

/// The types of the core that the runtime may name: the messages, the commands, the
/// subscriptions, the types of the signatures of the seam and of the queries (`signature`), and
/// each type that they carry, also inside another type that they carry. A model is named whole:
/// what it holds is no part of the seam.
fn seam_types(graph: &Graph, signature: BTreeSet<usize>) -> BTreeSet<usize> {
    let in_core = |n: usize| top(&graph.nodes[n].module) == "core";
    let named = |n: &usize| {
        let node = &graph.nodes[*n];
        node.kind != Kind::Free && SEAM_TYPES.iter().any(|end| node.name.ends_with(end))
    };
    let all = (0..graph.nodes.len()).filter(named).chain(signature);
    let mut found: BTreeSet<usize> = all.filter(|&n| in_core(n)).collect();
    let mut next: Vec<usize> = found.iter().copied().collect();
    next.retain(|n| !graph.models.contains(n));
    while let Some(n) = next.pop() {
        let carried = graph
            .edges
            .keys()
            .filter(|e| e.from == n && e.kind == super::EdgeKind::Has);
        for to in carried.map(|e| e.to).filter(|&to| in_core(to)) {
            if found.insert(to) && !graph.models.contains(&to) {
                next.push(to);
            }
        }
    }
    found
}

/// What a key counts past the seam: each path into the core (the runtime), or only each call of
/// a free function of the core (the tests, section 5 of the plan of #188).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Count {
    Paths,
    Calls,
}

/// What the runtime may call and name in the core (CORE-3): the seam of the root, the queries,
/// and the types of the seam; with the free functions of the core, for the count of the calls.
pub struct Seam {
    queries: BTreeSet<(Vec<String>, String)>,
    functions: BTreeSet<(Vec<String>, String)>,
    pub types: BTreeSet<usize>,
    /// The free node of the module of the queries of the root, when it is a door (`query_door`).
    pub door: Option<usize>,
}

impl Seam {
    /// The seam of the core of `sources`.
    pub fn of(graph: &Graph, index: &Index, sources: &[Source]) -> Self {
        let queries = queries(graph, index, sources);
        let types = seam_types(graph, signature_types(graph, index, sources, &queries));
        let mut functions = BTreeSet::new();
        for source in sources.iter().filter(|s| top(&s.module) == "core") {
            walk(&source.tree.items, &source.module, &mut |item, module| {
                if let syn::Item::Fn(f) = item {
                    functions.insert((module.to_vec(), f.sig.ident.to_string()));
                }
            });
        }
        let door = query_door(graph, index, sources, &queries);
        Seam {
            queries,
            functions,
            types,
            door,
        }
    }

    /// The text of the node `n` that a path with the last name `last` names, when the node is in
    /// the core past the seam: a function that is no seam and no query, or, for `Count::Paths`,
    /// another type or a constant.
    fn past(&self, graph: &Graph, n: usize, last: &str, count: Count) -> Option<String> {
        let node = &graph.nodes[n];
        let place = (node.module.clone(), last.to_string());
        let call = node.kind == Kind::Free && self.functions.contains(&place);
        if count == Count::Calls && !call {
            return None;
        }
        let (allowed, text) = if node.kind == Kind::Free {
            let query = self.queries.contains(&place);
            (
                seam(&node.module, last) || query,
                format!("{}::{last}", node.module.join("::")),
            )
        } else {
            (self.types.contains(&n), node.id())
        };
        (top(&node.module) == "core" && !allowed).then_some(text)
    }
}

/// The nodes of the core that the runtime may name (CORE-3): the messages, the commands, the
/// subscriptions and what they carry, the types of the signatures of the seam and of the
/// queries, and the module of the queries of the root when it is a door (`query_door`).
/// `graph_cross_edges` does not count an edge of the runtime into one of them.
pub fn seam_of(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeSet<usize> {
    let seam = Seam::of(graph, index, sources);
    seam.types.into_iter().chain(seam.door).collect()
}

/// The paths past the seam, each `(file, module → node)` at its first line.
pub type Found = BTreeMap<(String, String), usize>;

/// The node that a path names in the scope of one item, with the name of the item that the path
/// ends with, also behind a `use … as`.
pub type Resolve<'a> = dyn Fn(&[String]) -> Option<(usize, String)> + 'a;

/// The resolver of the paths of an item, from the item and its module: the scope of its names.
pub type Scope<'a> = dyn Fn(&syn::Item, &[String]) -> Box<Resolve<'a>> + 'a;

/// Into `found`: the paths of `source` past the seam that `count` counts, each node from the
/// scope of its item by `scope`. The calls also take a function that a macro names alone.
pub fn collect(
    graph: &Graph,
    seam: &Seam,
    count: Count,
    source: &Source,
    scope: &Scope<'_>,
    found: &mut Found,
) {
    walk(&source.tree.items, &source.module, &mut |item, module| {
        let resolve = scope(item, module);
        let calls = match count {
            Count::Calls => super::tea_test_paths::macro_calls(item),
            Count::Paths => Vec::new(),
        };
        for (path, line) in paths_of(item).into_iter().chain(calls) {
            let past = |(n, last): (usize, String)| seam.past(graph, n, &last, count);
            let Some(text) = resolve(&path).and_then(past) else {
                continue;
            };
            let what = format!("{} → {text}", source.module.join("::"));
            let entry = found.entry((source.file.clone(), what)).or_insert(line);
            *entry = (*entry).min(line);
        }
    });
}

/// The items of the paths of `found`, each with `detail` and `fix`.
pub fn listed(found: Found, detail: &str, fix: &str) -> Vec<Item> {
    let item = |((file, what), line): ((String, String), usize)| Item {
        at: format!("{file}:{line}"),
        what,
        detail: detail.into(),
        fix: fix.into(),
    };
    found.into_iter().map(item).collect()
}

/// CORE-3: the paths of the program files of `src/runtime` into the core other than the messages,
/// the commands and what they carry, `init`, `update`, the view, the subscriptions and the queries
/// with the types of their signatures, each distinct path of a file at its first line.
pub fn runtime_past_update(
    graph: &Graph,
    index: &Index,
    seam: &Seam,
    sources: &[Source],
) -> Vec<Item> {
    let mut found = Found::new();
    let scope = |_: &syn::Item, module: &[String]| -> Box<Resolve<'_>> {
        let module = module.to_vec();
        Box::new(move |path| {
            let last = path.last().cloned().unwrap_or_default();
            index.resolve(&module, path, None).map(|n| (n, last))
        })
    };
    for source in sources.iter().filter(|s| top(&s.module) == "runtime") {
        collect(graph, seam, Count::Paths, source, &scope, &mut found);
    }
    listed(
        found,
        "path",
        "give the core a message and let `update` do the work, or read the model through a query that changes nothing (CORE-3)",
    )
}
