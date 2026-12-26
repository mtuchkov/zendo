//! VIEW-1: the view only reads the model. The type pins of the entries of the view (the unit tests
//! of `core/ui`) hold the entries; this check holds the rest. No function of `core/ui`, called
//! from the view or from outside it, and no draw function (`draw`, `draw_*`) of the rest of the
//! core, gives `&mut App` in its signature: a `&mut App` in any place, a `&mut Self` of an
//! `impl App` in any place (`&mut self`, `self: &mut Self`, `this: &mut Self`, the result), or
//! `BorrowMut`, `AsMut` or `DerefMut` of `App` in a parameter, a bound or a where clause. In each
//! file that the check reads, an impl whose type or bounds give `&mut App` (`impl T for &mut App`)
//! is an item, and so is `App` by another name: a `use … App as X` rename, a type alias, and an
//! associated type that names `App`. A `pub` function of the library is never dead code, so the
//! compiler does not hold it. Only an item of the unit tests (`cfg(test)`) is no part of the view:
//! an item under the feature `testing` is in the library. These syntax checks hold the forms that
//! they name; the graph of the app holds the rest until it goes (ADR 0050).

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

/// What `text` holds against VIEW-1: each function whose signature (its parameters, its result, its
/// generics and its where clause) gives `&mut App` (see `MutApp`), with `draws_only` only the draw
/// functions (`draw`, `draw_*`); and in any case each impl whose type or bounds give `&mut App`
/// (`impl Trait for &mut App`), each associated type that names `App`, and each `use … App as X`
/// rename or type alias that names `App`. An item of the unit tests is none.
fn mut_app_functions(text: &str, draws_only: bool) -> Vec<String> {
    let mut found = Found {
        found: Vec::new(),
        in_app: false,
        draws_only,
    };
    found.visit_file(&syn::parse_file(text).expect("a file of the core parses"));
    found.found
}

/// The visit of `mut_app_functions`.
struct Found {
    found: Vec<String>,
    /// In an impl whose type is `App`: there `Self` is `App`.
    in_app: bool,
    draws_only: bool,
}

impl Found {
    fn mut_app(&self) -> MutApp {
        MutApp {
            self_is_app: self.in_app,
            found: false,
        }
    }

    fn signature(&mut self, attrs: &[syn::Attribute], sig: &syn::Signature) {
        let mut app = self.mut_app();
        app.visit_signature(sig);
        let name = sig.ident.to_string();
        let draw = name == "draw" || name.starts_with("draw_");
        if app.found && (draw || !self.draws_only) && !unit_test(attrs) {
            self.found.push(format!("fn {name}"));
        }
    }

    /// An associated type, an alias or a rename named `name` whose type `ty` names `App`.
    fn other_name(&mut self, attrs: &[syn::Attribute], name: &syn::Ident, ty: Option<&syn::Type>) {
        let mut named = NamesApp(false);
        ty.into_iter().for_each(|ty| named.visit_type(ty));
        if named.0 && !unit_test(attrs) {
            self.found.push(format!("type {name} names `App`"));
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
        if unit_test(&block.attrs) {
            return;
        }
        let app = matches!(&*block.self_ty, syn::Type::Path(p)
            if p.path.segments.last().is_some_and(|last| last.ident == "App"));
        let outer = mem::replace(&mut self.in_app, app);
        let mut gives = self.mut_app();
        gives.visit_type(&block.self_ty);
        gives.visit_generics(&block.generics);
        if gives.found {
            self.found.push("an impl for `&mut App`".to_string());
        }
        visit::visit_item_impl(self, block);
        self.in_app = outer;
    }

    // `App` by another name would pass for no model: a rename, an alias or an associated type that
    // names it is an item.
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        if !unit_test(&item.attrs) {
            visit::visit_item_use(self, item);
        }
    }

    fn visit_use_rename(&mut self, rename: &'ast syn::UseRename) {
        if rename.ident == "App" {
            self.found.push(format!("use App as {}", rename.rename));
        }
    }

    fn visit_item_type(&mut self, alias: &'ast syn::ItemType) {
        self.other_name(&alias.attrs, &alias.ident, Some(&alias.ty));
    }

    fn visit_impl_item_type(&mut self, alias: &'ast syn::ImplItemType) {
        self.other_name(&alias.attrs, &alias.ident, Some(&alias.ty));
    }

    fn visit_trait_item_type(&mut self, alias: &'ast syn::TraitItemType) {
        let ty = alias.default.as_ref().map(|(_, ty)| ty);
        self.other_name(&alias.attrs, &alias.ident, ty);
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

/// The traits that give a `&mut` to their argument or their `Target`.
const MUT_TRAITS: [&str; 3] = ["BorrowMut", "AsMut", "DerefMut"];

/// Whether a signature, a type or generics give `&mut App`: a `&mut App` anywhere, a `&mut Self` in
/// an `impl App` (`&mut self`, `self: &mut Self`, `this: &mut Self`, the result), or a trait of
/// `MUT_TRAITS` whose arguments name `App` (`impl BorrowMut<App>`, `T: AsMut<App>`,
/// `D: DerefMut<Target = App>`), in a parameter, a bound or a where clause.
struct MutApp {
    self_is_app: bool,
    found: bool,
}

impl MutApp {
    fn is_app(&self, ident: &syn::Ident) -> bool {
        ident == "App" || (self.self_is_app && ident == "Self")
    }
}

impl<'ast> Visit<'ast> for MutApp {
    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        let app = matches!(&*reference.elem, syn::Type::Path(path)
            if path.path.segments.last().is_some_and(|last| self.is_app(&last.ident)));
        self.found |= reference.mutability.is_some() && app;
        visit::visit_type_reference(self, reference);
    }

    fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
        if MUT_TRAITS.iter().any(|t| segment.ident == t) {
            let mut named = NamesApp(false);
            named.visit_path_arguments(&segment.arguments);
            self.found |= named.0 || (self.self_is_app && names_self(&segment.arguments));
        }
        visit::visit_path_segment(self, segment);
    }
}

/// Whether path arguments name `Self`.
fn names_self(arguments: &syn::PathArguments) -> bool {
    struct Named(bool);
    impl<'ast> Visit<'ast> for Named {
        fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
            self.0 |= segment.ident == "Self";
            visit::visit_path_segment(self, segment);
        }
    }
    let mut named = Named(false);
    named.visit_path_arguments(arguments);
    named.0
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
// parameter `this`, the result), as `BorrowMut`, `AsMut` or `DerefMut` of `App` (a parameter, a
// bound, a where clause), and under the feature `testing`; an impl for `&mut App` or with such a
// bound, and a rename, an alias or an associated type of `App` are items; a reader, another `&mut`, `&self` of an `impl App`, and a unit test are not.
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
        "pub trait Viewer { type M; }\nimpl Viewer for PlantView { type M = app::App; }",
        "pub trait Viewer { type M = App; }",
        "pub trait PlantView { fn plant_view_ref(self) -> bool; }\nimpl PlantView for &mut app::App { fn plant_view_ref(self) -> bool { true } }",
        "pub fn plant_view_borrow(mut m: impl BorrowMut<app::App>) -> bool { true }",
        "pub fn plant(m: &mut impl AsMut<App>) {}",
        "pub fn plant<D: DerefMut<Target = App>>(d: D) {}",
        "pub fn plant<D>(d: D) where D: std::borrow::BorrowMut<App> {}",
        "impl<T: AsMut<App>> Paint for T { fn paint(&self) {} }",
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
