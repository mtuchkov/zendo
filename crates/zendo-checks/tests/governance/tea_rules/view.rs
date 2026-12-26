//! VIEW-1: the view only reads the model. The type pins of the entries of the view (the unit tests
//! of `core/ui`) hold the entries; this check holds the rest: no function of `core/ui`, called
//! from the view or from outside it, and no draw function (`draw`, `draw_*`) of the rest of the
//! core, takes or gives `&mut App`, also as `&mut Self` of an `impl App` in any place of the
//! signature (`&mut self`, `self: &mut Self`, `this: &mut Self`, the result). `App` by another
//! name is an item itself in each file that the check reads: a `use … App as X` rename, and a type
//! alias that names `App`. A `pub` function of the library is never dead code, so the compiler does
//! not hold it. Only an item of the unit tests (`cfg(test)`) is no part of the view: an item under
//! the feature `testing` is in the library.

use super::{CORE, sources};
use std::fs;
use std::mem;
use std::path::{Path, PathBuf};
use syn::visit;
use syn::visit::Visit;

/// The folder of the view.
const VIEW: &str = "src/core/ui";

/// True for an item of the unit tests alone: `#[cfg(test)]`.
fn unit_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .meta
                .require_list()
                .is_ok_and(|list| list.tokens.to_string().replace(' ', "") == "test")
    })
}

/// The functions of `text` whose signature takes or gives `&mut App`, with any lifetime and
/// inside any other type, or takes `&mut self` in an `impl` of `App`; with `draws_only`, only the
/// draw functions (`draw`, `draw_*`). An item of the unit tests is none.
fn mut_app_functions(text: &str, draws_only: bool) -> Vec<String> {
    struct Found {
        found: Vec<String>,
        in_app: bool,
        draws_only: bool,
    }
    impl Found {
        fn signature(&mut self, attrs: &[syn::Attribute], sig: &syn::Signature) {
            let mut app = MutApp {
                self_is_app: self.in_app,
                found: false,
            };
            app.visit_signature(sig);
            let name = sig.ident.to_string();
            let draw = name == "draw" || name.starts_with("draw_");
            let changes = app.found;
            if changes && (draw || !self.draws_only) && !unit_test(attrs) {
                self.found.push(format!("fn {name}"));
            }
        }
    }
    impl<'ast> Visit<'ast> for Found {
        fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
            if !unit_test(&item.attrs) {
                visit::visit_item_mod(self, item);
            }
        }
        fn visit_item_impl(&mut self, block: &'ast syn::ItemImpl) {
            let app = matches!(&*block.self_ty, syn::Type::Path(p)
                if p.path.segments.last().is_some_and(|last| last.ident == "App"));
            let outer = mem::replace(&mut self.in_app, app);
            if !unit_test(&block.attrs) {
                visit::visit_item_impl(self, block);
            }
            self.in_app = outer;
        }
        // `App` by another name would pass for no model: a rename or an alias of it is an item.
        fn visit_use_rename(&mut self, rename: &'ast syn::UseRename) {
            if rename.ident == "App" {
                self.found.push(format!("use App as {}", rename.rename));
            }
        }
        fn visit_item_type(&mut self, alias: &'ast syn::ItemType) {
            let mut named = NamesApp(false);
            named.visit_type(&alias.ty);
            if named.0 && !unit_test(&alias.attrs) {
                self.found.push(format!("type {} names `App`", alias.ident));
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
    let mut found = Found {
        found: Vec::new(),
        in_app: false,
        draws_only,
    };
    found.visit_file(&syn::parse_file(text).expect("a file of the core parses"));
    found.found
}

/// Whether a signature names `&mut App` anywhere, or `&mut Self` in an `impl App` (`&mut self`,
/// `self: &mut Self`, `this: &mut Self`, a `&mut Self` in the result).
struct MutApp {
    self_is_app: bool,
    found: bool,
}

impl<'ast> Visit<'ast> for MutApp {
    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        let app = matches!(&*reference.elem, syn::Type::Path(path)
            if path.path.segments.last().is_some_and(|last| last.ident == "App"
                || (self.self_is_app && last.ident == "Self")));
        self.found |= reference.mutability.is_some() && app;
        visit::visit_type_reference(self, reference);
    }
}

/// Whether a type names `App` anywhere.
struct NamesApp(bool);

impl<'ast> Visit<'ast> for NamesApp {
    fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
        self.0 |= segment.ident == "App";
        visit::visit_path_segment(self, segment);
    }
}

