//! MODEL-3: interior mutability in the models of the core. A `Cell`, a `RefCell`, a `OnceCell`, a
//! lock or an atomic changes through `&self`: the counters of `&mut` (`model_changers`,
//! `parent_doors`) do not see such a change, and a draw with `&App` can make it.

use std::path::Path;

use syn::visit::Visit;

/// The folder of the view: its caches are no model.
const VIEW: &str = "src/core/ui";

/// The names of a cell of a thread, and of a cell that threads share: a model holds neither, and
/// a mutex or an atomic is a handle too (MODEL-2).
const CELLS: [&str; 7] = ["Cell", "RefCell", "OnceCell", "Mutex", "RwLock", "OnceLock", "LazyLock"];

/// True for a type with a cell in it.
#[derive(Default)]
struct Cells(bool);

impl<'ast> Visit<'ast> for Cells {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let is_a_cell = |name: String| CELLS.contains(&name.as_str()) || name.starts_with("Atomic");
        self.0 |= path.segments.iter().any(|segment| is_a_cell(segment.ident.to_string()));
        syn::visit::visit_path(self, path);
    }
}

fn has_a_cell(ty: &syn::Type) -> bool {
    let mut cells = Cells::default();
    cells.visit_type(ty);
    cells.0
}

/// The statics of a `thread_local!`, each with its type.
struct Statics(Vec<(syn::Ident, syn::Type)>);

impl syn::parse::Parse for Statics {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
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
        let name = |field: &syn::Field| field.ident.as_ref().map_or("_".into(), ToString::to_string);
        self.0.extend(fields.iter().filter(|field| has_a_cell(&field.ty)).map(|field| format!("{of}.{}", name(field))));
    }
}

impl<'ast> Visit<'ast> for Held {
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        self.fields(&item.ident, &item.fields);
    }

    // A cell in a variant of an enum: `Variant._` for a field with no name.
    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        item.variants.iter().for_each(|variant| self.fields(&variant.ident, &variant.fields));
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        self.0.extend(has_a_cell(&item.ty).then(|| format!("type {}", item.ident)));
    }

    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        self.0.extend(has_a_cell(&item.ty).then(|| format!("static {}", item.ident)));
    }

    // The statics of a thread are in a macro, with any `pub`.
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if mac.path.segments.last().is_some_and(|segment| segment.ident == "thread_local") {
            let statics = mac.parse_body::<Statics>().unwrap().0;
            self.0.extend(statics.iter().filter(|(_, ty)| has_a_cell(ty)).map(|(name, _)| format!("static {name}")));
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
/// outside the core that the model holds (B4D-4).
pub fn of_the_core() -> Vec<String> {
    let mut files = Vec::new();
    super::sources(Path::new("src/core"), &mut files);
    files.sort();
    let core: Vec<(&std::path::PathBuf, String)> = files.iter().filter(|file| !file.starts_with(VIEW)).map(|file| (file, std::fs::read_to_string(file).unwrap())).collect();
    let mut found: Vec<String> = core.iter().flat_map(|(file, text)| of(text).into_iter().map(move |what| format!("{}: {what}", file.display()))).collect();
    // The code of zendo outside the core and the runtime, where the types of the model can come
    // from: the documents, the text, the setup, the agent, the sessions.
    let mut others = Vec::new();
    super::sources(Path::new("src"), &mut others);
    others.sort();
    let others: Vec<(String, String)> = others.iter().filter(|file| !["src/core", "src/runtime", "src/tea_demo"].iter().any(|dir| file.starts_with(dir))).map(|file| (file.display().to_string(), std::fs::read_to_string(file).unwrap())).collect();
    let core_texts: Vec<&str> = core.iter().map(|(_, text)| text.as_str()).collect();
    let others: Vec<(&str, &str)> = others.iter().map(|(file, text)| (file.as_str(), text.as_str())).collect();
    found.extend(held_outside(&core_texts, &others));
    found
}

/// The structs and the enums of a file, each with the names of the types that its fields name.
fn field_types(text: &str) -> Vec<(syn::Ident, Vec<String>)> {
    struct Names(Vec<String>);
    impl<'ast> Visit<'ast> for Names {
        fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
            self.0.push(segment.ident.to_string());
            syn::visit::visit_path_segment(self, segment);
        }
    }
    let names = |fields: &mut dyn Iterator<Item = &syn::Field>| {
        let mut found = Names(Vec::new());
        fields.for_each(|field| found.visit_type(&field.ty));
        found.0
    };
    syn::parse_file(text).unwrap().items.iter().filter_map(|item| match item {
        syn::Item::Struct(s) => Some((s.ident.clone(), names(&mut s.fields.iter()))),
        syn::Item::Enum(e) => Some((e.ident.clone(), names(&mut e.variants.iter().flat_map(|v| v.fields.iter())))),
        _ => None,
    }).collect()
}

