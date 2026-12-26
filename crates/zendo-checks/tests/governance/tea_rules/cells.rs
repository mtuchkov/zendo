//! MODEL-3: interior mutability in the models of the core. A `Cell`, a `RefCell`, a `OnceCell`, a
//! lock or an atomic changes through `&self`: the counters of `&mut` (`model_changers`,
//! `parent_doors`) do not see such a change, and a draw with `&App` can make it.

use std::path::Path;

use std::collections::BTreeSet;
use std::fs;
use syn::parse::ParseStream;
use syn::visit::Visit;
use syn::{parse, visit};

/// The folder of the view: its caches are no model.
const VIEW: &str = "src/core/ui";

/// The names of a cell of a thread, and of a cell that threads share: a model holds neither, and
/// a mutex or an atomic is a handle too (MODEL-2).
const CELLS: [&str; 7] = [
    "Cell", "RefCell", "OnceCell", "Mutex", "RwLock", "OnceLock", "LazyLock",
];

/// True for a type with a cell in it.
#[derive(Default)]
struct Cells(bool);

impl<'ast> Visit<'ast> for Cells {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let is_a_cell = |name: String| CELLS.contains(&name.as_str()) || name.starts_with("Atomic");
        self.0 |= path
            .segments
            .iter()
            .any(|segment| is_a_cell(segment.ident.to_string()));
        visit::visit_path(self, path);
    }
}

fn has_a_cell(ty: &syn::Type) -> bool {
    let mut cells = Cells::default();
    cells.visit_type(ty);
    cells.0
}

/// The statics of a `thread_local!`, each with its type.
struct Statics(Vec<(syn::Ident, syn::Type)>);

impl parse::Parse for Statics {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut found = Vec::new();
        while !input.is_empty() {
            input.call(syn::Attribute::parse_outer)?;
            input.parse::<syn::Visibility>()?;
            input.parse::<syn::Token![static]>()?;
            let name: syn::Ident = input.parse()?;
            input.parse::<syn::Token![:]>()?;
            found.push((name, input.parse()?));
            input.parse::<syn::Token![=]>()?;
            input.parse::<syn::Expr>()?;
            input.parse::<Option<syn::Token![;]>>()?;
        }
        Ok(Self(found))
    }
}

/// The fields, the type aliases and the statics of one file that hold a cell.
#[derive(Default)]
struct Held(Vec<String>);

impl Held {
    fn fields(&mut self, of: &syn::Ident, fields: &syn::Fields) {
        let name =
            |field: &syn::Field| field.ident.as_ref().map_or("_".into(), ToString::to_string);
        self.0.extend(
            fields
                .iter()
                .filter(|field| has_a_cell(&field.ty))
                .map(|field| format!("{of}.{}", name(field))),
        );
    }
}

impl<'ast> Visit<'ast> for Held {
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        self.fields(&item.ident, &item.fields);
    }

    // A cell in a variant of an enum: `Variant._` for a field with no name.
    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        item.variants
            .iter()
            .for_each(|variant| self.fields(&variant.ident, &variant.fields));
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        self.0
            .extend(has_a_cell(&item.ty).then(|| format!("type {}", item.ident)));
    }

    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        self.0
            .extend(has_a_cell(&item.ty).then(|| format!("static {}", item.ident)));
    }

    // The statics of a thread are in a macro, with any `pub`.
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if mac
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "thread_local")
        {
            let statics = mac.parse_body::<Statics>().unwrap().0;
            self.0.extend(
                statics
                    .iter()
                    .filter(|(_, ty)| has_a_cell(ty))
                    .map(|(name, _)| format!("static {name}")),
            );
        }
    }
}

/// The cells of the text of one file: its fields, its aliases and its statics.
pub fn of(text: &str) -> Vec<String> {
    let mut held = Held::default();
    held.visit_file(&syn::parse_file(text).unwrap());
    held.0
}

