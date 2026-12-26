//! The checks of the core that ADR 0050 drops with `tests/core-baseline.toml` (12a.3): the doors
//! of the parents (COMP-11, `parent_doors`), the root functions beside a model of the root
//! (S13B-3), and the answers of a command in a `Latest` (TICKET-2). The kept checks of the model
//! are in `tea_rules`.

use std::path::{Path, PathBuf};

use crate::app_graph;
use crate::tea_rules::changers::child;
use crate::tea_rules::root::{files, included, models, root_functions};
use crate::tea_rules::tickets::names_a_ticket;
use crate::tea_rules::{parse, pillars, sources};
use std::{env, fs, iter};
use syn::visit::Visit;
use zendo_test_support::test_folder;

#[path = "core_update/doors.rs"]
mod doors;

/// The module after `core` of the component `c`: `app` for the root.
fn module_of_component(c: &str) -> Vec<String> {
    if c == "root" {
        vec!["app".to_string()]
    } else {
        pillars::module_of(c)
    }
}

/// The files of the component of the module `module` under `core`, as `child` gives them: its
/// file `x.rs` or `x/mod.rs`, the files that it includes with `#[path]`, and the files of its
/// folder `x/`. In the layout `x.rs` + `x/`, the folder that holds `x.rs` holds the files of its
/// siblings too, and they are no file of the component.
fn files_of(core: &Path, module: &[String]) -> Vec<PathBuf> {
    let Some((c, group)) = module.split_last() else {
        return Vec::new();
    };
    let folder = group.iter().fold(core.to_path_buf(), |at, m| at.join(m));
    child(group, &folder, c).1
}

// COMP-11 (#363, review F-1 of the door parents): the doors of a parent are read in the files of
// its component alone. In the layout `library.rs` + `library/`, the folder of the component holds
// its siblings too, and a struct of the same name in a sibling (`find::list::Library`) opens no
// door of the model `Library`.
#[test]
fn a_type_of_the_same_name_in_a_sibling_is_no_door() {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-door-sibling-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    let files = [
        (
            "docs/library.rs",
            "pub(crate) mod ops;\npub struct Library { open: bool }\nimpl Library { pub fn update(&mut self, msg: Msg) {} }\n",
        ),
        (
            "docs/library/ops.rs",
            "impl super::Library { pub(super) fn moved(&mut self) {} }\n",
        ),
        ("docs/find.rs", "mod list;\npub struct Find;\n"),
        (
            "docs/find/list.rs",
            "pub(super) struct Library { pub(super) recent: u8 }\nimpl Library { pub(super) fn take(&mut self) {} }\n",
        ),
    ];
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let module = ["docs".to_string(), "library".to_string()];
    let found = doors::of_these(files_of(&dir, &module), "Library");
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        found,
        [format!(
            "{}: fn moved",
            dir.join("docs/library/ops.rs").display()
        )]
    );
}

#[test]
fn the_parents_open_no_door_into_their_children() {
    // COMP-11: a parent changes a child only with a message to its `update`. The root is a parent
    // too: a field of `App` that is not private lets the view, the runtime and a test reach a
    // child. The fields of a parent that are not private, and its functions that are not private
    // and give a `&mut` or take `&mut self`, other than `update`, are the baseline `parent_doors`
    // of tests/core-baseline.toml; it only goes down.
    // The parents come from the groups and the holders of the graph of the app (#363): each model
    // that holds a model of another component. The files of the component of each parent are
    // read (`files_of`): an `impl` of a parent can be in any file of its module tree (S13C-1),
    // and a type of the same name in a sibling component (`find::list::Library`) is no parent.
    let graph = app_graph::app();
    let found: Vec<String> = app_graph::parent_models(&graph)
        .iter()
        .flat_map(|(component, parent)| {
            doors::of_these(
                files_of(Path::new("src/core"), &module_of_component(component)),
                parent,
            )
        })
        .collect();
    let text = fs::read_to_string(zendo_checks::at("tests/core-baseline.toml")).unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table["parent_doors"].as_integer().unwrap()).unwrap();
    assert_eq!(
        found.len(),
        baseline,
        "`parent_doors` in tests/core-baseline.toml is {baseline}, the code has {}:\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn a_function_of_the_unit_tests_is_no_door() {
    // COMP-11 (plan 8.3): a function that exists only in the unit tests of the crate is
    // no way into a model of the program; the same function in the program is one.
    let code = "pub struct Agent; impl Agent { #[cfg(test)] pub fn in_test(&mut self) {} pub fn sneak(&mut self) {} }";
    assert_eq!(
        doors::of(&syn::parse_file(code).unwrap(), "Agent"),
        ["fn sneak"]
    );
}

