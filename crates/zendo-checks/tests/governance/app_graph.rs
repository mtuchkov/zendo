//! The cohesion test of the app (ADR 0040, issue #223): a graph of the types of all of `src/`,
//! built from the code on each run. Its nodes are the structs, the enums and the traits, and the
//! free code of each module; its edges are `has`, `uses`, `reads` and `implements`. The numbers
//! of `tests/graph-baseline.toml` are counted on it and only go down: the components of the core
//! own their parts (COMP-1), name no parent or sibling (COMP-2), and the core does no IO through
//! the modules that do IO (CORE-1). `ZENDO_UPDATE_GRAPH=1` writes the report `tests/app-graph.md`
//! and the full graph `tests/app-graph.dot`.

use crate::core_source::paths;
use crate::exceptions::{COUNT, Exception};
use crate::{core_source, core_update, exceptions, pillars, workspace};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{env, fs};
use syn::visit;

#[path = "app_graph/bindings.rs"]
mod bindings;
#[path = "app_graph/bindings_tests.rs"]
mod bindings_tests;
#[path = "app_graph/cycles.rs"]
mod cycles;
#[path = "app_graph/cycles_tests.rs"]
mod cycles_tests;
#[path = "app_graph/decision_parts.rs"]
mod decision_parts;
#[path = "app_graph/decisions.rs"]
mod decisions;
#[path = "app_graph/decisions_tests.rs"]
mod decisions_tests;
#[path = "app_graph/delegations.rs"]
mod delegations;
#[path = "app_graph/delegations_tests.rs"]
mod delegations_tests;
#[path = "app_graph/edges.rs"]
mod edges;
#[path = "app_graph/facts.rs"]
mod facts;
#[path = "app_graph/failure.rs"]
mod failure;
#[path = "app_graph/lcom.rs"]
mod lcom;
#[path = "app_graph/macros.rs"]
mod macros;
#[path = "app_graph/macros_tests.rs"]
mod macros_tests;
#[path = "app_graph/members.rs"]
pub(crate) mod members;
#[path = "app_graph/nodes.rs"]
mod nodes;
#[path = "app_graph/nodes_tests.rs"]
mod nodes_tests;
#[path = "app_graph/origins.rs"]
mod origins;
#[path = "app_graph/pillar_keys.rs"]
mod pillar_keys;
#[path = "app_graph/pillar_keys_tests.rs"]
mod pillar_keys_tests;
#[path = "app_graph/public_fields.rs"]
mod public_fields;
#[path = "app_graph/public_fields_tests.rs"]
mod public_fields_tests;
#[path = "app_graph/queries.rs"]
mod queries;
#[path = "app_graph/reads.rs"]
mod reads;
#[path = "app_graph/report.rs"]
mod report;
#[path = "app_graph/report_cycles.rs"]
mod report_cycles;
#[path = "app_graph/report_top.rs"]
mod report_top;
#[path = "app_graph/returns.rs"]
mod returns;
#[path = "app_graph/returns_tests.rs"]
mod returns_tests;
#[path = "app_graph/scopes.rs"]
mod scopes;
#[path = "app_graph/shapes.rs"]
mod shapes;
#[path = "app_graph/skill_tests.rs"]
mod skill_tests;
#[path = "app_graph/tea.rs"]
mod tea;
#[path = "app_graph/tea_alone.rs"]
mod tea_alone;
#[path = "app_graph/tea_past.rs"]
mod tea_past;
#[path = "app_graph/tea_paths.rs"]
mod tea_paths;
#[path = "app_graph/tea_root.rs"]
mod tea_root;
#[path = "app_graph/tea_root_known.rs"]
mod tea_root_known;
#[path = "app_graph/tea_root_scan.rs"]
mod tea_root_scan;
#[path = "app_graph/tea_root_tests.rs"]
mod tea_root_tests;
#[path = "app_graph/tea_test_paths.rs"]
mod tea_test_paths;
#[path = "app_graph/tea_tests.rs"]
mod tea_tests;
#[path = "app_graph/type_marks.rs"]
mod type_marks;
#[path = "app_graph/weight.rs"]
mod weight;
#[path = "app_graph/weight_tests.rs"]
mod weight_tests;

use edges::{Edge, EdgeKind};
use nodes::{Index, Node, Source};
use tea_test_paths::{files_in, integration};

/// The baseline of the keys.
const BASELINE: &str = "tests/graph-baseline.toml";

/// The modules of `src/` that do IO (CORE-1), each a top module or a module in one: they read or
/// write files, start processes, talk to the network or play sound. `atomic` writes the files of
/// the user, `repo` reads the files of git, and `mcp` serves the tools of the agent on its streams.
/// `text` does no IO (`core_source.rs` checks it): the programs of the clipboard run in
/// `runtime::platform::clipboard`.
const IO: [&str; 12] = [
    "runtime",
    "docs",
    "lsp",
    "agent",
    "setup",
    "session",
    "board",
    "procs",
    "telemetry",
    "atomic",
    "repo",
    "mcp",
];

/// True for a module of `IO` or a module in one.
fn does_io(module: &[String]) -> bool {
    let within = |io: &&str| {
        let parts: Vec<&str> = io.split("::").collect();
        module.len() >= parts.len() && parts.iter().zip(module).all(|(p, m)| p == m)
    };
    IO.iter().any(within)
}

