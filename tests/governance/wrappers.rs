//! Issue #304, COMP-2, COMP-5: the root builds the message and the command of the docs group with
//! its constructors, `Msg::docs` and `Cmd::docs`, so that each level names only its own child.
//! No code outside the two constructors writes `Msg::Docs(docs::News::..)` or
//! `Cmd::Docs(docs::Cmd::..)`; a pattern may, for a pattern has no constructor. And no file has
//! a glob import: a glob hides the edges of the graph of the app, and clippy `wildcard_imports`,
//! also with `warn-on-all-wildcard-imports`, does not lint the code that is built for tests: the
//! unit tests (`use super::*`) and the programs of `tests/` (`use common::*`).

use std::collections::BTreeMap;
use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::short_paths::macro_arguments;
use std::{fs, mem};
use syn::visit;

/// The names of `path`.
fn names(path: &syn::Path) -> Vec<String> {
    path.segments.iter().map(|s| s.ident.to_string()).collect()
}

/// The lines of the wraps by hand of a file, and what the file needs to find them.
#[derive(Default)]
struct Wraps {
    /// The path of each name that a `use` item of the file brings.
    uses: BTreeMap<String, Vec<String>>,
    /// The last name of the type of the `impl` around the code: what `Self` names.
    this: Option<String>,
    /// The root type that the file declares: `Msg` in `src/core/app/msg.rs`, `Cmd` in
    /// `src/core/app/cmd.rs`.
    declares: Option<&'static str>,
    /// Whether the `impl` around the code is one of the root `Msg` or the root `Cmd`.
    root: bool,
    in_constructor: bool,
    lines: Vec<usize>,
}

impl Wraps {
    /// The names of `path`, with its first name replaced by the path that a `use` gives it, and
    /// `Self` by the type of the `impl`.
    fn full(&self, path: &syn::Path) -> Vec<String> {
        let names = names(path);
        let this = self.this.iter().cloned().collect::<Vec<_>>();
        match self.uses.get(&names[0]) {
            _ if names[0] == "Self" => this.into_iter().chain(names[1..].iter().cloned()).collect(),
            Some(used) => used.iter().chain(&names[1..]).cloned().collect(),
            None => names,
        }
    }

    /// Whether `call` is `Msg::Docs(docs::News::..)` or `Cmd::Docs(docs::Cmd::..)`.
    fn wraps_by_hand(&self, call: &syn::ExprCall) -> bool {
        let syn::Expr::Path(func) = &*call.func else {
            return false;
        };
        let kind = match &self.full(&func.path)[..] {
            [.., owner, docs] if owner == "Msg" && docs == "Docs" => "News",
            [.., owner, docs] if owner == "Cmd" && docs == "Docs" => "Cmd",
            _ => return false,
        };
        let path = match call.args.first() {
            Some(syn::Expr::Call(inner)) => match &*inner.func {
                syn::Expr::Path(p) => &p.path,
                _ => return false,
            },
            Some(syn::Expr::Struct(s)) => &s.path,
            Some(syn::Expr::Path(p)) => &p.path,
            _ => return false,
        };
        self.full(path)
            .windows(2)
            .any(|pair| pair[0] == "docs" && pair[1] == kind)
    }
}

impl<'ast> Visit<'ast> for Wraps {
    fn visit_item_impl(&mut self, block: &'ast syn::ItemImpl) {
        let full = match &*block.self_ty {
            syn::Type::Path(p) => self.full(&p.path),
            _ => Vec::new(),
        };
        let root = match &full[..] {
            [.., core, app, ty] => core == "core" && app == "app" && (ty == "Msg" || ty == "Cmd"),
            [ty] => self.declares == Some(ty.as_str()),
            _ => false,
        };
        let outer = (
            mem::replace(&mut self.this, full.last().cloned()),
            mem::replace(&mut self.root, root),
        );
        visit::visit_item_impl(self, block);
        (self.this, self.root) = outer;
    }

    /// The constructors of the root: `docs` of the root `Msg` and of the root `Cmd`.
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        let before = self.in_constructor;
        self.in_constructor = self.root && f.sig.ident == "docs";
        visit::visit_impl_item_fn(self, f);
        self.in_constructor = before;
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if !self.in_constructor && self.wraps_by_hand(call) {
            self.lines.push(call.func.span().start().line);
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        for expr in macro_arguments(mac) {
            self.visit_expr(&expr);
        }
    }
}

/// Each name that the use tree `tree` under `prefix` brings, with its path.
fn uses(prefix: &mut Vec<String>, tree: &syn::UseTree, out: &mut BTreeMap<String, Vec<String>>) {
    match tree {
        syn::UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            uses(prefix, &p.tree, out);
            prefix.pop();
        }
        syn::UseTree::Name(n) => {
            out.insert(
                n.ident.to_string(),
                prefix
                    .iter()
                    .cloned()
                    .chain([n.ident.to_string()])
                    .collect(),
            );
        }
        syn::UseTree::Rename(r) => {
            out.insert(
                r.rename.to_string(),
                prefix
                    .iter()
                    .cloned()
                    .chain([r.ident.to_string()])
                    .collect(),
            );
        }
        syn::UseTree::Group(g) => g.items.iter().for_each(|item| uses(prefix, item, out)),
        syn::UseTree::Glob(_) => {}
    }
}

/// The `use` items of a file, and the lines of its globs.
#[derive(Default)]
struct Uses {
    names: BTreeMap<String, Vec<String>>,
    globs: Vec<usize>,
}

impl<'ast> Visit<'ast> for Uses {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        uses(&mut Vec::new(), &item.tree, &mut self.names);
        visit::visit_item_use(self, item);
    }

    fn visit_use_glob(&mut self, glob: &'ast syn::UseGlob) {
        self.globs.push(glob.star_token.span.start().line);
    }
}

