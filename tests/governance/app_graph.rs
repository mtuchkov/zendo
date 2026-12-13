//! The cohesion test of the app (ADR 0040, issue #223): a graph of the types of all of `src/`,
//! built from the code on each run. Its nodes are the structs, the enums and the traits, and the
//! free code of each module; its edges are `has`, `uses`, `reads` and `implements`. The numbers
//! of `tests/graph-baseline.toml` are counted on it and only go down: the components of the core
//! own their parts (COMP-1), name no parent or sibling (COMP-2), and the core does no IO through
//! the modules that do IO (CORE-1). `ZENDO_UPDATE_GRAPH=1` writes the report `tests/app-graph.md`
//! and the full graph `tests/app-graph.dot`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[path = "app_graph/edges.rs"]
mod edges;
#[path = "app_graph/lcom.rs"]
mod lcom;
#[path = "app_graph/nodes.rs"]
mod nodes;
#[path = "app_graph/report.rs"]
mod report;

use edges::{Edge, EdgeKind};
use nodes::{Index, Node, Source};

/// The baseline of the keys.
const BASELINE: &str = "tests/graph-baseline.toml";

/// The top modules of `src/` that do IO (CORE-1).
const IO: [&str; 10] = [
    "runtime",
    "docs",
    "lsp",
    "agent",
    "setup",
    "session",
    "board",
    "music",
    "procs",
    "telemetry",
];

/// The graph: the nodes, each edge with the place where it was first seen, the structs with
/// LCOM4 > 1 and the parts of their methods, and the models of the components (COMP-1).
#[derive(Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: BTreeMap<Edge, Place>,
    pub split: Vec<(usize, Vec<Vec<String>>)>,
    pub models: BTreeSet<usize>,
}

/// The graph of `sources`.
pub fn graph(sources: &[Source]) -> Graph {
    let index = Index::of(sources);
    let found = edges::edges(&index, sources);
    let parts = found
        .methods
        .iter()
        .map(|(id, methods)| (*id, lcom::parts(methods)));
    let split = parts.filter(|(_, parts)| parts.len() > 1).collect();
    let models = models(&index, sources);
    Graph {
        nodes: index.nodes,
        edges: found.edges,
        split,
        models,
    }
}

/// The models: each type with a method `update`, or that a free `update` changes.
fn models(index: &Index, sources: &[Source]) -> BTreeSet<usize> {
    let of = |source: &Source| {
        let mut models = crate::core_update::Models::default();
        syn::visit::Visit::visit_file(&mut models, &source.tree);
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
/// `jobs`), or the root (`app`, `ui`, `work` and `core` itself).
pub fn component(module: &[String]) -> Option<&str> {
    if top(module) != "core" {
        return None;
    }
    match module.get(1).map(String::as_str) {
        None | Some("app" | "ui" | "work") => Some("root"),
        Some(name) => Some(name),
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

/// The distinct pairs (A, B) of the edges that `keep` takes, each as `file:line  A → B (kinds)`
/// at the first place where an edge of the pair was seen.
fn pairs(graph: &Graph, keep: &dyn Fn(&Edge, &Node, &Node) -> bool) -> Vec<String> {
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
        .map(|((a, b), (kinds, (file, line)))| {
            let kinds: Vec<&str> = kinds.into_iter().collect();
            let (a, b) = (graph.nodes[a].id(), graph.nodes[b].id());
            format!("{file}:{line}  {a} → {b} ({})", kinds.join(", "))
        })
        .collect()
}

/// The keys of the baseline, each with its items.
pub fn keys(graph: &Graph) -> Vec<(&'static str, Vec<String>)> {
    let cross = pairs(graph, &|e, a, b| {
        names(e.kind) && top(&a.module) != top(&b.module)
    });
    let core_cross = pairs(graph, &|e, a, b| names(e.kind) && across_components(a, b));
    let split = graph.split.iter().map(|(id, parts)| {
        let parts: Vec<String> = parts.iter().map(|part| part.join(", ")).collect();
        format!("{}: {{{}}}", graph.nodes[*id].id(), parts.join("} {"))
    });
    let foreign = pairs(graph, &|e, a, b| {
        e.kind == EdgeKind::Reads && (top(&a.module) != top(&b.module) || across_components(a, b))
    });
    let to_io = pairs(graph, &|_, a, b| {
        top(&a.module) == "core" && IO.contains(&top(&b.module))
    });
    vec![
        ("graph_cross_edges", cross),
        ("graph_core_cross_edges", core_cross),
        ("graph_split_structs", split.collect()),
        ("graph_foreign_reads", foreign),
        ("graph_core_to_io", to_io),
    ]
}

/// The source files of `src/`, without the unit tests (`*_tests.rs`).
fn sources() -> Vec<Source> {
    let mut files = Vec::new();
    crate::core_source::sources(Path::new("src"), &mut files);
    files.sort();
    let source = |file: &std::path::PathBuf| {
        let module = crate::core_source::paths::module_of(file)
            .into_iter()
            .skip(1);
        let module: Vec<String> = module.filter(|_| !file.ends_with("src/lib.rs")).collect();
        let tree = crate::core_update::parse(file);
        Source {
            file: file.display().to_string(),
            module,
            tree,
        }
    };
    files.iter().map(source).collect()
}

/// `ZENDO_UPDATE_GRAPH=1` asks to write the report and the full graph.
fn updating() -> bool {
    std::env::var("ZENDO_UPDATE_GRAPH").is_ok_and(|v| v == "1")
}

// COMP-1, COMP-2, CORE-1 (ADR 0040, issue #223): each key of tests/graph-baseline.toml is the
// exact count of the graph of the app, and the summary of tests/app-graph.md is current.
#[test]
fn the_numbers_of_the_graph_of_the_app_only_go_down() {
    let graph = graph(&sources());
    let keys = keys(&graph);
    let summary = report::summary(&keys);
    if updating() {
        std::fs::write("tests/app-graph.md", report::markdown(&graph, &keys)).unwrap();
        std::fs::write("tests/app-graph.dot", report::dot(&graph)).unwrap();
    }
    for (key, items) in &keys {
        let found: Vec<(String, usize)> = items.iter().map(|item| (item.clone(), 1)).collect();
        crate::core_source::check_in(BASELINE, key, &found);
    }
    let written = std::fs::read_to_string("tests/app-graph.md").unwrap_or_default();
    assert_eq!(
        report::summary_of(&written),
        Some(summary.as_str()),
        "the summary of tests/app-graph.md is not the graph of the code: run again with \
         ZENDO_UPDATE_GRAPH=1"
    );
}

/// The graph of fixture files, each a module (`core::app`) with its text.
fn fixture(files: &[(&str, &str)]) -> Graph {
    let source = |(module, text): &(&str, &str)| Source {
        file: format!("src/{}.rs", module.replace("::", "/")),
        module: module.split("::").map(str::to_string).collect(),
        tree: syn::parse_file(text).unwrap(),
    };
    graph(&files.iter().map(source).collect::<Vec<_>>())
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
    assert_eq!(component(&module("core::tips")), Some("tips"));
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
    assert_eq!(
        keys(&graph)[4].1,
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
    let files: Vec<String> = sources().into_iter().map(|s| s.file).collect();
    assert!(
        files.iter().any(|f| f == "src/core/tips.rs"),
        "the sources of src/"
    );
    assert!(
        !files.iter().any(|f| f.ends_with("_tests.rs")),
        "no unit tests: {files:?}"
    );
}