/// The graph: the nodes, each edge with the place where it was first seen, the structs with
/// LCOM4 > 1 and the parts of their methods, the models of the components (COMP-1), the items of
/// the TEA keys and of the keys of the opaque modules (ADR 0048).
#[derive(Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: BTreeMap<Edge, Place>,
    pub split: Vec<(usize, Vec<Vec<String>>)>,
    pub models: BTreeSet<usize>,
    pub tea: Vec<(&'static str, Vec<Item>)>,
    pub delegations: BTreeSet<Edge>,
    pub seam: BTreeSet<usize>,
    /// The items of `core::app::query` that close the door of the seam (CORE-3), by name.
    pub closers: Vec<String>,
    /// The view or the query whose value each read reads, none for a read on another value.
    pub origins: BTreeMap<Edge, BTreeSet<Option<origins::Method>>>,
    /// Each function of the code with what it reads (`decisions.rs`).
    pub functions: Vec<decision_parts::Function>,
    /// The state of the components (`decisions::state`, ADR 0048).
    pub state: BTreeSet<usize>,
    /// The items of the keys of the opaque modules (ADR 0048): `graph_public_model_fields` and
    /// `graph_decisions_outside_owner`.
    pub opaque: Vec<(&'static str, Vec<Item>)>,
}

/// The graph of `sources`, with `tests`, the unit tests of the core and of the runtime and the
/// integration tests, for the TEA keys.
pub fn graph(sources: &[Source], tests: &[Source]) -> Graph {
    let index = Index::of(sources);
    let models = models(&index, sources);
    let found = edges::edges(&index, &models, sources);
    let parts = found
        .methods
        .iter()
        .map(|(id, methods)| (*id, lcom::parts(methods)));
    let split = parts.filter(|(_, parts)| parts.len() > 1).collect();
    let mut graph = Graph {
        nodes: index.nodes.clone(),
        edges: found.edges,
        origins: found.origins,
        functions: found.functions,
        split,
        models,
        ..Graph::default()
    };
    graph.delegations = delegations::delegations(&graph, &index, sources);
    graph.seam = tea_paths::seam_of(&graph, &index, sources);
    graph.closers = tea_paths::closers_of_the_door(&graph, &index, sources);
    graph.tea = tea::keys(&graph, &index, sources, tests);
    graph.state = decisions::state(&graph, &public_fields::closed(&index, sources));
    graph.opaque = vec![
        (
            "graph_public_model_fields",
            public_fields::public_model_fields(&graph, &index, sources),
        ),
        (
            "graph_decisions_outside_owner",
            decisions::outside_owner(&graph),
        ),
    ];
    graph
}

/// The graph of the app, with no tests: what the checks outside this file read (`parent_models`).
pub(crate) fn app() -> Graph {
    graph(&sources(), &[])
}

/// The parents of the core for the door check (COMP-11, `core_update.rs`): each model that holds a
/// model of another component in a field, with its component (`root` for the root), sorted. The
/// groups and the holders give them, so no list names a parent (#363).
pub(crate) fn parent_models(graph: &Graph) -> Vec<(String, String)> {
    let held = graph.edges.keys().filter(|e| {
        let (a, b) = (&graph.nodes[e.from], &graph.nodes[e.to]);
        e.kind == EdgeKind::Has
            && graph.models.contains(&e.from)
            && graph.models.contains(&e.to)
            && component(&a.module) != component(&b.module)
    });
    let parent = |e: &Edge| {
        let node = &graph.nodes[e.from];
        Some((component(&node.module)?.to_string(), node.name.clone()))
    };
    let found: BTreeSet<(String, String)> = held.filter_map(parent).collect();
    found.into_iter().collect()
}

/// The models: each type with a method `update`, or that a free `update` changes.
fn models(index: &Index, sources: &[Source]) -> BTreeSet<usize> {
    let of = |source: &Source| {
        let mut models = core_update::Models::default();
        visit::Visit::visit_file(&mut models, &source.tree);
        let found = models.found.into_iter();
        found
            .filter_map(|name| index.resolve(&source.module, &[name], None))
            .collect::<Vec<_>>()
    };
    sources.iter().flat_map(of).collect()
}

/// The top module of `src/` of a module: `core`, `runtime`, `text`; `crate` for `lib.rs`.
pub fn top(module: &[String]) -> &str {
    module.first().map_or("crate", String::as_str)
}

/// The component of a module of `src/core`: its top-level component, a parent (`agent`, `docs`,
/// `jobs`), a child of a pillar (`media::music` gives `music`, `crate::pillars`), or the root
/// (`app`, `ui` and `core` itself).
pub fn component(module: &[String]) -> Option<&str> {
    if top(module) != "core" {
        return None;
    }
    match module.get(1).map(String::as_str) {
        None | Some("app" | "ui") => Some("root"),
        Some(_) => pillars::component_in_core(&module[1..]),
    }
}

/// The group of a module: `core/<component>` in the core, the top module elsewhere.
pub fn group(module: &[String]) -> String {
    component(module).map_or_else(|| top(module).to_string(), |c| format!("core/{c}"))
}

/// True for an edge between two components of the core, neither of them `shared`.
fn across_components(a: &Node, b: &Node) -> bool {
    match (component(&a.module), component(&b.module)) {
        (Some(x), Some(y)) => x != y && x != "shared" && y != "shared",
        _ => false,
    }
}

/// True for the kinds `has`, `uses` and `reads`.
fn names(kind: EdgeKind) -> bool {
    kind != EdgeKind::Implements
}

/// A place in the code: a file and a line.
type Place = (String, usize);

/// An item of a key: where it is (`file:line`, empty for a struct), what it is (`A → B`, or a
/// struct), its detail (the kinds of the edges, or the parts of the methods), and its fix in one
/// sentence, empty when the fix of its key fits.
#[derive(Clone)]
pub struct Item {
    pub at: String,
    pub what: String,
    pub detail: String,
    pub fix: String,
}

impl Item {
    /// The line of the item in the message of a failed check.
    fn line(&self) -> String {
        format!("{}  {} ({})", self.at, self.what, self.detail)
            .trim_start()
            .to_string()
    }
}

/// The node `A` and the node `B` of an edge.
type Ends<'a> = dyn Fn(&Node, &Node) -> String + 'a;

/// The distinct pairs (A, B) of the edges that `keep` takes, each at the first place where an
/// edge of the pair was seen, with the fix that `fix` gives.
fn pairs(graph: &Graph, keep: &dyn Fn(&Edge, &Node, &Node) -> bool, fix: &Ends) -> Vec<Item> {
    let mut found: BTreeMap<(usize, usize), (BTreeSet<&str>, &Place)> = BTreeMap::new();
    for (edge, at) in &graph.edges {
        let (a, b) = (&graph.nodes[edge.from], &graph.nodes[edge.to]);
        if keep(edge, a, b) {
            let entry = found
                .entry((edge.from, edge.to))
                .or_insert((BTreeSet::new(), at));
            entry.0.insert(edge.kind.name());
            entry.1 = entry.1.min(at);
        }
    }
    found
        .into_iter()
        .map(|((a, b), (kinds, (file, line)))| Item {
            at: format!("{file}:{line}"),
            what: format!("{} → {}", graph.nodes[a].id(), graph.nodes[b].id()),
            detail: kinds.into_iter().collect::<Vec<_>>().join(", "),
            fix: fix(&graph.nodes[a], &graph.nodes[b]),
        })
        .collect()
}

/// The keys of the baseline, each with its items; the keys of `failure::is_information` are in the
/// report and in no gate (ADR 0048).
pub fn keys(graph: &Graph) -> Vec<(&'static str, Vec<Item>)> {
    let none = |_: &Node, _: &Node| String::new();
    let seam = |e: &Edge, a: &Node| top(&a.module) == "runtime" && graph.seam.contains(&e.to);
    let cross = pairs(
        graph,
        &|e, a, b| names(e.kind) && top(&a.module) != top(&b.module) && !seam(e, a),
        &none,
    );
    let delegates = |e: &Edge| graph.delegations.contains(e);
    let core_cross = pairs(
        graph,
        &|e, a, b| names(e.kind) && across_components(a, b) && !delegates(e),
        &none,
    );
    let split = graph.split.iter().map(|(id, parts)| {
        let parts: Vec<String> = parts
            .iter()
            .map(|part| format!("{{{}}}", part.join(", ")))
            .collect();
        Item {
            at: String::new(),
            what: graph.nodes[*id].id(),
            detail: format!("LCOM4 {}: {}", parts.len(), parts.join(" ")),
            fix: String::new(),
        }
    });
    let foreign = pairs(
        graph,
        &|e, a, b| {
            e.kind == EdgeKind::Reads
                && (top(&a.module) != top(&b.module) || across_components(a, b))
                && !delegates(e)
        },
        &none,
    );
    let to_io = pairs(
        graph,
        &|_, a, b| top(&a.module) == "core" && does_io(&b.module),
        &none,
    );
    let mut keys = vec![
        ("graph_cross_edges", cross),
        ("graph_core_cross_edges", core_cross),
        ("graph_split_structs", split.collect()),
        ("graph_foreign_reads", foreign),
        ("graph_core_to_io", to_io),
    ];
    keys.extend(graph.opaque.iter().cloned());
    keys.extend(pillar_keys::keys(graph));
    keys.extend(cycles::keys(graph));
    keys.extend(graph.tea.iter().cloned());
    keys
}

/// The paths of the source files of `src/` and of the crates of the app in `crates/`
/// (`members::MEMBERS`), without the unit tests (`*_tests.rs`), sorted by their paths in `src`
/// (`zendo_checks::in_app_src`): a move of a module to a crate changes no order of the report.
fn files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    members::folders()
        .iter()
        .for_each(|folder| core_source::sources(folder, &mut files));
    files.sort_by_cached_key(|file| zendo_checks::in_app_src(file));
    files
}

