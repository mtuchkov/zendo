//! VIEW-1: the view only reads the model. The type pins of the entries of the view (the unit tests
//! of `core/ui`) hold the entries; this check holds the rest of the view: no function of `core/ui`,
//! called from the view or from outside it, takes or gives `&mut App`. A `pub` function of the
//! library is never dead code, so the compiler does not hold it.

use super::{of_tests, sources};
use std::fs;
use std::path::Path;
use syn::visit;
use syn::visit::Visit;

/// The folder of the view.
const VIEW: &str = "src/core/ui";

/// The functions of `text` whose signature takes or gives `&mut App`, with any lifetime and
/// inside any other type; an item of the unit tests is none.
fn mut_app_functions(text: &str) -> Vec<String> {
    #[derive(Default)]
    struct Found(Vec<String>);
    impl Found {
        fn signature(&mut self, attrs: &[syn::Attribute], sig: &syn::Signature) {
            let mut app = MutApp(false);
            app.visit_signature(sig);
            if app.0 && !of_tests(attrs) {
                self.0.push(format!("fn {}", sig.ident));
            }
        }
    }
    impl<'ast> Visit<'ast> for Found {
        fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
            if !of_tests(&item.attrs) {
                visit::visit_item_mod(self, item);
            }
        }
        fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
            self.signature(&f.attrs, &f.sig);
            visit::visit_item_fn(self, f);
        }
        fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
            self.signature(&f.attrs, &f.sig);
            visit::visit_impl_item_fn(self, f);
        }
        fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
            self.signature(&f.attrs, &f.sig);
            visit::visit_trait_item_fn(self, f);
        }
    }
    let mut found = Found::default();
    found.visit_file(&syn::parse_file(text).expect("a file of the view parses"));
    found.0
}

/// Whether a type names `&mut App`.
struct MutApp(bool);

impl<'ast> Visit<'ast> for MutApp {
    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        let app = matches!(&*reference.elem, syn::Type::Path(path)
            if path.path.segments.last().is_some_and(|last| last.ident == "App"));
        self.0 |= reference.mutability.is_some() && app;
        visit::visit_type_reference(self, reference);
    }
}

// VIEW-1 (ADR 0050): no function of the view takes `&mut App`. Strict: the key "view_takes_mut_app"
// stays at 0.
#[test]
fn the_view_takes_no_mut_app() {
    let mut files = Vec::new();
    sources(Path::new(VIEW), &mut files);
    files.sort();
    assert!(files.len() > 40, "the files of the view: {}", files.len());
    let found: Vec<String> = files
        .iter()
        .flat_map(|path| {
            let text = fs::read_to_string(zendo_checks::at(path)).unwrap();
            let items = mut_app_functions(&text);
            items
                .into_iter()
                .map(move |f| format!("{}: {f}", path.display()))
        })
        .collect();
    assert!(found.is_empty(), "`view_takes_mut_app`: {found:#?}");
}

// VIEW-1: a function with `&mut App` is found in any place of its signature and in any item that
// holds functions, also on several lines and as `pub`; a reader, another `&mut` and a unit test
// are not.
#[test]
fn a_function_of_the_view_with_mut_app_is_found() {
    for one in [
        "pub fn plant_view_pub(app: &mut App) -> bool { true }",
        "pub(crate) fn draw_list(\n    f: &mut Frame,\n    app: &mut App,\n) {\n}\n",
        "impl View { fn draw<'a>(&self, app: &'a mut crate::core::app::App) {} }",
        "trait Paint { fn paint(app: &mut App); }",
        "fn give(apps: &mut Vec<App>) -> Option<&mut App> { None }",
    ] {
        assert_eq!(mut_app_functions(one).len(), 1, "{one}");
    }
    for none in [
        "pub fn draw(f: &mut Frame, app: &App) {}",
        "fn fit(cache: &mut Cache, apps: &[App]) {}",
        "#[cfg(test)]\nfn arrange(app: &mut App) {}",
        "#[cfg(test)]\nmod tests { fn arrange(app: &mut App) {} }",
    ] {
        assert!(mut_app_functions(none).is_empty(), "{none}");
    }
}
