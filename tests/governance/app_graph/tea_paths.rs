//! The TEA keys of the app graph that read the paths of a file (issue #223): the unit tests of
//! each component name no type of another component (COMP-4), and the runtime calls the core only
//! through its messages, its commands and its subscriptions with what they carry, `init`,
//! `update` and the view of the root, and the queries that read a model (CORE-3, phase 3 of the
//! structural refactor).

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::Visit;

use super::edges::{Locals, Paths};
use super::nodes::{Index, Kind, Source, inner_path, walk};
use super::tea::{children, components};
use super::{Graph, Item, component, top};
use crate::core_update::cells;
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

/// The node that a path of the unit test `test` names: through a `use` of the test, from the
/// module of the test for `crate`, `super` and `self`, else from the module that the test is in.
pub fn in_test(
    index: &Index,
    test: &Source,
    uses: &[(String, Option<Vec<String>>)],
    path: &[String],
) -> Option<usize> {
    let first = path.first()?;
    let parent = &test.module[..test.module.len().saturating_sub(1)];
    match uses.iter().find(|(name, _)| name == first) {
        Some((_, full)) => {
            let full = ["crate".to_string()].into_iter().chain(full.clone()?);
            index.resolve(
                &[],
                &full.chain(path[1..].iter().cloned()).collect::<Vec<_>>(),
                None,
            )
        }
        None if ["crate", "super", "self", "zendo"].contains(&first.as_str()) => {
            index.resolve(&test.module, path, None)
        }
        None => index.resolve(parent, path, None),
    }
}

/// The types of other components that the unit tests of `c` name, each at its first place; the
/// types of `shared` and of the children of `c` do not count.
fn foreign(
    graph: &Graph,
    index: &Index,
    c: &str,
    kids: &BTreeSet<String>,
    tests: &[&Source],
) -> BTreeMap<String, String> {
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    for test in tests {
        let uses = cells::uses_of(&test.tree, &test.module);
        let mut paths = Paths::default();
        paths.visit_file(&test.tree);
        for (path, line) in paths.0 {
            let Some(n) = in_test(index, test, &uses, &path) else {
                continue;
            };
            let node = &graph.nodes[n];
            let other =
                component(&node.module).filter(|d| *d != c && *d != "shared" && !kids.contains(*d));
            if other.is_some() && node.kind != Kind::Free {
                let at = format!("{}:{line}", test.file);
                found
                    .entry(node.id())
                    .and_modify(|first| *first = first.clone().min(at.clone()))
                    .or_insert(at);
            }
        }
    }
    found
}

/// COMP-4: the components with no unit tests, or whose unit tests name a type of another
/// component; `places` gives the first file of each component.
pub fn without_alone_test(
    graph: &Graph,
    index: &Index,
    parents: &BTreeMap<String, BTreeSet<String>>,
    tests: &[Source],
    places: &BTreeMap<String, String>,
) -> Vec<Item> {
    let item = |c: &String| {
        let mine: Vec<&Source> = tests
            .iter()
            .filter(|t| component(&t.module) == Some(c.as_str()))
            .collect();
        let place = places.get(c).cloned().unwrap_or_default();
        if mine.is_empty() {
            return Some(Item {
                at: place,
                what: format!("core/{c}"),
                detail: "no unit tests".into(),
                fix: format!(
                    "add a `*_tests.rs` file to `core/{c}` that gives its model a message and checks its model, its commands and its out-messages (COMP-4)"
                ),
            });
        }
        let found = foreign(graph, index, c, &children(parents, c), &mine);
        let at = found.values().min()?.clone();
        let named: Vec<String> = found.keys().map(|id| format!("`{id}`")).collect();
        Some(Item {
            at,
            what: format!("core/{c}"),
            detail: format!("names {}", named.join(", ")),
            fix: format!(
                "test `core/{c}` with its own model and messages, or move a type that both components use into `shared` (COMP-4)"
            ),
        })
    };
    components(graph).iter().filter_map(item).collect()
}

/// True if a function takes a `&mut` or a `mut self`: it can change what it gets.
fn changes(sig: &syn::Signature) -> bool {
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
/// and the values of the queries.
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
            if !seam(module, &name) && !queries.contains(&(module.to_vec(), name)) {
                return;
            }
            let mut paths = Paths::default();
            paths.visit_signature(&f.sig);
            let types = paths
                .0
                .iter()
                .filter_map(|(p, _)| index.resolve(module, p, None));
            found.extend(types.filter(|&n| graph.nodes[n].kind != Kind::Free));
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

/// What the runtime may call and name in the core (CORE-3): the seam of the root, the queries,
/// and the types of the seam.
pub struct Seam {
    queries: BTreeSet<(Vec<String>, String)>,
    pub types: BTreeSet<usize>,
}

impl Seam {
    /// The seam of the core of `sources`.
    pub fn of(graph: &Graph, index: &Index, sources: &[Source]) -> Self {
        let queries = queries(graph, index, sources);
        let types = seam_types(graph, signature_types(graph, index, sources, &queries));
        Seam { queries, types }
    }

    /// The text of the node `n` that a path with the last name `last` names, when the node is in
    /// the core past the seam: a function that is no seam and no query, or another type.
    fn past(&self, graph: &Graph, n: usize, last: &str) -> Option<String> {
        let node = &graph.nodes[n];
        let (allowed, text) = if node.kind == Kind::Free {
            let query = self
                .queries
                .contains(&(node.module.clone(), last.to_string()));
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

/// The types of the core that the runtime may name (CORE-3): the messages, the commands, the
/// subscriptions and what they carry, and the types of the signatures of the seam and of the
/// queries. `graph_cross_edges` does not count an edge of the runtime into one of them.
pub fn seam_of(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeSet<usize> {
    Seam::of(graph, index, sources).types
}

/// The paths past the seam, each `(file, module → node)` at its first line.
pub type Found = BTreeMap<(String, String), usize>;

/// The node that a path names, from the module where it is and the path.
pub type Resolve<'a> = dyn Fn(&[String], &[String]) -> Option<usize> + 'a;

/// Into `found`: the paths of `source` past the seam, each node from its module and its path by
/// `resolve`.
pub fn collect(
    graph: &Graph,
    seam: &Seam,
    source: &Source,
    resolve: &Resolve<'_>,
    found: &mut Found,
) {
    walk(&source.tree.items, &source.module, &mut |item, module| {
        for (path, line) in paths_of(item) {
            let last = path.last().cloned().unwrap_or_default();
            let Some(text) = resolve(module, &path).and_then(|n| seam.past(graph, n, &last)) else {
                continue;
            };
            let what = format!("{} → {text}", source.module.join("::"));
            let entry = found.entry((source.file.clone(), what)).or_insert(line);
            *entry = (*entry).min(line);
        }
    });
}

/// The items of the paths of `found`, each with `fix`.
pub fn listed(found: Found, fix: &str) -> Vec<Item> {
    let item = |((file, what), line): ((String, String), usize)| Item {
        at: format!("{file}:{line}"),
        what,
        detail: "path".into(),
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
    let resolve = |module: &[String], path: &[String]| index.resolve(module, path, None);
    for source in sources.iter().filter(|s| top(&s.module) == "runtime") {
        collect(graph, seam, source, &resolve, &mut found);
    }
    listed(
        found,
        "give the core a message and let `update` do the work, or read the model through a query that changes nothing (CORE-3)",
    )
}