/// The source file `file`, with its module from `crate`.
fn source(file: &Path) -> Source {
    source_of(file, &fs::read_to_string(zendo_checks::at(file)).unwrap())
}

/// The source file `file` with the text `text`, with its module from `crate`.
fn source_of(file: &Path, text: &str) -> Source {
    let module = paths::module_of(file).into_iter().skip(1).collect();
    let tree = members::parse(file, text);
    Source {
        file: file.display().to_string(),
        module,
        tree,
    }
}

/// The source files of the app that are a part of the program.
fn sources() -> Vec<Source> {
    ungated(files().iter().map(|f| source(f)).collect())
}

/// The tests of the TEA keys: the files `*_tests.rs` of `src/core` (with the shared types of base)
/// and of `src/runtime`, and the integration tests, the files `*.rs` of `tests/`, sorted.
fn tests() -> Vec<Source> {
    let unit = |path: &Path| path.to_string_lossy().ends_with("_tests.rs");
    let rust = |path: &Path| path.extension().is_some_and(|x| x == "rs");
    let units = ["src/core", "crates/zendo-base/src/core", "src/runtime"]
        .map(|dir| files_in(Path::new(dir), &unit));
    let units = units.iter().flatten().map(|f| source(f));
    let programs = files_in(Path::new("tests"), &rust);
    units
        .chain(programs.iter().map(|f| integration(f)))
        .collect()
}

/// `sources` without the modules that only the unit tests declare (`#[cfg(test)] mod x;`) and
/// the modules under them.
fn ungated(sources: Vec<Source>) -> Vec<Source> {
    let gated: Vec<Vec<String>> = sources
        .iter()
        .flat_map(|source| gated(&source.tree.items, &source.module))
        .collect();
    let kept = |source: &Source| !gated.iter().any(|g| source.module.starts_with(g));
    sources.into_iter().filter(kept).collect()
}

/// The modules that `items` declare only for the unit tests, in their inline modules too.
fn gated(items: &[syn::Item], module: &[String]) -> Vec<Vec<String>> {
    let modules = items.iter().filter_map(|item| match item {
        syn::Item::Mod(declared) => Some(declared),
        _ => None,
    });
    modules
        .flat_map(|declared| {
            let child: Vec<String> = module
                .iter()
                .cloned()
                .chain([declared.ident.to_string()])
                .collect();
            match &declared.content {
                _ if core_update::of_tests(&declared.attrs) => vec![child],
                Some((_, inner)) => gated(inner, &child),
                None => Vec::new(),
            }
        })
        .collect()
}

/// `ZENDO_UPDATE_GRAPH=1` asks to write the report and the full graph.
fn updating() -> bool {
    env::var("ZENDO_UPDATE_GRAPH").is_ok_and(|v| v == "1")
}

