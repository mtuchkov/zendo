//! MODEL-3: only `update` changes the model of a component of the core. A function with any
//! `pub` that gets or gives a `&mut` to a model of a component, other than its `update` (a method
//! of the model or a free function of its module with that name), and a field of a model that is
//! not private, let code outside the component change it. Their number is the
//! baseline `model_changers` of tests/core-baseline.toml during the move (ADR 0028); it only goes
//! down.

use std::path::{Path, PathBuf};

use syn::ext::IdentExt;
use syn::visit::Visit;

#[path = "core_update/cells.rs"]
mod cells;
#[path = "core_update/doors.rs"]
mod doors;
#[path = "core_update/root.rs"]
mod root;

/// The models inside the model of a component that count as models of their own, though no
/// `update` names them: the laid rows of a thread and the limit of their memory (review W52X-8).
/// `Thread` is not in the list: the view and the tests read its 12 fields that are not private,
/// and tests call its `push` (13 more changers; plan S13a, step 3).
const INNER_MODELS: [&str; 2] = ["Laid", "Memory"];

/// The files of the core that are no component: the parents and the shared types.
const NOT_COMPONENTS: [&str; 5] = ["mod", "agent", "docs", "jobs", "shared"];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") && !path.to_string_lossy().ends_with("_tests.rs") {
            out.push(path);
        }
    }
}

/// Each component of the core with its files: `src/core/<name>.rs` and the files of its folder.
fn components() -> Vec<(String, Vec<PathBuf>)> {
    let core = Path::new("src/core");
    let mut names: Vec<String> = std::fs::read_dir(core)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|x| x == "rs"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .filter(|name| !name.ends_with("_tests") && !NOT_COMPONENTS.contains(&name.as_str()))
        .collect();
    names.sort();
    // A file that a component includes with `#[path]` (`transcript_ask.rs` of `transcript`) is a
    // part of it, not a component of its own.
    let included = |name: &String| names.iter().any(|other| other != name && std::fs::read_to_string(core.join(format!("{other}.rs"))).unwrap().contains(&format!("#[path = \"{name}.rs\"]")));
    let parts: Vec<String> = names.iter().filter(|name| included(name)).cloned().collect();
    names
        .iter()
        .filter(|name| !parts.contains(name))
        .map(|name| {
            let mut files = vec![core.join(format!("{name}.rs"))];
            files.extend(parts.iter().filter(|part| std::fs::read_to_string(core.join(format!("{name}.rs"))).unwrap().contains(&format!("#[path = \"{part}.rs\"]"))).map(|part| core.join(format!("{part}.rs"))));
            if core.join(name).is_dir() {
                sources(&core.join(name), &mut files);
            }
            (name.clone(), files)
        })
        .collect()
}

/// An item that exists only in the unit tests of the crate (`#[cfg(test)]`): it is no way into a
/// model of the program (MODEL-3, COMP-11; plan 8.3).
fn of_tests(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| attr.path().is_ident("cfg") && attr.parse_args::<syn::Ident>().is_ok_and(|arg| arg == "test"))
}

fn parse(file: &Path) -> syn::File {
    syn::parse_file(&std::fs::read_to_string(file).unwrap()).unwrap()
}

fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(named) => named.path.segments.last().map(|segment| segment.ident.unraw().to_string()),
        _ => None,
    }
}

/// The model in a parameter of a free `update`: `Option<Hold>` and `Box<Hold>` hold `Hold`.
fn model_name(ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(named) = ty else { return None };
    let last = named.path.segments.last()?;
    let inner = match &last.arguments {
        syn::PathArguments::AngleBracketed(args) if ["Option", "Box"].contains(&last.ident.to_string().as_str()) => args.args.iter().find_map(|a| if let syn::GenericArgument::Type(t) = a { Some(t) } else { None }),
        _ => None,
    };
    inner.map_or_else(|| type_name(ty), model_name)
}