/// The lines of `text`, the file `path`, that wrap a child of the docs group by hand.
fn wraps_of(path: &str, text: &str) -> Vec<usize> {
    let file = syn::parse_file(text).unwrap();
    let mut found = Uses::default();
    found.visit_file(&file);
    let declares = match path {
        "src/core/app/msg.rs" => Some("Msg"),
        "src/core/app/cmd.rs" => Some("Cmd"),
        _ => None,
    };
    let mut wraps = Wraps {
        uses: found.names,
        declares,
        ..Wraps::default()
    };
    wraps.visit_file(&file);
    wraps.lines
}

/// The lines of the glob imports of `text`, of any file.
fn globs_of(_: &str, text: &str) -> Vec<usize> {
    let mut found = Uses::default();
    found.visit_file(&syn::parse_file(text).unwrap());
    found.globs
}

/// The `.rs` files of `src/` and `tests/`, with their text.
fn files() -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<(String, String)>) {
        for path in fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|x| x == "rs") {
                out.push((
                    path.display().to_string(),
                    fs::read_to_string(&path).unwrap(),
                ));
            }
        }
    }
    let mut out = Vec::new();
    walk(Path::new("src"), &mut out);
    walk(Path::new("tests"), &mut out);
    out.sort();
    out
}

/// Each place `<file>:<line>` that `find` gives for a file of `src/` and `tests/`.
fn places(find: fn(&str, &str) -> Vec<usize>) -> Vec<String> {
    files()
        .iter()
        .flat_map(|(path, text)| {
            find(path, text)
                .into_iter()
                .map(move |line| format!("{path}:{line}"))
        })
        .collect()
}

// Issue #304, COMP-2, COMP-5: a wrap by hand is found in code, in the arguments of a macro and
// through a `use`; a pattern, the constructors and their calls are not.
#[test]
fn a_wrap_of_the_docs_group_by_hand_is_found() {
    let text = "use crate::core::docs::News as Group;\n\
                impl Msg {\n    pub fn docs(n: impl Into<docs::News>) -> Self { Msg::Docs(n.into()) }\n}\n\
                fn f(app: &mut App, c: Cmd) {\n\
                    app.send(Msg::Docs(docs::News::Library(n)));\n\
                    app.run(crate::core::app::Cmd::Docs(crate::core::docs::Cmd::Tabs { session: 1 }));\n\
                    assert!(app.sent(Msg::Docs(Group::Work(w))));\n\
                    assert!(matches!(c, Cmd::Docs(docs::Cmd::Find(_))));\n\
                    if let Cmd::Docs(docs::Cmd::Find(_)) = c {}\n\
                    app.send(Msg::docs(library::News::Seen));\n\
                    app.send(Msg::Docs(news));\n\
                }\n";
    assert_eq!(wraps_of("src/core/app/msg.rs", text), [6, 7, 8]);
}

// Issue #304, COMP-2, COMP-5: a wrap by hand through `Self` in `impl Msg`, through a new name
// of `Msg` and through an imported variant `Docs` is found; a function `docs` of another type is
// no constructor of the root.
#[test]
fn a_wrap_through_self_a_new_name_or_a_variant_is_found() {
    let text = "use crate::core::app::Msg as Root;\n\
                use crate::core::app::Cmd::Docs;\n\
                impl Msg {\n    pub fn docs(n: impl Into<docs::News>) -> Self { Msg::Docs(n.into()) }\n\
                    pub fn other(w: W) -> Self { Self::Docs(docs::News::Work(w)) }\n}\n\
                impl Other {\n    pub fn docs(w: W) -> Root { Root::Docs(docs::News::Work(w)) }\n}\n\
                fn f() -> Cmd { Docs(docs::Cmd::Find(x)) }\n";
    assert_eq!(wraps_of("src/core/app/msg.rs", text), [5, 8, 10]);
}

// Issue #304, COMP-2: only `docs` of the root types `core::app::Msg` and `core::app::Cmd` is a
// constructor of the root, also under a new name; a `docs` of the `Msg` of a component is not.
#[test]
fn only_the_root_types_have_the_constructors() {
    let text = "impl Msg {\n    pub fn docs(w: W) -> Self { Msg::Docs(docs::News::Work(w)) }\n}\n";
    assert_eq!(wraps_of("src/core/library/msg.rs", text), [2]);
    assert!(wraps_of("src/core/app/msg.rs", text).is_empty());
    let aliased = "use crate::core::app::Msg as Root;\nimpl Root {\n    pub fn docs(w: W) -> Self { Root::Docs(docs::News::Work(w)) }\n}\n";
    assert!(wraps_of("src/core/app/new.rs", aliased).is_empty());
}

// Issue #304, COMP-2, COMP-5: no code outside the two constructors of the root wraps the news or
// the command of a child of the docs group by hand.
#[test]
fn no_code_wraps_a_child_of_the_docs_group_by_hand() {
    let found = places(wraps_of);
    assert!(
        found.is_empty(),
        "write Msg::docs(..) or Cmd::docs(..) with the news or the command of the child: {found:?}"
    );
}

// Issue #304: a glob import is found at the top of a file, in a group and in a function.
#[test]
fn a_glob_import_is_found() {
    let text = "use super::*;\nuse std::{fmt, io::*};\nfn f() {\n    use Pane::*;\n}\n";
    assert_eq!(globs_of("src/a.rs", text), [1, 2, 4]);
}

// Issue #304: no file of `src/` or `tests/` has a glob import; each `use` names what it brings.
#[test]
fn no_file_has_a_glob_import() {
    let found = places(globs_of);
    assert!(
        found.is_empty(),
        "name each item that the `use` brings: {found:?}"
    );
}