// COMP-1, COMP-2, COMP-4, COMP-7, COMP-8, CORE-1, CORE-3 (ADR 0040, issue #223): each gating key
// of tests/graph-baseline.toml is the exact count of the graph of the app, a key with no line is
// strict at 0, and the summary, the cycles and the items of tests/app-graph.md are current
// (ADR 0047), the items of the information keys too (ADR 0048). Issue #229: the key
// `governance_exceptions` is the count of the exceptions of the governance checks.
#[test]
fn the_numbers_of_the_graph_of_the_app_only_go_down() {
    let table: toml::Table = fs::read_to_string(zendo_checks::at(BASELINE))
        .unwrap()
        .parse()
        .unwrap();
    let graph = graph(&sources(), &tests());
    let mut keys = keys(&graph);
    keys.push((COUNT, exception_items()));
    let summary = report::summary(&keys);
    let before = fs::read_to_string(zendo_checks::at("tests/app-graph.md")).unwrap_or_default();
    if updating() {
        fs::write(
            zendo_checks::at("tests/app-graph.md"),
            report::markdown(&graph, &keys),
        )
        .unwrap();
        fs::write(zendo_checks::at("tests/app-graph.dot"), report::dot(&graph)).unwrap();
        fs::write(
            zendo_checks::at("tests/app-graph-top.dot"),
            report_top::dot_top(&graph),
        )
        .unwrap();
    }
    // A type has no free code: an edge `has` or `implements` into it is a wrong resolution.
    let into_free = graph.edges.keys().filter(|edge| {
        let free = graph.nodes[edge.to].kind == nodes::Kind::Free;
        free && matches!(edge.kind, EdgeKind::Has | EdgeKind::Implements)
    });
    let wrong: Vec<String> = into_free
        .map(|edge| {
            format!(
                "{} → {}",
                graph.nodes[edge.from].id(),
                graph.nodes[edge.to].id()
            )
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "has or implements into free code: {wrong:?}"
    );
    let mut failures = failure::check(&table, &keys, &report::listed(&before));
    if !failures.is_empty() && !graph.closers.is_empty() {
        // The door of the queries is closed: each call of the runtime into it counts (CORE-3).
        let names = graph.closers.join(", ");
        failures.push(format!(
            "the door of core::app::query is closed by: {names}"
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    let written = fs::read_to_string(zendo_checks::at("tests/app-graph.md")).unwrap_or_default();
    assert_eq!(
        report::summary_of(&written),
        Some(summary.as_str()),
        "the summary of tests/app-graph.md is not the graph of the code: run again with \
         ZENDO_UPDATE_GRAPH=1"
    );
    // ADR 0047: the cycles, their sets and their cuts, are those of the code.
    assert!(
        report_cycles::section_of(&written) == Some(report_cycles::section(&graph).as_str()),
        "the section Cycles of tests/app-graph.md is not the graph of the code: run again with \
         ZENDO_UPDATE_GRAPH=1"
    );
    // ADR 0047: the items of each key, in the order of their weight, are those of the code.
    assert!(
        report::items_of(&written) == Some(report::items(&graph, &keys).as_str()),
        "the items of the keys in tests/app-graph.md are not those of the code, in the order of \
         their weight: run again with ZENDO_UPDATE_GRAPH=1"
    );
    let top_file =
        fs::read_to_string(zendo_checks::at("tests/app-graph-top.dot")).unwrap_or_default();
    assert!(
        top_file == report_top::dot_top(&graph),
        "tests/app-graph-top.dot is not the graph of the code: run again with ZENDO_UPDATE_GRAPH=1"
    );
}

/// The exceptions of the governance checks, each an item of the key `governance_exceptions`
/// (issue #229): its file, its table and name, and its end.
fn exception_items() -> Vec<Item> {
    let item = |e: &Exception| Item {
        at: e.file.clone(),
        what: format!("{}.{}", e.table, e.name),
        detail: e.end(),
        fix: String::new(),
    };
    exceptions::all().iter().map(item).collect()
}

/// The graph of fixture files, each a module (`core::app`) with its text.
fn fixture(files: &[(&str, &str)]) -> Graph {
    let source = |(module, text): &(&str, &str)| Source {
        file: format!("src/{}.rs", module.replace("::", "/")),
        module: module
            .split("::")
            .filter(|part| !part.is_empty())
            .map(str::to_string)
            .collect(),
        tree: syn::parse_file(text).unwrap(),
    };
    graph(&ungated(files.iter().map(source).collect()), &[])
}

/// The edges of `kind`, each as `A → B`, or `A → B.via` for a read.
fn edges_of(graph: &Graph, kind: EdgeKind) -> Vec<String> {
    let edges = graph.edges.keys().filter(|edge| edge.kind == kind);
    let text = |edge: &Edge| {
        let (a, b) = (graph.nodes[edge.from].id(), graph.nodes[edge.to].id());
        let via = if edge.via.is_empty() {
            String::new()
        } else {
            format!(".{}", edge.via)
        };
        format!("{a} → {b}{via}")
    };
    let mut found: Vec<String> = edges.map(text).collect();
    found.sort();
    found
}

/// The number of items of the key `name`.
fn count(graph: &Graph, name: &str) -> usize {
    keys(graph)
        .into_iter()
        .find(|(key, _)| *key == name)
        .map_or(0, |(_, items)| items.len())
}

// COMP-11 (#363): the parents of the door check are the models that hold a model of another
// component in a field, the root too; a model that holds only its own types is none.
#[test]
fn the_parents_are_the_models_that_hold_a_child() {
    let model = |name: &str, fields: &str| {
        format!(
            "pub struct {name} {{ {fields} }}\nimpl {name} {{ pub fn update(&mut self) {{}} }}\n"
        )
    };
    let graph = fixture(&[
        (
            "core::app",
            &model("App", "d: crate::core::docs::Docs, o: Own"),
        ),
        ("core::app::own", "pub struct Own;\n"),
        (
            "core::docs",
            &model("Docs", "t: crate::core::docs::storage::Storage"),
        ),
        ("core::docs::storage", &model("Storage", "n: Note")),
    ]);
    let found = parent_models(&graph);
    let want = [("docs", "Docs"), ("root", "App")].map(|(c, n)| (c.to_string(), n.to_string()));
    assert_eq!(found, want);
}

// COMP-2: a field names a type through `Option`, `Vec`, `Box`, maps and tuples: an edge `has`.
#[test]
fn a_field_type_is_an_edge_has() {
    let a = "pub struct A { b: Option<Vec<Box<crate::core::b::B>>>, \
             m: std::collections::BTreeMap<String, C>, t: (D, u8) }\n\
             pub struct C;\npub struct D;\n";
    let graph = fixture(&[("core::a", a), ("core::b", "pub struct B;\n")]);
    let has = [
        "core::a::A → core::a::C",
        "core::a::A → core::a::D",
        "core::a::A → core::b::B",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Has), has);
}

// COMP-2: a type that a method or a free function names in its signature or its body, through
// a `use` item too: an edge `uses`; `Self` and the type itself are none.
#[test]
fn a_type_in_a_signature_or_a_body_is_an_edge_uses() {
    let a = "use crate::core::b::B;\npub struct A;\npub struct C;\npub struct D;\n\
             impl A { pub fn make(&self, c: &C) -> Self { let _ = B::new(); D::default(); A } }\n\
             pub fn run() { let _ = crate::core::b::B::new(); }\n";
    let b = "pub struct B;\nimpl B { pub fn new() -> Self { B } }\n";
    let graph = fixture(&[("core::a", a), ("core::b", b)]);
    let uses = [
        "core::a::A → core::a::C",
        "core::a::A → core::a::D",
        "core::a::A → core::b::B",
        "core::a::fn → core::b::B",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Uses), uses);
}

// COMP-2: a field chain through `self` or through a parameter reads the type of each link, by
// the declared types of the fields; a field of `self` alone is no edge, and a method of a
// parameter alone is a use of its type, no read.
#[test]
fn a_field_chain_through_self_or_app_is_an_edge_reads() {
    let app = "pub struct App { pub docs: crate::core::docs::Docs }\n\
               impl App { fn n(&self) -> usize { self.docs.files.len() } }\n\
               pub fn count(app: &App) -> usize { app.docs.files.len() + app.docs.size() }\n\
               pub fn own(app: &App) -> usize { app.n() }\n";
    let docs = "pub struct Docs { pub files: Files }\npub struct Files;\n\
                impl Docs { pub fn size(&self) -> usize { 0 } }\n";
    let graph = fixture(&[("core::app", app), ("core::docs", docs)]);
    let reads = [
        "core::app::App → core::docs::Docs.files",
        "core::app::App → core::docs::Files.len",
        "core::app::fn → core::app::App.docs",
        "core::app::fn → core::docs::Docs.files",
        "core::app::fn → core::docs::Docs.size",
        "core::app::fn → core::docs::Files.len",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Reads), reads);
}

// COMP-2: a `use` item can start with a name that another `use` item of the module brings, and
// a module can re-export a type of a child module: the path names the type where it is declared.
#[test]
fn a_path_through_a_use_name_or_a_re_export_names_the_declared_type() {
    let app = "pub(crate) use crate::core::input::composer;\npub use composer::Composer;\n";
    let pane =
        "use super::Composer;\npub struct Pane { c: Composer, t: crate::core::input::Tools }\n";
    let input = "pub mod composer;\npub use tools::Tools;\nmod tools;\n";
    let graph = fixture(&[
        ("core::app", app),
        ("core::app::pane", pane),
        ("core::input", input),
        ("core::input::composer", "pub struct Composer;\n"),
        ("core::input::tools", "pub struct Tools;\n"),
    ]);
    let has = [
        "core::app::pane::Pane → core::input::composer::Composer",
        "core::app::pane::Pane → core::input::tools::Tools",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Has), has);
}

// COMP-2 (#363): a path can go through a module that another module re-exports (`pub use
// composer::chips;` of `app`): it names the type and the free code of the declared module, by a
// `use` of the name and in full.
#[test]
fn a_path_through_a_re_exported_module_names_the_declared_item() {
    let app = "pub use crate::core::input::composer::chips;\npub mod keys;\n";
    let keys = "use super::chips;\n\
                pub fn f() -> chips::Chip { let _ = chips::label(); chips::Chip }\n\
                pub fn g() { let _ = crate::core::app::chips::label(); }\n";
    let graph = fixture(&[
        ("core::app", app),
        ("core::app::keys", keys),
        ("core::input", "pub mod composer;\n"),
        ("core::input::composer", "pub mod chips;\n"),
        (
            "core::input::composer::chips",
            "pub struct Chip;\npub fn label() -> String { String::new() }\n",
        ),
    ]);
    let uses = [
        "core::app::keys::fn → core::input::composer::chips::Chip",
        "core::app::keys::fn → core::input::composer::chips::fn",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Uses), uses);
}