/// True if a parameter of the function is a message: its type is `Msg` or ends with `Msg`, with
/// or without a reference.
fn takes_a_message(signature: &syn::Signature) -> bool {
    let name = |ty: &syn::Type| match ty {
        syn::Type::Reference(reference) => type_name(&reference.elem),
        other => type_name(other),
    };
    signature.inputs.iter().any(|input| matches!(input, syn::FnArg::Typed(typed) if name(&typed.ty).is_some_and(|name| name.ends_with("Msg"))))
}

/// The models of the files: each type that has a method `update`.
#[derive(Default)]
struct Models {
    found: Vec<String>,
}

impl<'ast> Visit<'ast> for Models {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let has_update = item.items.iter().any(|inner| matches!(inner, syn::ImplItem::Fn(function) if function.sig.ident == "update"));
        self.found.extend(type_name(&item.self_ty).filter(|_| item.trait_.is_none() && has_update));
    }

    // A free `update(model: &mut Model, msg)` names its model in its first parameter.
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        let first = function.sig.inputs.first().filter(|_| function.sig.ident == "update");
        if let Some(syn::FnArg::Typed(typed)) = first
            && let syn::Type::Reference(reference) = &*typed.ty
            && reference.mutability.is_some()
        {
            self.found.extend(model_name(&reference.elem));
        }
    }
}

/// True if a type gives a `&mut` to a model, alone or inside a different type: `&mut Board`,
/// `Option<&mut Board>`, `&mut [Tile]`.
struct ToAModel<'m> {
    models: &'m [String],
    /// `Self` is a model in the `impl` of a model, and can be one in a trait.
    self_is_a_model: bool,
    behind_mut: usize,
    found: bool,
}

impl<'ast> Visit<'ast> for ToAModel<'_> {
    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        let mutable = usize::from(reference.mutability.is_some());
        self.behind_mut += mutable;
        syn::visit::visit_type_reference(self, reference);
        self.behind_mut -= mutable;
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let name = path.segments.last().map(|segment| segment.ident.unraw().to_string()).unwrap_or_default();
        let is_a_model = self.models.contains(&name) || (name == "Self" && self.self_is_a_model);
        self.found |= self.behind_mut > 0 && is_a_model;
        syn::visit::visit_path(self, path);
    }
}

/// The functions and the fields of a component that let code outside its file change a model.
struct Changers<'m> {
    models: &'m [String],
    found: Vec<String>,
    /// A method of a trait can be called where the trait is seen, with no `pub` of its own.
    in_a_trait: bool,
    /// In the own `impl` of a model: the place of `update`.
    in_a_model: bool,
    /// In any `impl` block.
    in_an_impl: bool,
    /// The file is in the folder of its component: its parent module is in the component.
    in_folder: bool,
    /// The module of the component: only code under it is inside the component.
    home: Vec<String>,
    self_is_a_model: bool,
}

impl Changers<'_> {
    fn changes_a_model(&self, signature: &syn::Signature) -> bool {
        let mut to_a_model = ToAModel { models: self.models, self_is_a_model: self.self_is_a_model, behind_mut: 0, found: false };
        for input in &signature.inputs {
            match input {
                syn::FnArg::Receiver(receiver) => to_a_model.visit_type(&receiver.ty),
                syn::FnArg::Typed(typed) => to_a_model.visit_type(&typed.ty),
            }
        }
        // A `&mut` to a model that the function gives back opens the model as well.
        if let syn::ReturnType::Type(_, ty) = &signature.output {
            to_a_model.visit_type(ty);
        }
        to_a_model.found
    }

    /// The visibility lets code outside the component reach it: any `pub` but `pub(super)` in
    /// a file of the folder of the component, whose parent module is the component itself.
    fn outside(&self, visibility: &syn::Visibility) -> bool {
        match visibility {
            syn::Visibility::Inherited => false,
            syn::Visibility::Restricted(r) if self.in_folder && (r.path.is_ident("super") || r.path.is_ident("self")) => false,
            // `pub(in crate::core::<component>)`: only the component sees it.
            syn::Visibility::Restricted(r) => {
                let path: Vec<String> = r.path.segments.iter().map(|segment| segment.ident.to_string()).collect();
                !path.starts_with(&self.home)
            }
            _ => true,
        }
    }

    fn check(&mut self, visibility: &syn::Visibility, signature: &syn::Signature) {
        let reachable = self.in_a_trait || self.outside(visibility);
        // The `update` of a model, as a method or as a free function of its component: the name
        // is the convention, and a function with any other name counts, whatever it takes. A
        // free `update` takes the message of the model as well (S13C-6).
        let is_the_update = signature.ident == "update" && (self.in_a_model || (!self.in_an_impl && takes_a_message(signature)));
        if reachable && !is_the_update && self.changes_a_model(signature) {
            self.found.push(format!("fn {}", signature.ident));
        }
    }
}