/// The cells of the core outside the view, each with its file, and the cells of the types from
/// outside the core that the model holds (B4D-4, B4D-10).
pub fn of_the_core() -> Vec<String> {
    let mut files = Vec::new();
    for core in zendo_checks::app_folders("src/core") {
        super::sources(&core, &mut files);
    }
    files.sort();
    let core: Vec<(String, String)> = files
        .iter()
        .filter(|file| !file.starts_with(VIEW))
        .map(|file| {
            (
                file.display().to_string(),
                fs::read_to_string(zendo_checks::at(file)).unwrap(),
            )
        })
        .collect();
    let mut found: Vec<String> = core
        .iter()
        .flat_map(|(file, text)| {
            of(text)
                .into_iter()
                .map(move |what| format!("{file}: {what}"))
        })
        .collect();
    // The code of zendo outside the core and the runtime, where the types of the model can come
    // from: the documents, the text, the setup, the agent, the sessions.
    let mut others = Vec::new();
    for src in zendo_checks::app_folders("src") {
        super::sources(&src, &mut others);
    }
    others.sort();
    let others: Vec<(String, String)> = others
        .iter()
        .filter(|file| {
            !["src/core", "src/runtime"]
                .iter()
                .any(|dir| zendo_checks::in_app_src(file).starts_with(dir))
        })
        .map(|file| {
            (
                file.display().to_string(),
                fs::read_to_string(zendo_checks::at(file)).unwrap(),
            )
        })
        .collect();
    found.extend(held_outside(&pairs(&core), &pairs(&others)));
    found
}

/// The files with their texts as pairs of `&str`.
fn pairs(files: &[(String, String)]) -> Vec<(&str, &str)> {
    files
        .iter()
        .map(|(file, text)| (file.as_str(), text.as_str()))
        .collect()
}

/// The module of a file of `src` from `crate`, with no `crate`: `src/text/markdown/kept.rs` is
/// `text::markdown::kept`; a file of base is the file of `src` that it stands for.
fn module_of(file: &str) -> Vec<String> {
    let file = zendo_checks::in_app_src(Path::new(file));
    let file = file.to_string_lossy();
    let rest = file.trim_start_matches("src/").trim_end_matches(".rs");
    rest.split('/')
        .filter(|part| *part != "mod")
        .map(str::to_string)
        .collect()
}

/// A type that a field names: its name, and the module where it is, from `crate`, when its path
/// or a `use` item tells it; none for a name alone that no `use` names.
struct Named {
    module: Option<Vec<String>>,
    name: String,
}

/// The names that the `use` items of a file bring, each with its path from `crate`, with no
/// `crate`; a name of another crate (`std`, `ratatui`) has none; a glob is the name `*` with its
/// module.
pub(crate) fn uses_of(file: &syn::File, module: &[String]) -> Vec<(String, Option<Vec<String>>)> {
    fn tree(prefix: &[String], tree: &syn::UseTree, out: &mut Vec<(String, Vec<String>)>) {
        let at = |name: &syn::Ident| {
            prefix
                .iter()
                .cloned()
                .chain([name.to_string()])
                .collect::<Vec<_>>()
        };
        match tree {
            syn::UseTree::Path(p) => tree_of(&at(&p.ident), &p.tree, out),
            syn::UseTree::Name(n) if n.ident == "self" => {
                out.push((prefix.last().cloned().unwrap_or_default(), prefix.to_vec()))
            }
            syn::UseTree::Name(n) => out.push((n.ident.to_string(), at(&n.ident))),
            syn::UseTree::Rename(r) => out.push((r.rename.to_string(), at(&r.ident))),
            // A glob: the name `*` with its module.
            syn::UseTree::Glob(_) => out.push(("*".to_string(), prefix.to_vec())),
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| tree_of(prefix, item, out)),
        }
    }
    fn tree_of(prefix: &[String], t: &syn::UseTree, out: &mut Vec<(String, Vec<String>)>) {
        tree(prefix, t, out);
    }
    let mut found = Vec::new();
    file.items.iter().for_each(|item| {
        if let syn::Item::Use(u) = item {
            tree(&[], &u.tree, &mut found)
        }
    });
    found
        .into_iter()
        .map(|(name, path)| (name, from_crate(&path, module)))
        .collect()
}

/// `path` from `crate`, with no `crate`, resolved from the module `module`; none for a path of
/// another crate.
fn from_crate(path: &[String], module: &[String]) -> Option<Vec<String>> {
    match path.first().map(String::as_str)? {
        "crate" => Some(path[1..].to_vec()),
        "self" => Some(module.iter().chain(&path[1..]).cloned().collect()),
        "super" => {
            let up = path.iter().take_while(|part| *part == "super").count();
            Some(
                module[..module.len().saturating_sub(up)]
                    .iter()
                    .chain(&path[up..])
                    .cloned()
                    .collect(),
            )
        }
        _ => None,
    }
}