// COMP-1: `impl Trait for T` belongs to `T`: an edge `implements`, and the edges of its methods
// start at `T`; a trait of another crate is no node.
#[test]
fn impl_trait_for_a_type_belongs_to_the_type() {
    let a = "pub trait Show { fn show(&self) -> String; }\npub struct A;\n\
             impl Show for A { fn show(&self) -> String { crate::core::b::B::name() } }\n\
             impl std::fmt::Display for A { fn fmt(&self, f: &mut std::fmt::Formatter) \
             -> std::fmt::Result { Ok(()) } }\n";
    let b = "pub struct B;\nimpl B { pub fn name() -> String { String::new() } }\n";
    let graph = fixture(&[("core::a", a), ("core::b", b)]);
    assert_eq!(
        edges_of(&graph, EdgeKind::Implements),
        ["core::a::A → core::a::Show"]
    );
    assert_eq!(
        edges_of(&graph, EdgeKind::Uses),
        ["core::a::A → core::b::B"]
    );
}

// COMP-1: LCOM4 is 1 for methods that share a field of `self` or call each other, and 2 for two
// groups of methods; a function with no receiver does not count.
#[test]
fn lcom4_is_one_for_linked_methods_and_two_for_two_groups() {
    let one = "pub struct One { a: u8, b: u8 }\nimpl One { fn x(&self) -> u8 { self.a } \
               fn y(&self) -> u8 { self.a + self.b } fn z(&self) -> u8 { self.x() } }\n";
    let two = "pub struct Two { a: u8, b: u8 }\nimpl Two { fn x(&self) -> u8 { self.a } \
               fn y(&mut self) { self.b = 1 } fn new() -> Self { Self { a: 0, b: 0 } } }\n";
    let graph = fixture(&[("core::one", one), ("core::two", two)]);
    let split: Vec<(String, Vec<Vec<String>>)> = graph
        .split
        .iter()
        .map(|(id, parts)| (graph.nodes[*id].id(), parts.clone()))
        .collect();
    let parts = vec![vec!["x".to_string()], vec!["y".to_string()]];
    assert_eq!(split, [("core::two::Two".to_string(), parts)]);
    assert_eq!(count(&graph, "graph_split_structs"), 1);
}

// COMP-2: the groups are the module, the top module of `src/`, and in `src/core` the component:
// a top-level component, a parent, or the root.
#[test]
fn the_groups_are_the_module_the_top_module_and_the_core_component() {
    let module = |text: &str| text.split("::").map(str::to_string).collect::<Vec<_>>();
    assert_eq!(top(&module("runtime::perform")), "runtime");
    assert_eq!(top(&[]), "crate");
    assert_eq!(component(&module("core::app::conflict")), Some("root"));
    assert_eq!(component(&module("core::ui::fit")), Some("root"));
    assert_eq!(component(&module("core")), Some("root"));
    assert_eq!(component(&module("core::agent::view")), Some("agent"));
    assert_eq!(component(&module("core::screen::tips")), Some("tips"));
    // A child of a pillar is a component of its own; the rest of the pillar is its group.
    assert_eq!(component(&module("core::media")), Some("media"));
    assert_eq!(component(&module("core::media::tests")), Some("media"));
    assert_eq!(
        component(&module("core::media::attention")),
        Some("attention")
    );
    assert_eq!(
        component(&module("core::media::music::model")),
        Some("music")
    );
    assert_eq!(group(&module("core::media::music")), "core/music");
    // A child of a group in a pillar is a component of its own too. The module of a pillar with no
    // group maps to its name, but the pillar is no component: its `mod.rs` only declares modules
    // (`pillars::only_declares`), so it holds no node and no shape.
    assert_eq!(component(&module("core::screen")), Some("screen"));
    assert_eq!(component(&module("core::screen::look")), Some("look"));
    assert_eq!(
        component(&module("core::screen::look::tests")),
        Some("look")
    );
    assert_eq!(
        component(&module("core::screen::look::fonts")),
        Some("fonts")
    );
    assert_eq!(
        component(&module("core::screen::rekey::hints")),
        Some("rekey")
    );
    assert_eq!(component(&module("core::machine")), Some("machine"));
    assert_eq!(
        component(&module("core::machine::codex_trust")),
        Some("codex_trust")
    );
    assert_eq!(component(&module("runtime::perform")), None);
    assert_eq!(group(&module("core::docs::moves")), "core/docs");
    assert_eq!(group(&module("text::decor")), "text");
}

// CORE-1, COMP-2: an edge from the core into a module that does IO counts, an edge into a pure
// module does not; an edge between two components counts unless one is `shared`, and a read
// across them is a foreign read.
#[test]
fn the_keys_count_the_edges_across_the_groups() {
    let app = "pub struct App { pub docs: crate::core::docs::Docs, s: crate::core::shared::S }\n\
               pub fn run(app: &App) -> usize { let _ = crate::runtime::Cmd::Go; \
               let _ = crate::text::Line; app.docs.size() }\n";
    let docs = "pub struct Docs;\nimpl Docs { pub fn size(&self) -> usize { 0 } }\n";
    let graph = fixture(&[
        ("core::app", app),
        ("core::docs", docs),
        ("core::shared", "pub struct S;\n"),
        ("runtime", "pub enum Cmd { Go }\n"),
        ("text", "pub struct Line;\n"),
    ]);
    let lines: Vec<String> = keys(&graph)[4].1.iter().map(Item::line).collect();
    assert_eq!(
        lines,
        ["src/core/app.rs:2  core::app::fn → runtime::Cmd (uses)"]
    );
    assert_eq!(count(&graph, "graph_cross_edges"), 2, "runtime and text");
    assert_eq!(
        count(&graph, "graph_core_cross_edges"),
        2,
        "App and fn to Docs, not to S"
    );
    assert_eq!(count(&graph, "graph_foreign_reads"), 1, "fn reads Docs");
}

// COMP-1: an item of the unit tests (`#[cfg(test)]`) is no node and gives no edge, and the files
// of the unit tests (`*_tests.rs`) are not read.
#[test]
fn the_unit_tests_are_skipped() {
    let a = "pub struct A;\n#[cfg(test)]\npub struct T;\n\
             #[cfg(test)]\nmod tests { pub struct U; }\n\
             #[cfg(test)]\nimpl A { fn t(&self) -> crate::core::b::B { crate::core::b::B } }\n";
    let graph = fixture(&[("core::a", a), ("core::b", "pub struct B;\n")]);
    let ids: Vec<String> = graph.nodes.iter().map(Node::id).collect();
    assert_eq!(ids, ["core::a::A", "core::b::B"]);
    assert!(
        graph.edges.is_empty(),
        "no edge: {:?}",
        edges_of(&graph, EdgeKind::Uses)
    );
    let files = files_of_the_app();
    assert!(
        files.iter().any(|f| f == "src/core/screen/tips.rs"),
        "the sources of src/"
    );
    assert!(
        !files.iter().any(|f| f.ends_with("_tests.rs")),
        "no unit tests: {files:?}"
    );
}

