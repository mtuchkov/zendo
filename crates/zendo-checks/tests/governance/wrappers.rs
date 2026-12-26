//! Issue #304, #187, COMP-2, COMP-5: the root builds the message and the command of the docs group
//! and of the agent group with its constructors, `Msg::docs`, `Cmd::docs`, `Msg::agent` and
//! `Cmd::agent`, so that each level names only its own child. No code outside the constructor of
//! its group writes `Msg::Docs(docs::News::..)`, `Cmd::Docs(docs::Cmd::..)`,
//! `Msg::Agent(agent::Msg::..)` or `Cmd::Agent(agent::Cmd::..)`; a pattern may, for a
//! pattern has no constructor. And no file has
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

/// A group of the root whose children the root wraps with a constructor.
struct Group {
    /// The variant of the root `Msg` and `Cmd` that wraps the group.
    variant: &'static str,
    /// The function of the root `Msg` and `Cmd` that builds the variant.
    constructor: &'static str,
    /// The module of the group.
    module: &'static str,
    /// The enum of the group that the variant of the root `Msg` carries.
    msg: &'static str,
}

/// The groups of the root: the docs group answers in its `News`, the agent group in its `Msg`.
const GROUPS: [Group; 2] = [
    Group {
        variant: "Docs",
        constructor: "docs",
        module: "docs",
        msg: "News",
    },
    Group {
        variant: "Agent",
        constructor: "agent",
        module: "agent",
        msg: "Msg",
    },
];

/// The names of `path`.
fn names(path: &syn::Path) -> Vec<String> {
    path.segments.iter().map(|s| s.ident.to_string()).collect()
}

/// The lines of the wraps by hand of a file, and what the file needs to find them.
#[derive(Default)]
struct Wraps {
    /// The path of each name that a `use` item of the file brings.
    uses: BTreeMap<String, Vec<String>>,
    /// The path of the type of the `impl` around the code, as `full` resolves it: what `Self`
    /// names.
    this: Vec<String>,
    /// The root type that the file declares: `Msg` in `src/core/app/msg.rs`, `Cmd` in
    /// `src/core/app/cmd.rs`.
    declares: Option<&'static str>,
    /// Whether the `impl` around the code is one of the root `Msg` or the root `Cmd`.
    root: bool,
    /// The constructor of the root around the code: `docs` or `agent`.
    constructor: Option<&'static str>,
    /// The path of the file from the root of the repository.
    file: String,
    lines: Vec<usize>,
}

/// The files of the link to the agent, where `Cmd` names the command of the link.
fn of_the_link(file: &str) -> bool {
    file == "src/core/agent/connection/link.rs"
        || file == "src/core/agent/connection/link_tests.rs"
        || file.starts_with("src/core/agent/connection/link/")
}

impl Wraps {
    /// The variant `Agent` of the `Cmd` of the link, a command for the agent process with the
    /// name of the group, which is no wrap of the root: its path goes through
    /// `core::agent::connection::link`, or the file is one of the link and the path names its own
    /// `Cmd` (`Cmd`, `super::Cmd`, `super::cmd::Cmd`, `self::Cmd`). Each other `Agent` and `Docs`
    /// of a `Msg` or a `Cmd` is the wrapper of the root.
    fn link_agent(&self, full: &[String]) -> bool {
        let [before @ .., owner, variant] = full else {
            return false;
        };
        if owner != "Cmd" || variant != "Agent" {
            return false;
        }
        let through_link = before
            .windows(3)
            .any(|w| w == ["agent", "connection", "link"]);
        let own = |name: &String| ["super", "self", "cmd"].contains(&name.as_str());
        through_link || (of_the_link(&self.file) && before.iter().all(own))
    }

