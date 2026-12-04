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

/// The cells of the core outside the view, each with its file.
pub fn of_the_core() -> Vec<String> {
    let mut files = Vec::new();
    super::sources(Path::new("src/core"), &mut files);
    files.sort();
    let outside = files.iter().filter(|file| !file.starts_with(VIEW));
    outside.flat_map(|file| of(&std::fs::read_to_string(file).unwrap()).into_iter().map(move |what| format!("{}: {what}", file.display()))).collect()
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