/// The source files that the graph reads, by their paths from the root.
fn files_of_the_app() -> Vec<String> {
    let in_src = |f: &PathBuf| zendo_checks::in_app_src(f).display().to_string();
    files().iter().map(in_src).collect()
}

// COMP-1, TEA-2, ADR 0049: the graph reads each crate of the app in `crates/` as a module of the
// app: a split struct of the demo counts, a `crate::` path of the demo stays in the demo, and a
// path of the root into the crate of the demo is an edge.
#[test]
fn the_graph_reads_the_crates_of_the_app() {
    let plant = "use crate::core::sizes::Size;\n\
                 pub struct Split { a: u8, b: u8 }\n\
                 impl Split { pub fn one(&self) -> u8 { self.a } pub fn two(&self) -> u8 { self.b } }\n\
                 pub fn size() -> Size { Size }\n";
    let files = [
        ("crates/zendo-tea-demo/src/core/plant.rs", plant),
        (
            "crates/zendo-tea-demo/src/core/sizes.rs",
            "pub struct Size;\n",
        ),
        (
            "src/plant_root.rs",
            "pub fn start() -> zendo_tea_demo::core::plant::Split { todo!() }\n",
        ),
    ];
    let sources = files.map(|(file, text)| source_of(Path::new(file), text));
    let modules: Vec<String> = sources.iter().map(|s| s.module.join("::")).collect();
    assert_eq!(
        modules,
        [
            "tea_demo::core::plant",
            "tea_demo::core::sizes",
            "plant_root"
        ]
    );
    let graph = graph(&ungated(sources.into()), &[]);
    let split: Vec<String> = keys(&graph)
        .into_iter()
        .find(|(key, _)| *key == "graph_split_structs")
        .map(|(_, items)| items.into_iter().map(|i| i.what).collect())
        .unwrap_or_default();
    assert_eq!(split.len(), 1, "{split:?}");
    assert!(
        split[0].starts_with("tea_demo::core::plant::Split"),
        "{split:?}"
    );
    assert_eq!(
        edges_of(&graph, EdgeKind::Uses),
        [
            "plant_root::fn → tea_demo::core::plant::Split",
            "tea_demo::core::plant::fn → tea_demo::core::sizes::Size",
        ]
    );
    let read = files_of_the_app();
    assert!(
        read.iter()
            .any(|f| f.starts_with("crates/zendo-tea-demo/src/")),
        "the sources of the crate of the demo: {read:?}"
    );
}

// CORE-1: a call of a free function names the free code of its module, by its path or by a `use`
// name: the core that calls a function of a module that does IO counts.
#[test]
fn a_call_of_a_free_function_is_an_edge_uses() {
    let a = "use crate::session::plain;\n\
             pub fn run() { crate::runtime::go(); plain(); let local = 1; let _ = local; }\n";
    let graph = fixture(&[
        ("core::a", a),
        ("runtime", "pub fn go() {}\n"),
        ("session", "pub fn plain() {}\n"),
    ]);
    let uses = ["core::a::fn → runtime::fn", "core::a::fn → session::fn"];
    assert_eq!(edges_of(&graph, EdgeKind::Uses), uses);
    assert_eq!(count(&graph, "graph_core_to_io"), 2);
}

// CORE-1: `runtime::platform::clipboard` runs the programs of the clipboard, and `mcp` serves the
// tools of the agent on its streams: the core that calls them does IO; `text` does none (issue
// #229, a correction of the measure).
#[test]
fn the_clipboard_and_mcp_are_modules_that_do_io() {
    let a = "pub fn run() { crate::runtime::platform::clipboard::copy(); crate::mcp::serve(); \
             crate::text::ink::lay(); }\n";
    let graph = fixture(&[
        ("core::a", a),
        ("runtime::platform::clipboard", "pub fn copy() {}\n"),
        ("text::ink", "pub fn lay() {}\n"),
        ("mcp", "pub fn serve() {}\n"),
    ]);
    let mut found: Vec<String> = keys(&graph)
        .into_iter()
        .find(|(key, _)| *key == "graph_core_to_io")
        .map(|(_, items)| items.into_iter().map(|i| i.what).collect())
        .unwrap_or_default();
    found.sort();
    assert_eq!(
        found,
        [
            "core::a::fn → mcp::fn",
            "core::a::fn → runtime::platform::clipboard::fn"
        ]
    );
}

// COMP-2: the words of a text in a macro are no path; the paths of its tokens are.
#[test]
fn a_word_in_the_text_of_a_macro_is_no_edge() {
    let a = "pub struct Find;\n\
             pub fn ask() -> String { format!(\"open the Find panel {}\", crate::core::b::B::NAME) }\n";
    let b = "pub struct B;\nimpl B { pub const NAME: &str = \"b\"; }\n";
    let graph = fixture(&[("core::a", a), ("core::b", b)]);
    assert_eq!(
        edges_of(&graph, EdgeKind::Uses),
        ["core::a::fn → core::b::B"]
    );
}

// COMP-1: a module that only the unit tests declare (`#[cfg(test)] mod testing;`) and all under
// it are no part of the program.
#[test]
fn a_module_of_the_unit_tests_is_skipped() {
    let graph = fixture(&[
        ("", "#[cfg(test)]\npub(crate) mod testing;\npub mod a;\n"),
        ("testing", "pub struct T;\n"),
        ("testing::deep", "pub struct U;\n"),
        ("a", "pub struct A;\n#[cfg(test)]\nmod fake;\n"),
        ("a::fake", "pub struct F;\n"),
    ]);
    let ids: Vec<String> = graph.nodes.iter().map(Node::id).collect();
    assert_eq!(ids, ["a::A"]);
}

// COMP-7: a parent that gives a message to the `update` of a child model delegates, as TEA
// asks: no read; another method of the child is a read.
#[test]
fn a_call_of_update_on_a_model_is_no_read() {
    let app = "pub struct App { pub docs: crate::core::docs::Docs }\n\
               pub fn step(app: &mut App, m: crate::core::docs::Msg) { app.docs.update(m); \
               app.docs.size(); }\n";
    let docs = "pub struct Docs;\npub enum Msg { Go }\n\
                impl Docs { pub fn update(&mut self, m: Msg) {} pub fn size(&self) -> usize { 0 } }\n";
    let graph = fixture(&[("core::app", app), ("core::docs", docs)]);
    let reads = [
        "core::app::fn → core::app::App.docs",
        "core::app::fn → core::docs::Docs.size",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Reads), reads);
}

// COMP-2: a chain that a `let` binds is read through its name.
#[test]
fn a_chain_bound_by_let_is_read_through_its_name() {
    let app = "pub struct App { pub docs: crate::core::docs::Docs }\n\
               pub fn bound(app: &App) -> usize { let d = &app.docs; d.size() }\n";
    let docs = "pub struct Docs;\nimpl Docs { pub fn size(&self) -> usize { 0 } }\n";
    let graph = fixture(&[("core::app", app), ("core::docs", docs)]);
    let reads = [
        "core::app::fn → core::app::App.docs",
        "core::app::fn → core::docs::Docs.size",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Reads), reads);
}