    /// The names of `path`, with its first name replaced by the path that a `use` gives it, and
    /// `Self` by the type of the `impl`.
    fn full(&self, path: &syn::Path) -> Vec<String> {
        let names = names(path);
        // A name after a leading `self` is one that a `use` of the file brings, as without it.
        let names = match &names[..] {
            [first, name, ..] if first == "self" && self.uses.contains_key(name) => {
                names[1..].to_vec()
            }
            _ => names,
        };
        match self.uses.get(&names[0]) {
            _ if names[0] == "Self" => self.this.iter().chain(&names[1..]).cloned().collect(),
            Some(used) => used.iter().chain(&names[1..]).cloned().collect(),
            None => names,
        }
    }

    /// The group whose child `call` wraps by hand: `Msg::Docs(docs::News::..)`,
    /// `Cmd::Docs(docs::Cmd::..)`, `Msg::Agent(agent::Msg::..)` or
    /// `Cmd::Agent(agent::Cmd::..)`.
    fn wraps_by_hand(&self, call: &syn::ExprCall) -> Option<&'static Group> {
        let syn::Expr::Path(func) = &*call.func else {
            return None;
        };
        let full = self.full(&func.path);
        if self.link_agent(&full) {
            return None;
        }
        let (group, kind) = match &full[..] {
            [.., owner, variant] => {
                let group = GROUPS.iter().find(|g| g.variant == variant)?;
                match owner.as_str() {
                    "Msg" => (group, group.msg),
                    "Cmd" => (group, "Cmd"),
                    _ => return None,
                }
            }
            _ => return None,
        };
        let path = match call.args.first() {
            Some(syn::Expr::Call(inner)) => match &*inner.func {
                syn::Expr::Path(p) => &p.path,
                _ => return None,
            },
            Some(syn::Expr::Struct(s)) => &s.path,
            Some(syn::Expr::Path(p)) => &p.path,
            _ => return None,
        };
        self.full(path)
            .windows(2)
            .any(|pair| pair[0] == group.module && pair[1] == kind)
            .then_some(group)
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
            mem::replace(&mut self.this, full.clone()),
            mem::replace(&mut self.root, root),
        );
        visit::visit_item_impl(self, block);
        (self.this, self.root) = outer;
    }

    /// The constructors of the root: `docs` and `agent` of the root `Msg` and of the root `Cmd`.
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        let found = GROUPS.iter().find(|g| f.sig.ident == g.constructor);
        let constructor = found.filter(|_| self.root).map(|g| g.constructor);
        let before = mem::replace(&mut self.constructor, constructor);
        visit::visit_impl_item_fn(self, f);
        self.constructor = before;
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        let wraps = self.wraps_by_hand(call);
        if wraps.is_some_and(|g| self.constructor != Some(g.constructor)) {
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
        // `use a::msg::{self}` brings the module `msg`, and `{self as m}` brings it as `m`.
        syn::UseTree::Name(n) if n.ident == "self" => {
            if let Some(module) = prefix.last() {
                out.insert(module.clone(), prefix.clone());
            }
        }
        syn::UseTree::Rename(r) if r.ident == "self" => {
            out.insert(r.rename.to_string(), prefix.clone());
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

/// The lines of `text`, the file `path`, that wrap a child of a group of the root by hand.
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
        file: path.to_string(),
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

/// The `.rs` files of `src/` and `tests/` of each crate of the workspace, with their text.
fn files() -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<(String, String)>) {
        for path in fs::read_dir(zendo_checks::at(dir))
            .unwrap()
            .flatten()
            .map(|e| dir.join(e.file_name()))
        {
            if zendo_checks::at(&path).is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|x| x == "rs") {
                out.push((
                    path.display().to_string(),
                    fs::read_to_string(zendo_checks::at(&path)).unwrap(),
                ));
            }
        }
    }
    let mut out = Vec::new();
    [zendo_checks::folders("src"), zendo_checks::folders("tests")]
        .concat()
        .iter()
        .for_each(|folder| walk(folder, &mut out));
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