impl<'ast> Visit<'ast> for Changers<'_> {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let of_a_model = type_name(&item.self_ty).is_some_and(|name| self.models.contains(&name));
        let outer = (self.in_a_trait, self.in_a_model, self.self_is_a_model, self.in_an_impl);
        (self.in_a_trait, self.in_a_model, self.self_is_a_model, self.in_an_impl) = (item.trait_.is_some(), item.trait_.is_none() && of_a_model, of_a_model, true);
        syn::visit::visit_item_impl(self, item);
        (self.in_a_trait, self.in_a_model, self.self_is_a_model, self.in_an_impl) = outer;
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        let outer = (self.in_a_trait, self.self_is_a_model);
        (self.in_a_trait, self.self_is_a_model) = (true, true);
        syn::visit::visit_item_trait(self, item);
        (self.in_a_trait, self.self_is_a_model) = outer;
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        if !of_tests(&function.attrs) {
            self.check(&function.vis, &function.sig);
        }
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        if !of_tests(&function.attrs) {
            self.check(&function.vis, &function.sig);
        }
    }

    fn visit_trait_item_fn(&mut self, function: &'ast syn::TraitItemFn) {
        self.check(&syn::Visibility::Inherited, &function.sig);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let open: Vec<&syn::Field> = item.fields.iter().filter(|field| self.outside(&field.vis)).collect();
        if self.models.iter().any(|model| item.ident == model) {
            self.found.extend(open.iter().map(|_| format!("a field of {} that is not private", item.ident)));
        }
    }
}

/// The functions and the fields in `file` that let code outside its component change a model.
fn changers_of(file: &Path, models: &[String], home: Vec<String>, in_folder: bool) -> Vec<String> {
    let mut changers = Changers { models, found: Vec::new(), in_a_trait: false, in_a_model: false, in_an_impl: false, in_folder, home, self_is_a_model: false };
    changers.visit_file(&parse(file));
    changers.found
}

#[test]
fn only_update_changes_the_model() {
    let mut found: Vec<(String, Vec<String>)> = Vec::new();
    let mut of_the_components: Vec<String> = Vec::new();
    for (component, files) in components() {
        let mut models = Models::default();
        files.iter().for_each(|file| models.visit_file(&parse(file)));
        let inner = root::changed_in(&files).into_iter().filter(|name| INNER_MODELS.contains(&name.as_str()) && !models.found.contains(name));
        models.found.extend(inner.collect::<Vec<_>>());
        let home = vec!["crate".to_string(), "core".to_string(), component.clone()];
        found.extend(files.iter().map(|file| (file.display().to_string(), changers_of(file, &models.found, home.clone(), file != &Path::new("src/core").join(format!("{component}.rs"))))));
        of_the_components.extend(models.found);
    }
    // The models of the root (`src/core/app`, `src/core/work`) are no components of their own
    // files: the root functions around them are the code outside.
    let models: Vec<String> = root::models().into_iter().chain(of_the_components).collect();
    // A file that a module includes is inside it, and `pub(super)` there stays in the module:
    // but not when the module holds root functions, which are the code outside (S13B-3).
    let inside = |files: &[PathBuf]| !files.iter().any(|file| !root::root_functions(&std::fs::read_to_string(file).unwrap()).is_empty());
    let of_the_root = root::modules().into_iter().flat_map(|(home, files)| {
        let inside = inside(&files);
        files.into_iter().enumerate().map(move |(n, file)| (home.clone(), n > 0 && inside, file))
    });
    found.extend(of_the_root.map(|(home, in_folder, file)| (file.display().to_string(), changers_of(&file, &models, home, in_folder))));
    found.retain(|(_, what)| !what.is_empty());
    let text = std::fs::read_to_string("tests/core-baseline.toml").unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table["model_changers"].as_integer().unwrap()).unwrap();
    let total: usize = found.iter().map(|(_, what)| what.len()).sum();
    let list: Vec<String> = found.iter().map(|(path, what)| format!("{:4} {path}: {}", what.len(), what.join(", "))).collect();
    assert_eq!(total, baseline, "`model_changers` in tests/core-baseline.toml is {baseline}, the code has {total}:\n{}", list.join("\n"));
}