// COMP-2: a glob, a type alias and a type that a module holds below it without a re-export name
// the declared type; a name that two modules at the same depth below declare names none, and of
// two at different depths the nearer one counts.
#[test]
fn a_glob_an_alias_and_a_type_below_name_the_declared_type() {
    let a = "use super::b::*;\npub type Held = Box<crate::core::c::C>;\n\
             pub struct A { b: B, h: Held, t: crate::core::deep::Thing, o: crate::core::two::One }\n";
    let graph = fixture(&[
        ("core::a", a),
        ("core::a::x", "use super::*;\npub struct X { a: A }\n"),
        ("core::b", "pub struct B;\n"),
        ("core::c", "pub struct C;\n"),
        ("core::deep", "mod inner;\n"),
        ("core::deep::inner", "pub struct Thing;\nmod more;\n"),
        ("core::deep::inner::more", "pub struct Thing;\n"),
        ("core::two", "mod x;\nmod y;\n"),
        ("core::two::x", "pub struct One;\n"),
        ("core::two::y", "pub struct One;\n"),
    ]);
    let has = [
        "core::a::A → core::b::B",
        "core::a::A → core::c::C",
        "core::a::A → core::deep::inner::Thing",
        "core::a::x::X → core::a::A",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Has), has);
}

/// The edges `uses` of the fixture whose module `core::a` has the text `a`, beside the modules of
/// the tests of the type aliases: the structs B, C, D, F, g::T and r::Row, the constant k::N, the
/// alias `e::T` of a tuple, and the alias `h::U` of a tuple that holds `e::T`.
fn uses_with_aliases(a: &str) -> Vec<String> {
    let files = [
        ("core::a", a),
        ("core::b", "pub struct B;\n"),
        ("core::c", "pub struct C;\n"),
        ("core::d", "pub struct D;\n"),
        ("core::e", &format!("pub type T = {HELD};\n")),
        ("core::f", "pub struct F;\n"),
        ("core::g", "pub struct T;\n"),
        (
            "core::h",
            "pub type U = (crate::core::e::T, crate::core::f::F);\n",
        ),
        ("core::r", "pub struct Row;\n"),
        ("core::k", "pub const N: usize = 1;\n"),
    ];
    edges_of(&fixture(&files), EdgeKind::Uses)
}

/// The type of the tests of the type aliases: a tuple of a path, of a `Vec` and of an `Option`.
const HELD: &str = "(crate::core::b::B, Vec<crate::core::c::C>, Option<crate::core::d::D>)";

// COMP-2, CORE-1: a type alias hides no edge. A function names the types of a tuple, of a path
// and of a generic argument the same way written out, through a local alias, through an alias
// that a `use` brings from another module, and through an alias that holds another alias.
#[test]
fn a_type_alias_names_the_types_that_it_holds() {
    let written = format!("pub fn f() -> {HELD} {{ todo!() }}\n");
    let local = format!("pub type T = {HELD};\npub fn f() -> T {{ todo!() }}\n");
    let used = "use crate::core::e::T;\npub fn f() -> T { todo!() }\n";
    let want = [
        "core::a::fn → core::b::B",
        "core::a::fn → core::c::C",
        "core::a::fn → core::d::D",
    ];
    assert_eq!(uses_with_aliases(&written), want, "written out");
    assert_eq!(uses_with_aliases(&local), want, "through a local alias");
    assert_eq!(
        uses_with_aliases(used),
        want,
        "through an alias of another module"
    );
    let nested = "use crate::core::h::U;\npub fn f() -> U { todo!() }\n";
    let with_f = [&want[..], &["core::a::fn → core::f::F"]].concat();
    assert_eq!(
        uses_with_aliases(nested),
        with_f,
        "through an alias in an alias"
    );
    let generic = "pub type V = Vec<crate::core::c::C>;\npub fn f() -> V { todo!() }\n";
    assert_eq!(
        uses_with_aliases(generic),
        ["core::a::fn → core::c::C"],
        "through an alias of a generic of std"
    );
}

// COMP-2: an alias names only the types of its own type: a lookup that meets an alias of a tuple
// stops at it, and goes on to no glob that brings a type of the same name (a `use` of the same
// name beside the alias does not compile); a type parameter of an alias names no type of the code,
// also when a type that the module sees has its name.
#[test]
fn a_type_alias_names_no_other_type() {
    let glob = "use crate::core::g::*;\npub type T = (u8, u16);\npub fn f() -> T { todo!() }\n";
    assert_eq!(uses_with_aliases(glob), Vec::<String>::new(), "a glob");
    let parameter = "use crate::core::r::Row;\npub type W<Row> = Vec<Row>;\n\
                     pub fn f() -> W<crate::core::c::C> { todo!() }\n";
    assert_eq!(
        uses_with_aliases(parameter),
        ["core::a::fn → core::c::C"],
        "a type parameter of the alias"
    );
    let boxed = "use crate::core::r::Row;\npub type W<Row> = Box<Row>;\n\
                 pub fn f() -> W<crate::core::c::C> { todo!() }\n";
    assert_eq!(
        uses_with_aliases(boxed),
        ["core::a::fn → core::c::C"],
        "a type parameter of the alias in a box"
    );
    let constant = "use crate::core::k::N;\npub type Q<const N: usize> = [crate::core::c::C; N];\n\
                    pub fn f() -> Q<2> { todo!() }\n";
    assert_eq!(
        uses_with_aliases(constant),
        ["core::a::fn → core::c::C"],
        "a constant parameter of the alias"
    );
}

// COMP-2, issue #304: a method under `#[cfg(test)]` in an `impl` of the program is a part of the
// unit tests, as a function under it is: it names nothing.
#[test]
fn a_method_of_the_unit_tests_in_an_impl_is_skipped() {
    let a = "pub struct A;\nimpl A {\n    pub fn n(&self) -> crate::core::c::C { crate::core::c::C }\n    #[cfg(test)]\n    pub fn t(&self) -> crate::core::b::B { crate::core::b::B }\n}\n";
    let graph = fixture(&[
        ("core::a", a),
        ("core::b", "pub struct B;\n"),
        ("core::c", "pub struct C;\n"),
    ]);
    assert_eq!(
        edges_of(&graph, EdgeKind::Uses),
        ["core::a::A → core::c::C"]
    );
}

// COMP-2, issue #304: a `use` of a name that is a module and a function as well
// (`use super::layout;`) names the function where the code calls it.
#[test]
fn a_use_of_a_function_named_as_a_module_names_the_function() {
    let ui = "mod find;\nmod layout;\nmod screen;\npub use screen::layout;\n";
    let find = "use super::layout;\npub fn draw() { layout(); }\n";
    let graph = fixture(&[
        ("core::ui", ui),
        ("core::ui::find", find),
        ("core::ui::layout", "pub struct Rows;\n"),
        ("core::ui::screen", "pub fn layout() {}\n"),
    ]);
    assert_eq!(
        edges_of(&graph, EdgeKind::Uses),
        ["core::ui::find::fn → core::ui::screen::fn"]
    );
}