// Issue #187, #304, COMP-2, COMP-5: a wrap of a child of the agent group by hand is found, in
// code and through a `use`; a pattern, the constructor `agent` of the root, its calls and a wrap
// of a value of the group are not.
#[test]
fn a_wrap_of_the_agent_group_by_hand_is_found() {
    let text = "use crate::core::agent::Msg as Group;\n\
                use crate::core::agent as core_agent;\n\
                impl Msg {\n    pub fn agent(m: impl Into<agent::Msg>) -> Self { Msg::Agent(m.into()) }\n}\n\
                fn f(app: &mut App, c: Cmd) {\n\
                    app.send(Msg::Agent(agent::Msg::Board(m)));\n\
                    app.run(Cmd::Agent(core_agent::Cmd::Forks(ask)));\n\
                    assert!(app.sent(Msg::Agent(Group::Sides(s))));\n\
                    assert!(matches!(c, Cmd::Agent(agent::Cmd::Board(_))));\n\
                    app.send(Msg::agent(told));\n\
                    app.run(Cmd::Agent(cmd));\n\
                }\n";
    assert_eq!(wraps_of("src/core/app/msg.rs", text), [7, 8, 9]);
}

// Issue #187, #304, COMP-5: each wrap `Msg::Agent`, `Cmd::Agent`, `Msg::Docs` and `Cmd::Docs` is
// the wrap of the root, whatever path names the root type: in the module `app`, which brings the
// types from `msg` and `cmd`, through `self`, and in a child module of `app` through `super`.
#[test]
fn each_path_of_a_root_type_is_found() {
    let in_app = "pub use msg::Msg;\n\
                  pub use cmd::{Cmd, Commands};\n\
                  fn f() {\n\
                      a(Msg::Agent(agent::Msg::Board(m)));\n\
                      b(self::Msg::Agent(agent::Msg::Board(m)));\n\
                      c(self::msg::Msg::Agent(agent::Msg::Board(m)));\n\
                      d(Cmd::Docs(docs::Cmd::Find(x)));\n\
                  }\n";
    assert_eq!(wraps_of("src/core/app/mod.rs", in_app), [4, 5, 6, 7]);
    let in_a_child = "use super::msg::Msg;\n\
                      fn f() {\n\
                          a(Msg::Agent(agent::Msg::Board(m)));\n\
                          b(super::msg::Msg::Agent(agent::Msg::Board(m)));\n\
                          c(crate::core::app::cmd::Cmd::Agent(agent::Cmd::Forks(ask)));\n\
                      }\n";
    assert_eq!(
        wraps_of("src/core/app/forks_tests.rs", in_a_child),
        [3, 4, 5]
    );
}

// Issue #187, COMP-5: `use ..::msg::{self}` and `use ..::link::{self as l}` name the module:
// a wrap of the root through it is found, and the command `Agent` of the link through it is not.
#[test]
fn a_module_brought_as_self_is_followed() {
    let text = "use crate::core::app::msg::{self};\n\
                use crate::core::app::cmd::{self as c};\n\
                use crate::core::agent::connection::link::{self};\n\
                use crate::core::agent::connection::link::{self as l};\n\
                fn f() {\n\
                    a(msg::Msg::Agent(agent::Msg::Board(m)));\n\
                    b(c::Cmd::Docs(docs::Cmd::Find(x)));\n\
                    d(link::Cmd::Agent(agent::Cmd::Cancel { key }));\n\
                    e(l::Cmd::Agent(agent::Cmd::Open { key }));\n\
                }\n";
    assert_eq!(
        wraps_of("src/runtime/platform/sources_tests.rs", text),
        [6, 7]
    );
}