#[test]
fn the_parents_open_no_door_into_their_children() {
    // COMP-11: a parent changes a child only with a message to its `update`. The root is a parent
    // too: a field of `App` that is not private lets the view, the runtime and a test reach a
    // child. The fields of a parent that are not private, and its functions that are not private
    // and give a `&mut` or take `&mut self`, other than `update`, are the baseline `parent_doors`
    // of tests/core-baseline.toml; it only goes down.
    // Each file of the core is read for each parent: an `impl` of a parent can be in any file of
    // its module tree (S13C-1).
    let found: Vec<String> = ["App", "Agent", "Docs", "Jobs", "ChatPane"].into_iter().flat_map(|parent| doors::of_the_files(Path::new("src/core"), parent)).collect();
    let text = std::fs::read_to_string("tests/core-baseline.toml").unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table["parent_doors"].as_integer().unwrap()).unwrap();
    assert_eq!(found.len(), baseline, "`parent_doors` in tests/core-baseline.toml is {baseline}, the code has {}:\n{}", found.len(), found.join("\n"));
}

#[test]
fn a_function_of_a_model_with_another_name_than_update_is_a_changer() {
    // MODEL-3 (S13B-2): a message as the only parameter exempts no function; the name `update`
    // does, on the model and as a free function of its module.
    let code = "pub struct Pointer; pub enum Msg {} impl Pointer { pub fn update(&mut self, _m: Msg) {} pub fn m8_sneak(&mut self, _m: Msg) {} pub fn tree_update(&mut self, _m: Msg) {} fn own(&mut self) {} } pub fn update(_p: &mut Pointer, _m: Msg) {}";
    let models = vec!["Pointer".to_string()];
    let mut changers = Changers { models: &models, found: Vec::new(), in_a_trait: false, in_a_model: false, in_an_impl: false, in_folder: false, home: vec!["crate".into(), "core".into(), "app".into(), "pointer".into()], self_is_a_model: false };
    changers.visit_file(&syn::parse_file(code).unwrap());
    assert_eq!(changers.found, ["fn m8_sneak", "fn tree_update"]);
}

#[test]
fn a_function_of_the_unit_tests_is_no_changer_and_no_door() {
    // MODEL-3, COMP-11 (plan 8.3): a function that exists only in the unit tests of the crate is
    // no way into a model of the program; the same function in the program is one.
    let code = "pub struct Pointer; impl Pointer { #[cfg(test)] pub fn in_test(&mut self) {} pub fn sneak(&mut self) {} }";
    let models = vec!["Pointer".to_string()];
    let mut changers = Changers { models: &models, found: Vec::new(), in_a_trait: false, in_a_model: false, in_an_impl: false, in_folder: false, home: vec!["crate".into(), "core".into(), "app".into(), "pointer".into()], self_is_a_model: false };
    changers.visit_file(&syn::parse_file(code).unwrap());
    assert_eq!(changers.found, ["fn sneak"]);
    let code = "pub struct Agent; impl Agent { #[cfg(test)] pub fn in_test(&mut self) {} pub fn sneak(&mut self) {} }";
    assert_eq!(doors::of(&syn::parse_file(code).unwrap(), "Agent"), ["fn sneak"]);
}

