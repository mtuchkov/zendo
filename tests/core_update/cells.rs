//! MODEL-3: interior mutability in the models of the core. A `Cell`, a `RefCell` or a `OnceCell`
//! changes through `&self`: the counters of `&mut` (`model_changers`, `parent_doors`) do not see
//! such a change, and a draw with `&App` can make it.

use std::path::Path;

use syn::visit::Visit;

/// The folder of the view: its caches are no model.
const VIEW: &str = "src/core/ui";

/// True for a type with a cell in it.
#[derive(Default)]
struct Cells(bool);

impl<'ast> Visit<'ast> for Cells {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.0 |= path.segments.iter().any(|segment| ["Cell", "RefCell", "OnceCell"].contains(&segment.ident.to_string().as_str()));
        syn::visit::visit_path(self, path);
    }
}

fn has_a_cell(ty: &syn::Type) -> bool {
    let mut cells = Cells::default();
    cells.visit_type(ty);
    cells.0
}

/// The fields and the type aliases of one file that hold a cell.
#[derive(Default)]
struct Held(Vec<String>);

impl<'ast> Visit<'ast> for Held {
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let name = |field: &syn::Field| field.ident.as_ref().map_or("_".into(), ToString::to_string);
        self.0.extend(item.fields.iter().filter(|field| has_a_cell(&field.ty)).map(|field| format!("{}.{}", item.ident, name(field))));
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        self.0.extend(has_a_cell(&item.ty).then(|| format!("type {}", item.ident)));
    }
}

/// The cells of the text of one file: its fields and aliases, and the statics of a thread, which
/// are in a macro (`static NAME: RefCell<..>`).
pub fn of(text: &str) -> Vec<String> {
    let mut held = Held::default();
    held.visit_file(&syn::parse_file(text).unwrap());
    let statics = text.lines().filter_map(|line| line.trim().strip_prefix("pub(super) static ").or(line.trim().strip_prefix("static "))).filter(|rest| rest.contains("Cell<"));
    held.0.extend(statics.map(|rest| format!("static {}", rest.split(':').next().unwrap_or_default())));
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