#[test]
fn a_file_of_a_model_of_the_root_holds_no_root_function() {
    // MODEL-3, COMP-2 (S13B-3): the private fields of a model are open to the module that
    // declares it and to the modules under it. A function that takes `&mut App` there can change
    // the model past its `update`, and no counter sees it: no such function is there.
    let found = beside_a_model();
    assert!(
        found.is_empty(),
        "a root function in the module of a model of the root:\n{}",
        found.join("\n")
    );
}

/// The types that a file declares.
#[derive(Default)]
struct Declared(Vec<String>);

impl<'ast> Visit<'ast> for Declared {
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        self.0.push(item.ident.to_string());
    }

    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        self.0.push(item.ident.to_string());
    }
}

/// The models of the root that `text` declares.
fn declared(text: &str, models: &[String]) -> Vec<String> {
    let mut found = Declared::default();
    found.visit_file(&syn::parse_file(text).unwrap());
    found
        .0
        .into_iter()
        .filter(|name| models.contains(name))
        .collect()
}

/// The root functions that can reach the private fields of a model of the root: those of the
/// file that declares it, and of the files that this file includes with `#[path]`.
pub fn beside_a_model() -> Vec<String> {
    let models = models();
    let read = |file: &Path| fs::read_to_string(zendo_checks::at(file)).unwrap();
    let of_a_model = |file: &PathBuf| {
        let names = declared(&read(file), &models);
        let inside: Vec<PathBuf> = iter::once(file.clone()).chain(included(file)).collect();
        let found = move |inner: PathBuf| {
            root_functions(&read(&inner))
                .into_iter()
                .map(move |name| format!("{}: fn {name}", inner.display()))
        };
        inside
            .into_iter()
            .filter(move |_| !names.is_empty())
            .flat_map(found)
            .collect::<Vec<_>>()
    };
    files().iter().flat_map(of_a_model).collect()
}

#[test]
fn a_model_of_the_root_is_declared_in_its_file() {
    // S13B-3: the file of a model declares it.
    let code = "pub struct Pointer { grab: Option<u8> }
        impl Pointer { pub fn update(&mut self, msg: Msg) {} }
        pub(crate) fn m3_root(app: &mut App) { app.pointer.grab = None; }";
    assert_eq!(declared(code, &["Pointer".to_string()]), ["Pointer"]);
}

/// The fields of a struct of the core that keep a `Ticket` outside a `Latest`, as `file: Struct.field`.
fn tickets_outside_a_latest(file: &Path) -> Vec<String> {
    struct Fields<'a>(&'a Path, Vec<String>);
    impl<'ast> Visit<'ast> for Fields<'_> {
        fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
            for field in item
                .fields
                .iter()
                .filter(|field| item.ident != "Latest" && names_a_ticket(&field.ty))
            {
                let name = field.ident.as_ref().map_or("_".into(), ToString::to_string);
                self.1
                    .push(format!("{}: {}.{name}", self.0.display(), item.ident));
            }
        }
    }
    let name = zendo_checks::in_app_src(file);
    let mut fields = Fields(&name, Vec::new());
    fields.visit_file(&parse(file));
    fields.1
}

#[test]
fn each_answer_of_a_command_goes_into_a_latest() {
    // TICKET-2 (S81-74): a field that the answer of a command fills is a `Latest`, which takes
    // only the answer of its latest request. A struct that keeps a `Ticket` outside a `Latest` is
    // here by name, with its reason; the tree keeps no ticket: its scans are matched by
    // `pending` and `watched` (TICKET-1).
    let named = [
        (
            "src/core/shared/editor_io.rs: Annotated.ticket",
            "an answer of the annotations carries the ticket of its ask; the `Latest` of the writer checks it",
        ),
        (
            "src/core/docs/editing/editor/writer_notes.rs: Asks.asked",
            "the ask that waits beside its `Latest<()>`, with the version of the text it is for",
        ),
    ];
    let mut files = Vec::new();
    for core in zendo_checks::app_folders("src/core") {
        sources(&core, &mut files);
    }
    files.sort();
    let found: Vec<String> = files
        .iter()
        .filter(|file| !file.to_string_lossy().ends_with("_tests.rs"))
        .flat_map(|file| tickets_outside_a_latest(file))
        .collect();
    let listed: Vec<String> = named
        .iter()
        .map(|(field, _)| (*field).to_string())
        .collect();
    assert_eq!(
        found, listed,
        "a field with a `Ticket` outside a `Latest` needs its reason in this list"
    );
}