/// The types that the fields of the structs and the enums of a file name, by the name of their
/// type: each name with its module when the path or a `use` item tells it.
fn field_types(file: &str, text: &str) -> Vec<(syn::Ident, Vec<Named>)> {
    struct Paths(Vec<Vec<String>>);
    impl<'ast> Visit<'ast> for Paths {
        fn visit_type_path(&mut self, path: &'ast syn::TypePath) {
            self.0.push(
                path.path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect(),
            );
            visit::visit_type_path(self, path);
        }
    }
    let module = module_of(file);
    let parsed = syn::parse_file(text).unwrap();
    let uses = uses_of(&parsed, &module);
    // The modules outside the core whose glob the file has: a name alone can be a type of one of
    // them, also when the core declares the name (B4D-10).
    let globs: Vec<Vec<String>> = uses
        .iter()
        .filter(|(name, _)| name == "*")
        .filter_map(|(_, module)| module.clone())
        .filter(|module| module.first().is_none_or(|first| first != "core"))
        .collect();
    let names = |fields: &mut dyn Iterator<Item = &syn::Field>| {
        let mut found = Paths(Vec::new());
        fields.for_each(|field| found.visit_type(&field.ty));
        found
            .0
            .into_iter()
            .flat_map(|path| {
                from_globs(&path, &globs)
                    .into_iter()
                    .chain(resolve(path, &uses, &module))
            })
            .collect::<Vec<_>>()
    };
    parsed
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Struct(s) => Some((s.ident.clone(), names(&mut s.fields.iter()))),
            syn::Item::Enum(e) => Some((
                e.ident.clone(),
                names(&mut e.variants.iter().flat_map(|v| v.fields.iter())),
            )),
            _ => None,
        })
        .collect()
}

/// A path of several names through one of the `globs`: `use crate::text::*;` and
/// `markdown::Live`.
fn from_globs(path: &[String], globs: &[Vec<String>]) -> Vec<Named> {
    let Some((name, middle)) = path.split_last() else {
        return Vec::new();
    };
    let at = |glob: &Vec<String>| Named {
        module: Some(glob.iter().chain(middle).cloned().collect()),
        name: name.clone(),
    };
    globs.iter().map(at).collect()
}

/// The type that the type `path` in the file of `module` names, by its `use` items `uses`; none
/// for a path of another crate.
fn resolve(
    path: Vec<String>,
    uses: &[(String, Option<Vec<String>>)],
    module: &[String],
) -> Option<Named> {
    let (name, middle) = path.split_last()?;
    let named = |module| {
        Some(Named {
            module,
            name: name.clone(),
        })
    };
    if let Some((_, full)) = uses.iter().find(|(alias, _)| Some(alias) == path.first()) {
        // A name of another crate, or a path through a module that a `use` names.
        let full = full.clone()?;
        return if middle.is_empty() {
            named(Some(full[..full.len().saturating_sub(1)].to_vec()))
        } else {
            named(Some(
                full.into_iter()
                    .chain(middle[1..].iter().cloned())
                    .collect(),
            ))
        };
    }
    match from_crate(&path, module) {
        Some(full) => named(Some(full[..full.len() - 1].to_vec())),
        None if middle.is_empty() => named(None),
        // A path of another crate: `std::cell::Cell`.
        None => None,
    }
}

/// The cells in the fields of the types of `outside` (file, text) that the model holds: a type
/// that a field of a type of `core` names, or a field of such a type, and so on. A type is known
/// by its path (B4D-10): a field type whose path or `use` item names a module outside the core is
/// the type of that module or of a module under it, which re-exports it. A name alone that no
/// `use` names is a type of the core when the core declares it (`Out`, `Threads`); in a file
/// outside the core, it is a type of the same part of the code (`text`, `docs`).
fn held_outside(core: &[(&str, &str)], outside: &[(&str, &str)]) -> Vec<String> {
    let core_types: Vec<(syn::Ident, Vec<Named>)> = core
        .iter()
        .flat_map(|(file, text)| field_types(file, text))
        .collect();
    let own: BTreeSet<String> = core_types
        .iter()
        .map(|(owner, _)| owner.to_string())
        .collect();
    // Each type outside the core: its file, its module, its name, and the types that its fields name.
    let types: Vec<(&str, Vec<String>, syn::Ident, Vec<Named>)> = outside
        .iter()
        .flat_map(|(file, text)| {
            field_types(file, text)
                .into_iter()
                .map(move |(owner, names)| (*file, module_of(file), owner, names))
        })
        .collect();
    let is = |named: &Named, from: Option<&[String]>, (module, owner): (&[String], &syn::Ident)| {
        owner == &named.name
            && match (&named.module, from) {
                (Some(hint), _) => module.starts_with(hint),
                (None, None) => !own.contains(&named.name),
                (None, Some(from)) => module.first() == from.first(),
            }
    };
    let mut held: Vec<bool> = types
        .iter()
        .map(|(_, module, owner, _)| {
            core_types
                .iter()
                .flat_map(|(_, names)| names)
                .any(|named| is(named, None, (module, owner)))
        })
        .collect();
    loop {
        let more: Vec<usize> = (0..types.len())
            .filter(|&i| {
                !held[i]
                    && (0..types.len()).any(|j| {
                        held[j]
                            && types[j].3.iter().any(|named| {
                                is(named, Some(&types[j].1), (&types[i].1, &types[i].2))
                            })
                    })
            })
            .collect();
        if more.is_empty() {
            break;
        }
        more.into_iter().for_each(|i| held[i] = true);
    }
    cells_of_held(outside, &types, &held)
}

