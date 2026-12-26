//! The checks of `core_source.rs` that see code which `rustfmt` wraps onto several lines (ADR 0040,
//! plan of issue #189, PR 4.1): a draw function that takes `&mut App`, found in the syntax tree; a
//! new name for `testing::waits`, matched across lines; and a read of the frame in a method chain,
//! with each line that starts with `.` joined to the line before it.

use syn::visit;
use syn::visit::Visit;

/// The draw functions of `text` (`draw` or `draw_*`) whose signature takes or gives `&mut App`
/// (VIEW-1), found in the syntax tree.
pub fn draws_with_mut_app(text: &str) -> usize {
    let mut draws = Draws(0);
    draws.visit_file(&syn::parse_file(text).expect("a source file of the core parses"));
    draws.0
}

/// The number of draw functions that take `&mut App`.
struct Draws(usize);

impl Draws {
    fn signature(&mut self, sig: &syn::Signature) {
        let name = sig.ident.to_string();
        let mut app = MutApp(false);
        app.visit_signature(sig);
        self.0 += usize::from((name == "draw" || name.starts_with("draw_")) && app.0);
    }
}

impl<'ast> Visit<'ast> for Draws {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.signature(&f.sig);
        visit::visit_item_fn(self, f);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.signature(&f.sig);
        visit::visit_impl_item_fn(self, f);
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.signature(&f.sig);
        visit::visit_trait_item_fn(self, f);
    }
}

/// Whether a type names `&mut App`, with any lifetime.
struct MutApp(bool);

impl<'ast> Visit<'ast> for MutApp {
    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        let app = matches!(&*reference.elem, syn::Type::Path(path) if path.path.segments.last().is_some_and(|last| last.ident == "App"));
        self.0 |= reference.mutability.is_some() && app;
        visit::visit_type_reference(self, reference);
    }
}

/// The `use` forms that give `waits` a new name (CORE-4): `::waits as`, `{waits as` and
/// `, waits as`, with any white space and line breaks between their words.
pub fn waits_renamed(text: &str) -> usize {
    let renamed = regex::Regex::new(r"(::|\{|,)\s*waits\s+as\b").unwrap();
    renamed.find_iter(text).count()
}

/// `text` with each line that starts with `.` (a link of a method chain, not a range) joined to the
/// line before it.
pub fn chains_joined(text: &str) -> String {
    let joined = text.lines().fold(Vec::<String>::new(), |mut lines, line| {
        let link = line.trim_start();
        match lines.last_mut() {
            Some(last) if link.starts_with('.') && !link.starts_with("..") => last.push_str(link),
            _ => lines.push(line.to_string()),
        }
        lines
    });
    joined.join("\n")
}

#[test]
fn a_wrapped_signature_of_a_draw_function_takes_mut_app() {
    // VIEW-1: rustfmt puts each parameter of a long signature on a line of its own.
    let wrapped = "fn draw_list(\n    f: &mut Frame,\n    app: &mut App,\n    at: At,\n) {\n}\n";
    assert_eq!(draws_with_mut_app(wrapped), 1);
    let generic = "impl View {\n    fn draw<'a>(&self, app: &'a mut App) {}\n}\n";
    assert_eq!(draws_with_mut_app(generic), 1, "a method with a lifetime");
    let reads = "fn draw(f: &mut Frame, app: &App) {}\nfn drawing(app: &mut App) {}\nfn fit(app: &mut App) {}\n";
    assert_eq!(
        draws_with_mut_app(reads),
        0,
        "a draw function that reads the app, and functions that are no draw function"
    );
}

#[test]
fn a_wrapped_use_names_waits_with_a_new_name() {
    // CORE-4: rustfmt puts each name of a long `use` group on a line of its own.
    let wrapped = "use zendo_test_support::testing::{\n    other,\n    waits as w,\n};\n";
    assert_eq!(waits_renamed(wrapped), 1);
    assert_eq!(
        waits_renamed("use zendo_test_support::testing::{\n    waits\n        as w,\n};\n"),
        1
    );
    assert_eq!(
        waits_renamed(
            "use zendo_test_support::testing::{other, waits as w};\nuse zendo_test_support::testing::waits as v;\n"
        ),
        2
    );
    assert_eq!(
        waits_renamed("let text = \"it waits as it is\";\n"),
        0,
        "a text such as \"waits as it is\" is no mark"
    );
}

#[test]
fn a_wrapped_method_chain_reads_the_frame() {
    // MOUSE-2: rustfmt puts each link of a long method chain on a line of its own.
    let chain = "let hits = self\n    .frame\n    .hits()\n    .len();\nlet range = 1\n    ..2;\n";
    assert_eq!(
        chains_joined(chain),
        "let hits = self.frame.hits().len();\nlet range = 1\n    ..2;"
    );
}