#[test]
fn a_free_update_with_no_message_is_a_changer() {
    // MODEL-3 (S13C-6): the mutation of the review, a second `update` beside `Pointer::update`
    // that takes the model and no message.
    let code = "pub struct Pointer; impl Pointer { pub fn update(&mut self, _m: Msg) {} } pub fn update(p: &mut Pointer) {} pub mod tree { pub fn update(p: &mut super::Pointer, m: &TreeMsg) {} }";
    let models = vec!["Pointer".to_string()];
    let mut changers = Changers { models: &models, found: Vec::new(), in_a_trait: false, in_a_model: false, in_an_impl: false, in_folder: false, home: vec!["crate".into(), "core".into(), "app".into(), "pointer".into()], self_is_a_model: false };
    changers.visit_file(&syn::parse_file(code).unwrap());
    assert_eq!(changers.found, ["fn update"]);
}

#[test]
fn the_models_of_the_core_hold_no_cell() {
    // MODEL-3 (S13B-4): a `Cell` or a `RefCell` in a model changes through `&self`, where no
    // counter of `&mut` sees it. The ones of the core outside the view are the baseline
    // `model_cells` of tests/core-baseline.toml; it only goes down.
    let found = cells::of_the_core();
    let text = std::fs::read_to_string("tests/core-baseline.toml").unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table["model_cells"].as_integer().unwrap()).unwrap();
    assert_eq!(found.len(), baseline, "`model_cells` in tests/core-baseline.toml is {baseline}, the code has {}:\n{}", found.len(), found.join("\n"));
}

#[test]
fn a_file_of_a_model_of_the_root_holds_no_root_function() {
    // MODEL-3, COMP-2 (S13B-3): the private fields of a model are open to the module that
    // declares it and to the modules under it. A function that takes `&mut App` there can change
    // the model past its `update`, and no counter sees it: no such function is there.
    let found = root::beside_a_model();
    assert!(found.is_empty(), "a root function in the module of a model of the root:\n{}", found.join("\n"));
}

/// The fields of a struct of the core that keep a `Ticket` outside a `Latest`, as `file: Struct.field`.
fn tickets_outside_a_latest(file: &Path) -> Vec<String> {
    struct Fields<'a>(&'a Path, Vec<String>);
    impl<'ast> Visit<'ast> for Fields<'_> {
        fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
            let names_a_ticket = |ty: &syn::Type| {
                let mut found = TicketIn(false);
                found.visit_type(ty);
                found.0
            };
            for field in item.fields.iter().filter(|field| item.ident != "Latest" && names_a_ticket(&field.ty)) {
                let name = field.ident.as_ref().map_or("_".into(), ToString::to_string);
                self.1.push(format!("{}: {}.{name}", self.0.display(), item.ident));
            }
        }
    }
    struct TicketIn(bool);
    impl<'ast> Visit<'ast> for TicketIn {
        fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
            // A `Latest<…>` holds its own ticket: the type inside it does not count.
            if segment.ident == "Latest" {
                return;
            }
            self.0 |= segment.ident == "Ticket";
            syn::visit::visit_path_segment(self, segment);
        }
    }
    let mut fields = Fields(file, Vec::new());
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
        ("src/core/docs/loads.rs: Loads._", "the load that waited when each write was asked: no answer goes into it, it names the load whose answer a write makes old"),
        ("src/core/editor/geometry_notes.rs: Annotated.ticket", "an answer of the annotations carries the ticket of its ask; the `Latest` of the writer checks it"),
        ("src/core/editor/writer_notes.rs: Asks.asked", "the ask that waits beside its `Latest<()>`, with the version of the text it is for"),
    ];
    let mut files = Vec::new();
    sources(Path::new("src/core"), &mut files);
    files.sort();
    let found: Vec<String> = files.iter().filter(|file| !file.to_string_lossy().ends_with("_tests.rs")).flat_map(|file| tickets_outside_a_latest(file)).collect();
    let listed: Vec<String> = named.iter().map(|(field, _)| (*field).to_string()).collect();
    assert_eq!(found, listed, "a field with a `Ticket` outside a `Latest` needs its reason in this list");
}