/// The cells in the fields of the types of `outside` (file, text) whose entry of `types` (file,
/// module, name, the types of the fields) the model holds by `held`.
fn cells_of_held(
    outside: &[(&str, &str)],
    types: &[(&str, Vec<String>, syn::Ident, Vec<Named>)],
    held: &[bool],
) -> Vec<String> {
    outside
        .iter()
        .flat_map(|(file, text)| {
            let mut cells = Held::default();
            let held_here = |ident: &syn::Ident| {
                types
                    .iter()
                    .zip(held)
                    .any(|((f, _, owner, _), held)| *held && f == file && owner == ident)
            };
            for item in &syn::parse_file(text).unwrap().items {
                match item {
                    syn::Item::Struct(s) if held_here(&s.ident) => {
                        cells.fields(&s.ident, &s.fields)
                    }
                    syn::Item::Enum(e) if held_here(&e.ident) => e
                        .variants
                        .iter()
                        .for_each(|v| cells.fields(&v.ident, &v.fields)),
                    _ => {}
                }
            }
            cells
                .0
                .into_iter()
                .map(move |what| format!("{file}: {what}"))
        })
        .collect()
}

#[test]
fn a_cell_in_a_field_an_alias_or_a_static_counts() {
    // MODEL-3 (S13B-4).
    let code = "struct Held { rows: RefCell<Option<Rc<Rows>>>, used: std::cell::Cell<u64>, plain: usize, once: OnceCell<u8> }
        type Wanted = std::cell::RefCell<Set>;
        thread_local! {
            static MADE: Cell<usize> = const { Cell::new(0) };
        }";
    assert_eq!(
        of(code),
        [
            "Held.rows",
            "Held.used",
            "Held.once",
            "type Wanted",
            "static MADE"
        ]
    );
}

#[test]
fn a_cell_in_a_public_static_a_variant_a_lock_or_an_atomic_counts() {
    // MODEL-3, MODEL-2 (S13C-3): the three mutations of the review.
    let code = "thread_local! {
            /// With a comment.
            pub static M7A: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
            pub(super) static PLAIN: u8 = 0;
            static LAST: RefCell<Vec<u8>> = RefCell::new(Vec::new())
        }
        pub enum M7c { A(std::cell::RefCell<u8>), B { held: Cell<u8>, plain: u8 }, C }
        struct M7b { lock: std::sync::Mutex<u8>, count: AtomicU8, shared: Arc<RwLock<u8>>, once: OnceLock<u8> }
        static SHARED: std::sync::atomic::AtomicUsize = AtomicUsize::new(0);
        static NAME: &str = \"\";";
    assert_eq!(
        of(code),
        [
            "static M7A",
            "static LAST",
            "A._",
            "B.held",
            "M7b.lock",
            "M7b.count",
            "M7b.shared",
            "M7b.once",
            "static SHARED"
        ]
    );
}

#[test]
fn a_cell_in_a_type_from_outside_the_core_that_the_model_holds_counts() {
    // MODEL-3 (B4D-4): the model holds `Note` of `src/docs` in a `Latest<Vec<Note>>`, and `Note`
    // holds `Body`: a cell in either counts. A type that the model does not hold, a type with the
    // name of a type of the core, and a static outside the core do not.
    let core = [(
        "src/core/app/files.rs",
        "use crate::docs::notes::Note; pub struct Files { notes: Latest<Vec<Note>>, n: usize, out: Out } pub enum Out { A }",
    )];
    let outside = [
        (
            "src/docs/notes.rs",
            "pub struct Note { hash: std::sync::OnceLock<String>, body: Body } static CACHE: OnceLock<u8> = OnceLock::new();",
        ),
        (
            "src/docs/body.rs",
            "pub struct Body { seen: std::cell::Cell<bool> }",
        ),
        (
            "src/text/other.rs",
            "pub struct Worker { seq: AtomicU64 } pub struct Out { found: RefCell<u8> }",
        ),
    ];
    assert_eq!(
        held_outside(&core, &outside),
        [
            "src/docs/notes.rs: Note.hash",
            "src/docs/body.rs: Body.seen"
        ]
    );
}

