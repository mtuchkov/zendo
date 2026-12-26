//! Tests of the lookup of a path in code (`Index::resolve`): a path whose last name is a module and
//! an item of its parent as well names the item, as the `use` form of the same case does since
//! issue #304 (issue #254).

use super::edges::EdgeKind;
use super::nodes::{Index, Source, inner_path, self_path};
use super::tea_tests::pairs_of;
use super::{edges_of, fixture};

/// `atomic` declares the module `update` and brings its function `update` with a `use`, as
/// `src/atomic.rs` does; `atomic::update` holds a type too.
const ATOMIC: [(&str, &str); 2] = [
    ("atomic", "mod update;\npub use update::update;\n"),
    (
        "atomic::update",
        "pub struct Held;\npub fn update() {}\npub fn inner() {}\n",
    ),
];

/// The sources of the modules `files`, each a module (`setup::doctor`) with its text.
fn sources(files: &[(&str, &str)]) -> Vec<Source> {
    let source = |(module, text): &(&str, &str)| Source {
        file: format!("src/{}.rs", module.replace("::", "/")),
        module: module.split("::").map(str::to_string).collect(),
        tree: syn::parse_file(text).unwrap(),
    };
    files.iter().map(source).collect()
}

/// The node that `path`, as the code of `module` writes it, names among `files`.
fn resolved(files: &[(&str, &str)], module: &str, path: &str) -> Option<String> {
    let sources = sources(files);
    let index = Index::of(&sources);
    let module: Vec<String> = module.split("::").map(str::to_string).collect();
    let path: Vec<String> = path.split("::").map(str::to_string).collect();
    let found = index.resolve(&module, &path, None);
    found.map(|id| index.nodes[id].id())
}

/// `ATOMIC` with `more`.
fn with_atomic<'a>(more: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    ATOMIC.iter().copied().chain(more.iter().copied()).collect()
}

// COMP-2, issue #254: a call `atomic::update(..)`, whose last name is a module and a
// function that its parent brings, names the function, through `crate` and through a `use` of
// the parent; the cross edge counts in `graph_cross_edges`.
#[test]
fn a_call_of_a_function_named_as_a_module_names_the_function() {
    let setup = "use crate::atomic;\npub fn save() { atomic::update(); }\n";
    let main = "pub fn run() { crate::atomic::update(); }\n";
    let files = with_atomic(&[("setup", setup), ("main", main)]);
    let graph = fixture(&files);
    let uses = [
        "main::fn → atomic::update::fn",
        "setup::fn → atomic::update::fn",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Uses), uses);
    let pairs = pairs_of(&graph, "graph_cross_edges");
    assert!(
        pairs.contains(&"main::fn → atomic::update::fn (uses)".to_string()),
        "{pairs:?}"
    );
}

// COMP-2, issue #254: a function that the parent declares itself with the name of its child
// module (`mod notes;` and `pub fn notes()` in `setup::doctor`) is the free code of the parent.
#[test]
fn a_function_of_the_parent_named_as_its_module_is_its_free_code() {
    let doctor = "mod notes;\npub fn notes() {}\n";
    let files = [
        ("setup::doctor", doctor),
        ("setup::doctor::notes", "pub fn move_notes() {}\n"),
    ];
    let found = resolved(&files, "main", "crate::setup::doctor::notes");
    assert_eq!(found.as_deref(), Some("setup::doctor::fn"));
}

// COMP-2, issue #254: a path past the module (`atomic::update::inner(..)`, `atomic::update::Held`)
// still names an item of the module.
#[test]
fn a_path_into_the_module_names_its_items() {
    let files = with_atomic(&[]);
    let inner = resolved(&files, "setup", "crate::atomic::update::inner");
    assert_eq!(inner.as_deref(), Some("atomic::update::fn"));
    let held = resolved(&files, "setup", "crate::atomic::update::Held");
    assert_eq!(held.as_deref(), Some("atomic::update::Held"));
}