// COMP-2, issue #304: a name that a `use` brings from another crate (`use ratatui::Frame;`)
// names no type of the code, also where a module below declares a type of that name.
#[test]
fn a_name_of_another_crate_names_no_type_below() {
    let ui = "mod frame;\nmod pane;\nuse frame::Frame as Cache;\nuse ratatui::Frame;\n";
    let pane =
        "use super::{Cache, Frame};\npub struct Held { c: Cache }\npub struct Pane { f: Frame }\n";
    let graph = fixture(&[
        ("core::ui", ui),
        ("core::ui::frame", "pub struct Frame;\n"),
        ("core::ui::pane", pane),
    ]);
    assert_eq!(
        edges_of(&graph, EdgeKind::Has),
        ["core::ui::pane::Held → core::ui::frame::Frame"]
    );
}

// COMP-2: the report lists the items of each key as `A → B (kinds)`, with no place in the code,
// so that a swap of two edges shows in its diff.
#[test]
fn the_report_lists_the_items_of_each_key() {
    let app = "pub fn run() { let _ = crate::runtime::Cmd::Go; }\n";
    let graph = fixture(&[("core::app", app), ("runtime", "pub enum Cmd { Go }\n")]);
    let text = report::markdown(&graph, &keys(&graph));
    let at = text
        .find("### `graph_core_to_io`")
        .expect("a section of the key");
    let section = &text[at..];
    assert!(
        section.contains("- `core::app::fn → runtime::Cmd` (uses)"),
        "{section}"
    );
    assert!(
        !section.contains("src/core/app.rs"),
        "no place in the code: {section}"
    );
}

// COMP-2 (issue #247): each cluster of tests/app-graph.dot is named after its module, so a new
// module adds its own cluster and changes no line of another one.
#[test]
fn a_new_module_changes_no_line_of_another_cluster() {
    let a = "pub struct A { c: crate::core::c::C }\n";
    let c = "pub struct C;\n";
    let without = report::dot(&fixture(&[("core::a", a), ("core::c", c)]));
    let with = report::dot(&fixture(&[
        ("core::a", a),
        ("core::b", "pub struct B;\n"),
        ("core::c", c),
    ]));
    let mut old = without.lines().peekable();
    let added: Vec<&str> = with
        .lines()
        .filter(|line| old.next_if_eq(line).is_none())
        .collect();
    assert_eq!(old.next(), None, "a line of the old graph changed:\n{with}");
    let cluster = [
        "  subgraph \"cluster_core::b\" {",
        "    label=\"core::b\";",
        "    \"core::b::B\" [label=\"B\"];",
        "  }",
    ];
    assert_eq!(added, cluster, "{with}");
}

// COMP-2 (issue #250): tests/app-graph-top.dot has one node per group (a top module of `src/`, or a
// component of the core) and one edge per pair of groups, labelled with its number of pairs of
// nodes; it has no cluster, so that Graphviz renders it.
#[test]
fn the_top_graph_has_a_node_per_group_and_a_counted_edge_per_pair() {
    let a = "pub struct A { c: crate::runtime::C, d: crate::runtime::D, e: crate::text::E }\n";
    let top = report_top::dot_top(&fixture(&[
        ("core::app", a),
        ("runtime", "pub struct C;\npub struct D;\n"),
        ("text", "pub struct E;\n"),
    ]));
    let lines: Vec<&str> = top.lines().collect();
    assert_eq!(lines.first(), Some(&"digraph app_top {"), "{top}");
    assert!(!top.contains("subgraph"), "no cluster: {top}");
    for edge in [
        "  \"core/root\" -> \"runtime\" [label=\"2\"];",
        "  \"core/root\" -> \"text\" [label=\"1\"];",
    ] {
        assert!(lines.contains(&edge), "{edge} in {top}");
    }
    assert_eq!(
        lines.iter().filter(|l| l.contains("->")).count(),
        2,
        "{top}"
    );
    let nodes = lines
        .iter()
        .filter(|l| l.contains("[label=") && !l.contains("->"))
        .count();
    assert_eq!(nodes, 3, "{top}");
}

// COMP-2: a module and a function with the same name (`pub use ask::{Question, ask};`): a path
// through the module names the type, and a free item is only the last name of a path; a constant
// in a field type is a use, not a part that the type has.
#[test]
fn a_free_item_is_only_the_last_name_of_a_path() {
    let graph = fixture(&[
        ("x", "mod ask;\npub use ask::{Question, ask};\n"),
        ("x::ask", "pub struct Question;\npub fn ask() {}\n"),
        (
            "core::a",
            "pub const N: usize = 2;\npub struct A { q: crate::x::Question, v: [u8; N] }\n",
        ),
    ]);
    assert_eq!(
        edges_of(&graph, EdgeKind::Has),
        ["core::a::A → x::ask::Question"]
    );
    assert_eq!(
        edges_of(&graph, EdgeKind::Uses),
        ["core::a::A → core::a::fn"]
    );
}

// COMP-2: a parameter, a `let` and a closure parameter are local names: they name no free item
// that a glob or a `use` brings.
#[test]
fn a_local_name_is_no_free_item() {
    let a = "use super::b::*;\nuse super::b::third;\n\
             pub fn run(plain: u8) -> u8 { let other = 1; let f = |third: u8| third; \
             f(plain + other) }\n";
    let b = "pub fn plain() {}\npub fn other() {}\npub fn third() {}\n";
    let graph = fixture(&[("core::a", a), ("core::b", b)]);
    assert_eq!(edges_of(&graph, EdgeKind::Uses), Vec::<String>::new());
}

/// The pairs from a node of the platform to a node of the core but its shared types, or to a node
/// of a pillar of the runtime, each once (PILLAR-18).
fn platform_names(graph: &Graph) -> BTreeSet<String> {
    let core = |module: &[String]| matches!(module, [layer, folder, ..] if layer == "core" && folder != "shared");
    graph
        .edges
        .keys()
        .filter_map(|edge| {
            let (a, b) = (&graph.nodes[edge.from], &graph.nodes[edge.to]);
            let named = core(&b.module) || pillars::pillar_of(&b.module).is_some();
            (pillars::in_platform(&a.module) && named).then(|| format!("{} → {}", a.id(), b.id()))
        })
        .collect()
}

// PILLAR-18: the crate of the platform needs only base among the crates of zendo, also for its
// tests, so the compiler refuses each path into the core, the runtime or a pillar (E0433); and the
// type graph has no pair from the platform to the core but its shared types, or to a pillar.
#[test]
fn the_platform_names_neither_the_core_nor_a_pillar() {
    let members = [
        "zendo-base",
        "zendo-core",
        "zendo-runtime",
        "zendo",
        "zendo-tea-demo",
    ];
    let needs: BTreeSet<String> = workspace::dependencies(&workspace::metadata())
        .into_iter()
        .filter(|d| d.from == "zendo-platform")
        .filter(|d| members.contains(&d.to.as_str()))
        .map(|d| d.to)
        .collect();
    assert_eq!(
        needs,
        BTreeSet::from(["zendo-base".to_string()]),
        "the platform needs only base among the crates of zendo"
    );
    let named = platform_names(&graph(&sources(), &tests()));
    assert!(
        named.is_empty(),
        "the platform names the core or a pillar (PILLAR-18): {named:#?}"
    );
}