/// The cells in the fields of the types of `outside` (file, text) that the model holds: a type
/// that a field of a type of `core` names, or a field of such a type, and so on. A name that the
/// core declares itself is the type of the core (`Out`, `Threads`, `Side`).
fn held_outside(core: &[&str], outside: &[(&str, &str)]) -> Vec<String> {
    let core_types: Vec<(syn::Ident, Vec<String>)> = core.iter().flat_map(|text| field_types(text)).collect();
    let own: std::collections::BTreeSet<String> = core_types.iter().map(|(owner, _)| owner.to_string()).collect();
    let mut held: std::collections::BTreeSet<String> = core_types.into_iter().flat_map(|(_, names)| names).filter(|name| !own.contains(name)).collect();
    let types: Vec<(syn::Ident, Vec<String>)> = outside.iter().flat_map(|(_, text)| field_types(text)).collect();
    loop {
        let more: Vec<String> = types.iter().filter(|(owner, _)| held.contains(&owner.to_string())).flat_map(|(_, names)| names.iter()).filter(|name| !held.contains(*name) && !own.contains(*name)).cloned().collect();
        if more.is_empty() {
            break;
        }
        held.extend(more);
    }
    outside
        .iter()
        .flat_map(|(file, text)| {
            let mut cells = Held::default();
            for item in &syn::parse_file(text).unwrap().items {
                match item {
                    syn::Item::Struct(s) if held.contains(&s.ident.to_string()) => cells.fields(&s.ident, &s.fields),
                    syn::Item::Enum(e) if held.contains(&e.ident.to_string()) => e.variants.iter().for_each(|v| cells.fields(&v.ident, &v.fields)),
                    _ => {}
                }
            }
            cells.0.into_iter().map(move |what| format!("{file}: {what}"))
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
    assert_eq!(of(code), ["Held.rows", "Held.used", "Held.once", "type Wanted", "static MADE"]);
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
    assert_eq!(of(code), ["static M7A", "static LAST", "A._", "B.held", "M7b.lock", "M7b.count", "M7b.shared", "M7b.once", "static SHARED"]);
}

#[test]
fn a_cell_in_a_type_from_outside_the_core_that_the_model_holds_counts() {
    // MODEL-3 (B4D-4): the model holds `Note` of `src/docs` in a `Latest<Vec<Note>>`, and `Note`
    // holds `Body`: a cell in either counts. A type that the model does not hold, a type with the
    // name of a type of the core, and a static outside the core do not.
    let core = ["pub struct Files { notes: Latest<Vec<Note>>, n: usize, out: Out } pub enum Out { A }"];
    let outside = [
        ("src/docs/notes.rs", "pub struct Note { hash: std::sync::OnceLock<String>, body: Body } static CACHE: OnceLock<u8> = OnceLock::new();"),
        ("src/docs/body.rs", "pub struct Body { seen: std::cell::Cell<bool> }"),
        ("src/text/other.rs", "pub struct Worker { seq: AtomicU64 } pub struct Out { found: RefCell<u8> }"),
    ];
    assert_eq!(held_outside(&core, &outside), ["src/docs/notes.rs: Note.hash", "src/docs/body.rs: Body.seen"]);
}