// COMP-2, issue #254: a `use` of the function (issue #304) or of its parent under another name
// keeps the lookup.
#[test]
fn a_use_of_the_function_or_its_parent_names_the_function() {
    let setup = "use crate::atomic::update;\n";
    let files = with_atomic(&[("setup", setup), ("runtime", "use crate::atomic as at;\n")]);
    let by_name = resolved(&files, "setup", "update");
    assert_eq!(by_name.as_deref(), Some("atomic::update::fn"));
    let by_parent = resolved(&files, "runtime", "at::update");
    assert_eq!(by_parent.as_deref(), Some("atomic::update::fn"));
}

// COMP-2, issue #254: a constant or a unit struct of the parent with the name of a module of it
// is the item where the code names it, as a function is.
#[test]
fn a_constant_or_a_unit_struct_named_as_a_module_is_the_item() {
    let limits = "mod size;\nmod unit;\npub const size: usize = 1;\npub struct unit;\n";
    let files = [
        ("limits", limits),
        ("limits::size", "pub struct Size;\n"),
        ("limits::unit", "pub struct Unit;\n"),
    ];
    let constant = resolved(&files, "setup", "crate::limits::size");
    assert_eq!(constant.as_deref(), Some("limits::fn"));
    let unit = resolved(&files, "setup", "crate::limits::unit");
    assert_eq!(unit.as_deref(), Some("limits::unit"));
}

// COMP-2, issue #254: a path that ends at `self` or `super` names no item, also where the parent
// of that module has an item with its name (`atomic::update`); `crate` alone has no name to look
// up.
#[test]
fn a_keyword_at_the_end_names_no_item() {
    let deep = [
        ("atomic::update::deep", "mod deeper;\n"),
        ("atomic::update::deep::deeper", ""),
    ];
    let files = with_atomic(&deep);
    assert_eq!(resolved(&files, "atomic::update", "self"), None);
    assert_eq!(resolved(&files, "atomic::update::deep", "super"), None);
    let up = resolved(&files, "atomic::update::deep::deeper", "super::super");
    assert_eq!(up, None);
}

// COMP-2, issue #254: the receiver `self` in a method of a type of `atomic::update` gives no edge
// to the function `update` of its parent.
#[test]
fn the_receiver_self_gives_no_edge() {
    let update = "pub struct Held { x: u8 }\npub fn update() {}\n\
                  impl Held { pub fn get(&self) -> u8 { self.x } }\n";
    let graph = fixture(&[("atomic", ATOMIC[0].1), ("atomic::update", update)]);
    assert_eq!(edges_of(&graph, EdgeKind::Uses), Vec::<String>::new());
}

// COMP-2, issue #254: a restricted visibility (`pub(in crate::a::b)`) of a constant of an `impl`
// or of an item in a body names no item, also where `a` has an item `b`.
#[test]
fn a_visibility_path_gives_no_edge() {
    let c = "pub struct S;\n\
             impl S {\n    pub(in crate::a::b) const X: u8 = 0;\n    \
             pub fn f() { pub(in crate::a::b) fn inner() {} }\n}\n";
    let graph = fixture(&[
        ("a", "mod b;\npub fn b() {}\n"),
        ("a::b", "mod c;\n"),
        ("a::b::c", c),
    ]);
    assert_eq!(edges_of(&graph, EdgeKind::Uses), Vec::<String>::new());
}

// D-R1-2: a field of `App` that keeps a pillar (`shown::Kept<Docs>`) holds the pillar, as a `Box`
// does, so a read through it is a read of the pillar; the methods of an `impl Kept<Docs>` block
// are those of `Kept`.
#[test]
fn a_kept_pillar_is_the_pillar_for_a_field_and_itself_for_an_impl() {
    let ty: syn::Type = syn::parse_str("shown::Kept<docs::Docs>").unwrap();
    let boxed: syn::Type = syn::parse_str("&mut Box<Agent>").unwrap();
    assert_eq!(inner_path(&ty), Some(vec!["docs".into(), "Docs".into()]));
    assert_eq!(inner_path(&boxed), Some(vec!["Agent".into()]));
    assert_eq!(self_path(&ty), Some(vec!["shown".into(), "Kept".into()]));
    assert_eq!(self_path(&boxed), Some(vec!["Agent".into()]));
}