// Issue #187, COMP-5: the variant `Agent` of the `Cmd` of the link carries a command for the agent
// process and is no wrap of the root: through a path of `core::agent::connection::link`, and in
// the files of the link, where `Cmd` is its own; a root type there is still found, also through
// `self::` and `Self`.
#[test]
fn the_agent_command_of_the_link_is_no_wrap() {
    let outside = "use crate::core::agent::connection::link;\n\
                   use crate::core::agent::connection::link::Cmd as LinkCmd;\n\
                   use crate::core::app::Cmd as Root;\n\
                   fn f() {\n\
                       run(Cmd::agent(link::Cmd::Agent(agent::Cmd::Cancel { key })));\n\
                       run(LinkCmd::Agent(agent::Cmd::Open { key }));\n\
                       run(Root::Agent(agent::Cmd::Forks(ask)));\n\
                       run(Cmd::Agent(agent::Cmd::Forks(ask)));\n\
                   }\n";
    assert_eq!(
        wraps_of("src/runtime/platform/executor_tests.rs", outside),
        [7, 8]
    );
    let own = "pub use cmd::{Cmd, Find};\n\
               fn f() {\n\
                   a(Cmd::Agent(cmd));\n\
                   b(Cmd::Agent(agent::Cmd::Cancel { key }));\n\
               }\n";
    assert!(wraps_of("src/core/agent/connection/link.rs", own).is_empty());
    let view = "fn f() { a(super::cmd::Cmd::Agent(agent::Cmd::Cancel { key })); }\n";
    assert!(wraps_of("src/core/agent/connection/link/view.rs", view).is_empty());
    let tests = "use super::{AgentLink, Cmd, Msg};\n\
                 use crate::core::app::Cmd as Root;\n\
                 fn f() {\n\
                     a(Cmd::Agent(cmd));\n\
                     b(Cmd::Agent(agent::Cmd::Cancel { key }));\n\
                     c(Root::Agent(agent::Cmd::Link(ask)));\n\
                 }\n";
    assert_eq!(
        wraps_of("src/core/agent/connection/link_tests.rs", tests),
        [6]
    );
    let root_in_the_link = "use crate::core::app::Cmd;\n\
                            fn f() {\n\
                                a(self::Cmd::Agent(agent::Cmd::Link(ask)));\n\
                                b(super::super::app::Cmd::Agent(agent::Cmd::Link(ask)));\n\
                            }\n\
                            impl crate::core::app::Cmd {\n\
                                fn g() -> Self { Self::Agent(agent::Cmd::Link(ask)) }\n\
                            }\n\
                            impl super::super::app::Cmd {\n\
                                fn h() -> Self { Self::Agent(agent::Cmd::Link(ask)) }\n\
                            }\n";
    assert_eq!(
        wraps_of("src/core/agent/connection/link/view.rs", root_in_the_link),
        [3, 4, 7, 10]
    );
}

// Issue #187, #304, COMP-2: a constructor of the root wraps only the children of its own group,
// also through `Self`.
#[test]
fn a_constructor_wraps_only_its_own_group() {
    let text = "impl Msg {\n    pub fn docs(m: M) -> Self { Msg::Agent(agent::Msg::Board(m)) }\n\
                    pub fn agent(n: N) -> Self { Self::Docs(docs::News::Work(n)) }\n}\n";
    assert_eq!(wraps_of("src/core/app/msg.rs", text), [2, 3]);
}

// Issue #304, COMP-2: only `docs` of the root types `core::app::Msg` and `core::app::Cmd` is a
// constructor of the root, also under a new name; a `docs` of the `Msg` of a component is not.
#[test]
fn only_the_root_types_have_the_constructors() {
    let text = "impl Msg {\n    pub fn docs(w: W) -> Self { Msg::Docs(docs::News::Work(w)) }\n}\n";
    assert_eq!(wraps_of("src/core/docs/library/msg.rs", text), [2]);
    assert!(wraps_of("src/core/app/msg.rs", text).is_empty());
    let aliased = "use crate::core::app::Msg as Root;\nimpl Root {\n    pub fn docs(w: W) -> Self { Root::Docs(docs::News::Work(w)) }\n}\n";
    assert!(wraps_of("src/core/app/new.rs", aliased).is_empty());
}

// Issue #304, #187, COMP-2, COMP-5: no code outside the constructors of the root wraps the news,
// the message or the command of a child of the docs group or of the agent group by hand.
#[test]
fn no_code_wraps_a_child_of_a_group_by_hand() {
    let found = places(wraps_of);
    assert!(
        found.is_empty(),
        "write Msg::docs(..), Cmd::docs(..), Msg::agent(..) or Cmd::agent(..) with the news, the message or the command of the child: {found:?}"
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