/// The files of the core, base too, but the unit tests, each with whether it is of the view.
fn files() -> Vec<(PathBuf, bool)> {
    let mut files = Vec::new();
    CORE.iter()
        .for_each(|folder| sources(Path::new(folder), &mut files));
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let view = path.starts_with(VIEW);
            (path, view)
        })
        .collect()
}

// VIEW-1 (ADR 0050): no function of the view, and no draw function of the core, takes `&mut App`.
// Strict: the key "view_takes_mut_app" stays at 0.
#[test]
fn the_view_takes_no_mut_app() {
    let files = files();
    let views = files.iter().filter(|(_, view)| *view).count();
    assert!(
        views > 40 && files.len() > views,
        "the files of the core: {}",
        files.len()
    );
    let found: Vec<String> = files
        .iter()
        .flat_map(|(path, view)| {
            let text = fs::read_to_string(zendo_checks::at(path)).unwrap();
            let items = mut_app_functions(&text, !view);
            items
                .into_iter()
                .map(move |f| format!("{}: {f}", path.display()))
        })
        .collect();
    assert!(found.is_empty(), "`view_takes_mut_app`: {found:#?}");
}

// VIEW-1: a function with `&mut App` is found in any place of its signature and in any item that
// holds functions, also on several lines, as `pub`, as `&mut Self` of an `impl App` (a receiver, a
// parameter `this`, the result), and under the feature `testing`; a rename or an alias of `App` is
// an item; a reader, another `&mut`, `&self` of an `impl App`, and a unit test are not.
// Outside the view only a draw function counts.
#[test]
fn a_function_of_the_view_with_mut_app_is_found() {
    for one in [
        "pub fn plant_view_pub(app: &mut App) -> bool { true }",
        "pub(crate) fn draw_list(\n    f: &mut Frame,\n    app: &mut App,\n) {\n}\n",
        "impl View { fn draw<'a>(&self, app: &'a mut crate::core::app::App) {} }",
        "trait Paint { fn paint(app: &mut App); }",
        "fn give(apps: &mut Vec<App>) -> Option<&mut App> { None }",
        "impl app::App { pub fn plant_view_self(&mut self) -> bool { true } }",
        "impl App { fn plant(self: &mut Self) {} }",
        "#[cfg(any(test, feature = \"testing\"))]\npub fn plant_view_hook(app: &mut app::App) {}",
        "impl app::App { pub fn plant_view_this(this: &mut Self) -> bool { true } }",
        "impl App { fn give(&self) -> Option<&mut Self> { None } }",
        "use crate::core::app::App as Model;",
        "type Model = crate::core::app::App;",
        "type Models<'a> = Vec<&'a mut App>;",
    ] {
        assert_eq!(mut_app_functions(one, false).len(), 1, "{one}");
    }
    for none in [
        "pub fn draw(f: &mut Frame, app: &App) {}",
        "fn fit(cache: &mut Cache, apps: &[App]) {}",
        "impl App { fn reads(&self) -> bool { true } }",
        "impl Cache { fn clear(&mut self) {} }",
        "#[cfg(test)]\nfn arrange(app: &mut App) {}",
        "#[cfg(test)]\nmod tests { fn arrange(app: &mut App) {} }",
    ] {
        assert!(mut_app_functions(none, false).is_empty(), "{none}");
    }
    assert_eq!(
        mut_app_functions("pub fn draw_plant(app: &mut App) -> bool { true }", true).len(),
        1,
        "a draw function outside the view"
    );
    assert!(
        mut_app_functions("pub fn fit(app: &mut App) {}", true).is_empty(),
        "a function of the root that is no draw function"
    );
}