#[test]
fn a_type_from_outside_the_core_with_the_name_of_a_type_of_the_core_counts() {
    // MODEL-3 (B4D-10): the probe of the review: the model holds `text::markdown::Kept`, by a full
    // path and by a `use` of its module, and the core has a `Kept` of its own; a cell in the `Kept`
    // of the text counts, and so does a cell in `ink::Row`, which a `use` names. `Threads` of the
    // sessions, which no field of the model names, does not.
    let core = [
        ("src/core/app/frozen.rs", "pub struct Kept { rows: usize }"),
        (
            "src/core/app/find_model.rs",
            "pub struct Find { rows: Option<Box<crate::text::markdown::Kept>>, threads: Threads }",
        ),
        (
            "src/core/docs/editor.rs",
            "use crate::text::markdown; use crate::text::ink::Row; pub struct Shown { kept: markdown::Kept, recaps: Vec<(u64, Vec<Row>)> } pub struct Threads;",
        ),
    ];
    let outside = [
        (
            "src/text/markdown/kept.rs",
            "pub struct Kept { probe_cell: std::cell::Cell<u8>, notes: Notes }",
        ),
        (
            "src/text/markdown/kept_notes.rs",
            "pub struct Notes { seen: std::cell::RefCell<u8> }",
        ),
        (
            "src/text/ink.rs",
            "pub struct Row { width: std::sync::OnceLock<usize> }",
        ),
        (
            "src/session/pty_io.rs",
            "pub struct Threads { alive: std::sync::atomic::AtomicBool }",
        ),
    ];
    assert_eq!(
        held_outside(&core, &outside),
        [
            "src/text/markdown/kept.rs: Kept.probe_cell",
            "src/text/markdown/kept_notes.rs: Notes.seen",
            "src/text/ink.rs: Row.width"
        ]
    );
}

#[test]
fn a_type_of_a_glob_with_the_name_of_a_type_of_the_core_counts() {
    // MODEL-3 (B4D-10, fix review): the probe of the critic: `use crate::text::markdown::*;` and a
    // field `Live`, a name that the core declares too: the cell in the `Live` of the text counts.
    let core = [
        ("src/core/app/frozen.rs", "pub struct Live { rows: usize }"),
        (
            "src/core/docs/editor/geometry.rs",
            "use crate::text::markdown::*; pub struct Geometry { live: Live }",
        ),
    ];
    let outside = [(
        "src/text/markdown/kept.rs",
        "pub struct Live { probe: std::cell::Cell<u8> }",
    )];
    assert_eq!(
        held_outside(&core, &outside),
        ["src/text/markdown/kept.rs: Live.probe"]
    );
}

#[test]
fn a_path_through_a_glob_counts() {
    // MODEL-3 (B4D-10, fix review): the probe of the critic: `use crate::text::*;` and a field of
    // the type `markdown::Live`: the cell in the `Live` of the text counts.
    let core = [
        ("src/core/app/frozen.rs", "pub struct Live { rows: usize }"),
        (
            "src/core/docs/editor/geometry.rs",
            "use crate::text::*; pub struct Geometry { live: markdown::Live }",
        ),
    ];
    let outside = [(
        "src/text/markdown/kept.rs",
        "pub struct Live { probe: std::cell::Cell<u8> }",
    )];
    assert_eq!(
        held_outside(&core, &outside),
        ["src/text/markdown/kept.rs: Live.probe"]
    );
}

// MODEL-3 (S13B-4): a `Cell` or a `RefCell` in a model changes through `&self`, where no counter of
// `&mut` sees it, and a lock or an atomic is a handle (MODEL-2). Strict: the key "model_cells"
// stays at 0 (ADR 0050).
#[test]
fn the_models_of_the_core_hold_no_cell() {
    let found = of_the_core();
    assert!(
        found.is_empty(),
        "`model_cells`: a cell in the core outside the view:\n{}",
        found.join("\n")
    );
}