/// The messages that the runtime sends as the answer of a command or the news of a service: each
/// `Msg::Name` in the files that do the commands.
fn answers_of_the_runtime() -> Vec<String> {
    let mut names: Vec<String> = ["src/runtime/perform.rs", "src/runtime/perform_files.rs", "src/runtime/perform_backup.rs", "src/runtime/guard.rs", "src/runtime/writer.rs", "src/runtime/services.rs"]
        .iter()
        .flat_map(|file| {
            let text = std::fs::read_to_string(file).unwrap();
            text.split("Msg::").skip(1).filter_map(|rest| rest.split(|c: char| !c.is_ascii_alphanumeric()).next().filter(|name| name.starts_with(|c: char| c.is_ascii_uppercase())).map(str::to_string)).collect::<Vec<_>>()
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The variants of `Msg` that carry a ticket: the core takes their answer only for its latest
/// request (TICKET-1, TICKET-2).
fn ticketed_messages() -> Vec<String> {
    let file = parse(Path::new("src/core/app/msg.rs"));
    let mut names = Vec::new();
    for item in &file.items {
        let syn::Item::Enum(e) = item else { continue };
        if e.ident != "Msg" {
            continue;
        }
        names.extend(e.variants.iter().filter(|v| v.fields.iter().any(|f| f.ident.as_ref().is_some_and(|i| i == "ticket"))).map(|v| v.ident.to_string()));
    }
    names
}

#[test]
fn each_answer_of_the_runtime_has_a_ticket_or_a_reason() {
    // TICKET-1, TICKET-2 (S81-74): an answer that a newer request can overtake carries a ticket,
    // and its field takes only the latest one; each other answer of the runtime is named here with
    // the reason why no older answer can take the place of a newer one.
    let event = "the news of a service, not the answer of a request";
    let change = "the end of a change that the core asked for: each is applied once";
    let once = "asked once, at the start or by one key: no second request overtakes it";
    let keyed = "matched by the key that it names: an answer for another key does not fill the field";
    let ordered = "a whole state that the next one replaces, in the order of the lane";
    let named: [(&str, &str); 42] = [
        ("Agent", event), ("ApiAnswer", keyed), ("ApiChecked", once), ("ApiFound", once), ("Backup", change), ("Board", event),
        ("Clipboard", once), ("CommandFailed", change), ("ConfigSet", change), ("DeltaTold", keyed), ("DiffFailed", keyed), ("Diffed", keyed),
        ("DiskSeen", ordered), ("Dropped", once), ("FileDone", change), ("FilesListed", keyed), ("FilesMarked", ordered), ("FindMeta", ordered),
        ("FoldersListed", keyed), ("FontSet", change), ("FontsSeen", once), ("Found", "matched by the `seq` of the search of the find panel (TICKET-1)"), ("Highlighted", keyed), ("KeysWritten", change),
        ("MusicOutput", event), ("NoteOutside", keyed), ("NotePlaced", change), ("NoteWritten", change), ("OpenedOutside", change), ("RecapInput", keyed),
        ("Screens", event), ("StateLoaded", once), ("StopRefused", change), ("StructureLoaded", ordered), ("TermFailed", change), ("Terms", event),
        ("TipsLoaded", once), ("TreeScanned", "matched by the `pending` and `watched` of the tree (TICKET-1)"), ("WasRead", once), ("WorktreeDiff", keyed), ("WritesEnded", change), ("Wrote", change),
    ];
    let ticketed = ticketed_messages();
    let without: Vec<String> = answers_of_the_runtime().into_iter().filter(|name| !ticketed.contains(name)).collect();
    let listed: Vec<String> = named.iter().map(|(name, _)| (*name).to_string()).collect();
    assert_eq!(without, listed, "an answer of the runtime with no ticket needs its reason in this list");
}
