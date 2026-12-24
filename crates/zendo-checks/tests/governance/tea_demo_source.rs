//! The tea demo is independent code (TEA-1), its core does no IO (CORE-1, TEA-2), and its parts
//! depend on each other in one direction only: the runtime on the core, the root on its
//! components, each component on the shared types of the core (COMP-2).
//!
//! The checks read the syntax of each file, not its text: a path in a group of a `use`, behind
//! `super`, in a macro or from the root of the crates is the same path, and a word in a string
//! or in a comment is no path. They guard against a slip, not against an author who hides a
//! path on purpose: a review reads the code too.

use std::path::{Path, PathBuf};

use proc_macro2::{Spacing, TokenStream, TokenTree};
use std::{fs, iter, mem};
use syn::ext::IdentExt;
use syn::visit;
use syn::visit::Visit;

/// The modules of the core that every part may use. They name no component.
const SHARED: [&str; 6] = ["file", "keymap", "latest", "rng", "sizes", "ui"];
/// The components, as paths below the core. A component in the folder of another is its child.
const COMPONENTS: [&str; 5] = [
    "board",
    "board/tile",
    "conflict_dialog",
    "status_bar",
    "store",
];
/// The root: the parent of the components, and the only folder of the core that is no component.
const ROOT: &str = "app";
/// What the core may take from outside itself: values and widgets, and nothing that reads or
/// changes the outer world (CORE-1). The list is closed: each other path into a crate fails.
const CORE_MAY_USE: [&str; 22] = [
    "std::array::from_fn",
    "std::collections::VecDeque",
    "std::mem::take",
    "std::ops::RangeInclusive",
    "std::time::Duration",
    "ratatui::buffer::Buffer",
    "ratatui::crossterm::event::KeyCode",
    "ratatui::crossterm::event::KeyEvent",
    "ratatui::crossterm::event::KeyModifiers",
    "ratatui::layout",
    "ratatui::style",
    "ratatui::text",
    "ratatui::widgets::Block",
    "ratatui::widgets::BorderType",
    "ratatui::widgets::Clear",
    "ratatui::widgets::Paragraph",
    "ratatui::widgets::Widget",
    "ratatui::widgets::Wrap",
    "serde::Deserialize",
    "serde::Serialize",
    "toml::from_str",
    "toml::to_string",
];
/// The macros that reach the outer world: the terminal, a file, the environment.
const OUTER_MACROS: [&str; 10] = [
    "print",
    "println",
    "eprint",
    "eprintln",
    "dbg",
    "include",
    "include_str",
    "include_bytes",
    "env",
    "option_env",
];
/// The methods that read a clock.
const CLOCK_METHODS: [&str; 1] = ["elapsed"];
/// The methods of crossterm that compare a key with a key in the code.
const KEY_METHODS: [&str; 5] = [
    "is_char",
    "as_char",
    "is_function_key",
    "is_media_key",
    "is_modifier",
];

fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for entry in fs::read_dir(zendo_checks::at(&d)).unwrap().flatten() {
            let path = entry.path();
            if zendo_checks::at(&path).is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                out.push(path);
            }
        }
    }
    out
}

fn root() -> &'static Path {
    zendo_checks::root()
}

/// The source folder of the crate of the demo, `zendo-tea-demo` (ADR 0049).
const DEMO: &str = "crates/zendo-tea-demo/src";

fn demo() -> PathBuf {
    root().join(DEMO)
}

fn core() -> PathBuf {
    demo().join("core")
}

fn stem(file: &Path) -> String {
    file.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// A test file, or a file of fixtures for tests (`test_*.rs`). `test_code_is_only_for_tests`
/// checks that such a file is compiled for tests only.
fn is_test(file: &Path) -> bool {
    let name = stem(file);
    name.ends_with("_tests") || name.starts_with("test_")
}

fn parse(file: &Path) -> syn::File {
    let text = fs::read_to_string(zendo_checks::at(file)).unwrap();
    syn::parse_file(&text).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

/// A path of the source as its segments. A path from the root of the crates starts with `::`.
type Segments = Vec<String>;

/// What a file names: each path, in a `use`, in the code and in the arguments of a macro.
#[derive(Default)]
struct Names {
    /// Each path, with the modules that are written in the file around it.
    paths: Vec<(Segments, Segments)>,
    macros: Vec<String>,
    methods: Vec<String>,
    /// The names that the file gives itself: its modules, and what its `use` lines bring in.
    locals: Vec<String>,
    /// `extern crate` and `extern "C"`: doors to code that no path names.
    externs: usize,
    scope: Segments,
}

impl Names {
    fn of(file: &Path) -> Self {
        let mut names = Self::default();
        names.visit_file(&parse(file));
        names
    }

    fn note(&mut self, path: Segments) {
        self.paths.push((self.scope.clone(), path));
    }

    /// Each leaf of a `use` is one path: `a::{b, c::d}` is `a::b` and `a::c::d`. A leaf that is
    /// one name, as `use tokio;` or `use rustix as r;`, names that crate itself: it is a path
    /// into the crate, and it gives the file no name of its own.
    fn tree(&mut self, prefix: &mut Segments, tree: &syn::UseTree) {
        let leaf = |prefix: &Segments, last: String| {
            let whole = if prefix.is_empty() {
                vec![last, "self".to_owned()]
            } else {
                vec![last]
            };
            prefix.iter().cloned().chain(whole).collect::<Segments>()
        };
        let brings_a_name = !prefix.is_empty();
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.unraw().to_string());
                self.tree(prefix, &path.tree);
                prefix.pop();
            }
            syn::UseTree::Name(name) => {
                self.locals
                    .extend(brings_a_name.then(|| name.ident.unraw().to_string()));
                self.note(leaf(prefix, name.ident.unraw().to_string()));
            }
            syn::UseTree::Rename(rename) => {
                self.locals
                    .extend(brings_a_name.then(|| rename.rename.unraw().to_string()));
                self.note(leaf(prefix, rename.ident.unraw().to_string()));
            }
            syn::UseTree::Glob(_) => self.note(leaf(prefix, "*".to_owned())),
            syn::UseTree::Group(group) => {
                group.items.iter().for_each(|item| self.tree(prefix, item))
            }
        }
    }

    /// The arguments of a macro are tokens with no syntax: each run of names with `::` between
    /// them is a path, a name before `!` is a macro, and a name after `.` is a method or a
    /// field. A `::` after `>` goes on with a path that has types in it, as `Vec::<u8>::new`,
    /// and starts none.
    fn tokens(&mut self, tokens: TokenStream) {
        let mut path = Segments::new();
        let (mut colons, mut after_types, mut after_a_dot, mut in_dots) = (0, false, false, false);
        for token in tokens {
            if matches!(&token, TokenTree::Punct(punct) if punct.as_char() == ':') {
                colons += 1;
                continue;
            }
            let joins = mem::take(&mut colons) == 2;
            let starts_from_the_root = joins && path.is_empty() && !mem::take(&mut after_types);
            let member = mem::take(&mut after_a_dot);
            // The second dot of `..` starts a range or the rest of a struct, and no member.
            let dots = mem::take(&mut in_dots);
            match token {
                TokenTree::Ident(name) if member => self.methods.push(name.unraw().to_string()),
                TokenTree::Ident(_) if joins && path.is_empty() && !starts_from_the_root => {}
                TokenTree::Ident(name) if joins => {
                    path.extend(starts_from_the_root.then(|| "::".to_owned()));
                    path.push(name.unraw().to_string());
                }
                TokenTree::Ident(name) => {
                    self.keep(&mut path);
                    path.push(name.unraw().to_string());
                }
                TokenTree::Group(group) => {
                    self.keep(&mut path);
                    self.tokens(group.stream());
                }
                TokenTree::Punct(punct) => {
                    let is_a_macro = punct.as_char() == '!' && punct.spacing() == Spacing::Alone;
                    self.macros
                        .extend(path.last().filter(|_| is_a_macro).cloned());
                    after_types = punct.as_char() == '>';
                    after_a_dot =
                        punct.as_char() == '.' && punct.spacing() == Spacing::Alone && !dots;
                    in_dots = punct.as_char() == '.' && punct.spacing() == Spacing::Joint;
                    self.keep(&mut path);
                }
                TokenTree::Literal(_) => self.keep(&mut path),
            }
        }
        self.keep(&mut path);
    }

    fn keep(&mut self, path: &mut Segments) {
        if !path.is_empty() {
            self.note(mem::take(path));
        }
    }
}

impl<'ast> Visit<'ast> for Names {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let mut prefix: Segments = item.leading_colon.iter().map(|_| "::".to_owned()).collect();
        self.tree(&mut prefix, &item.tree);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let from_the_root = path.leading_colon.iter().map(|_| "::".to_owned());
        self.note(
            from_the_root
                .chain(
                    path.segments
                        .iter()
                        .map(|segment| segment.ident.unraw().to_string()),
                )
                .collect(),
        );
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.macros.extend(
            mac.path
                .segments
                .last()
                .map(|segment| segment.ident.unraw().to_string()),
        );
        self.tokens(mac.tokens.clone());
        visit::visit_macro(self, mac);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        self.methods.push(call.method.unraw().to_string());
        visit::visit_expr_method_call(self, call);
    }

    /// `super` in a module that is written in the file starts from that module.
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.locals.push(item.ident.unraw().to_string());
        self.scope
            .extend(item.content.iter().map(|_| item.ident.unraw().to_string()));
        visit::visit_item_mod(self, item);
        self.scope
            .truncate(self.scope.len() - usize::from(item.content.is_some()));
    }

    /// `pub(crate)` and `pub(super)` say who may see an item; they name nothing.
    fn visit_visibility(&mut self, _: &'ast syn::Visibility) {}

    fn visit_item_extern_crate(&mut self, _: &'ast syn::ItemExternCrate) {
        self.externs += 1;
    }

    fn visit_item_foreign_mod(&mut self, _: &'ast syn::ItemForeignMod) {
        self.externs += 1;
    }
}

/// The module of `file` as a path from the crate of the demo: `core/board/view.rs` is
/// `crate::core::board::view`, `lib.rs` is `crate`, and a test file is the module `tests` of its
/// subject, which `test_code_is_only_for_tests` checks.
fn module(file: &Path) -> Segments {
    let relative = file.strip_prefix(demo()).unwrap().with_extension("");
    let mut module: Segments = iter::once("crate".to_owned())
        .chain(
            relative
                .iter()
                .map(|part| part.to_string_lossy().into_owned()),
        )
        .collect();
    let name = module.pop().unwrap();
    match name.strip_suffix("_tests") {
        Some("mod") => module.push("tests".to_owned()),
        Some(subject) => module.extend([subject.to_owned(), "tests".to_owned()]),
        None if name == "mod" || name == "lib" => {}
        None => module.push(name),
    }
    module
}

/// What a path names.
pub(crate) enum Named {
    /// A module path from the root of this crate.
    Own(Segments),
    /// A path into a different crate, or into `std`.
    Outer(Segments),
    /// A name of the file itself. It came into the file through a `use`, which is checked.
    Local,
}

/// The names of the crates that the code of the root package can name: the keys of the dependency
/// tables of its `Cargo.toml`, and the crates of the language. A crate that only `Cargo.lock`
/// holds has no name in the code.
pub(crate) fn crates() -> Vec<String> {
    crates_of(Path::new("Cargo.toml"))
}

/// The names of the crates that the code of the package of the manifest `manifest` can name.
fn crates_of(manifest: &Path) -> Vec<String> {
    let manifest = fs::read_to_string(zendo_checks::at(manifest)).unwrap();
    let tables: toml::Table = toml::from_str(&manifest).unwrap();
    // `[dependencies]`, `[dev-dependencies]`, and the same tables below `[target.….]`.
    fn direct(table: &toml::Table, names: &mut Vec<String>) {
        for (key, value) in table {
            match value.as_table() {
                Some(dependencies) if key.ends_with("dependencies") => {
                    names.extend(dependencies.keys().cloned())
                }
                Some(inner) => direct(inner, names),
                None => {}
            }
        }
    }
    let mut names = vec![
        "std".to_owned(),
        "core".to_owned(),
        "alloc".to_owned(),
        "zendo".to_owned(),
    ];
    direct(&tables, &mut names);
    names.iter().map(|name| name.replace('-', "_")).collect()
}

/// `module` is where the path is written. One name alone is a local value or type: a path into
/// a crate has the name of the crate and one name more. A name that the file gives itself wins
/// over a crate of the same name.
fn resolve(path: &[String], module: &[String], locals: &[String], crates: &[String]) -> Named {
    // `self::super::x` is `super::x`.
    let path = if path.len() > 1 && path[0] == "self" && path[1] == "super" {
        &path[1..]
    } else {
        path
    };
    let supers = path
        .iter()
        .take_while(|segment| *segment == "super")
        .count();
    match path[0].as_str() {
        "crate" => Named::Own(path.to_vec()),
        "self" if path.len() == 1 => Named::Local,
        "self" => Named::Own(module.iter().chain(&path[1..]).cloned().collect()),
        "super" => Named::Own(
            module[..module.len().saturating_sub(supers)]
                .iter()
                .chain(&path[supers..])
                .cloned()
                .collect(),
        ),
        "::" => Named::Outer(path[1..].to_vec()),
        first if locals.iter().any(|name| name == first) => Named::Local,
        first if path.len() > 1 && crates.iter().any(|name| name == first) => {
            Named::Outer(path.to_vec())
        }
        _ => Named::Local,
    }
}

/// Each path of `file`, with what it names.
fn named(file: &Path, crates: &[String]) -> Vec<Named> {
    named_in(file, &module(file), crates)
}

/// Each path of `file`, the module `module`, with what it names.
fn named_in(file: &Path, module: &[String], crates: &[String]) -> Vec<Named> {
    let text = fs::read_to_string(zendo_checks::at(file)).unwrap();
    named_in_text(&text, &file.display().to_string(), module, crates)
}

/// Each path of the source `text` of the file `name`, the module `module`, with what it names. A
/// text that does not parse fails with the name of its file.
pub(crate) fn named_in_text(
    text: &str,
    name: &str,
    module: &[String],
    crates: &[String],
) -> Vec<Named> {
    let mut names = Names::default();
    names.visit_file(&syn::parse_file(text).unwrap_or_else(|error| panic!("{name}: {error}")));
    let within = |scope: &Segments| module.iter().chain(scope).cloned().collect::<Segments>();
    names
        .paths
        .iter()
        .map(|(scope, path)| resolve(path, &within(scope), &names.locals, crates))
        .collect()
}

/// True if `path` is `prefix` or lies below it. `prefix` is a path with `::`.
fn below(path: &[String], prefix: &str) -> bool {
    let prefix: Vec<&str> = prefix.split("::").collect();
    path.len() >= prefix.len()
        && path
            .iter()
            .zip(&prefix)
            .all(|(segment, wanted)| segment == wanted)
}

/// The paths of `file` into this crate that `allowed` does not accept.
fn foreign(file: &Path, crates: &[String], allowed: impl Fn(&[String]) -> bool) -> Vec<String> {
    let own = named(file, crates)
        .into_iter()
        .filter_map(|name| match name {
            Named::Own(path) => Some(path),
            _ => None,
        });
    own.filter(|path| !allowed(path))
        .map(|path| format!("{}: {}", file.display(), path.join("::")))
        .collect()
}

fn in_shared(path: &[String]) -> bool {
    SHARED
        .iter()
        .any(|shared| below(path, &format!("crate::core::{shared}")))
}

/// The files of the component `component`, without the files of its children.
fn files_of(component: &str) -> Vec<PathBuf> {
    let core = core();
    let children: Vec<PathBuf> = COMPONENTS
        .iter()
        .filter(|c| c.starts_with(&format!("{component}/")))
        .map(|c| core.join(c))
        .collect();
    sources(&core.join(component))
        .into_iter()
        .filter(|f| !children.iter().any(|child| f.starts_with(child)))
        .collect()
}

/// The crates that the code of the demo can name, and the crates of zendo, which it shall not.
fn demo_crates() -> Vec<String> {
    let zendo = zendo_checks::crates().into_iter().filter_map(|krate| {
        let name = krate.file_name()?.to_string_lossy().replace('-', "_");
        Some(name)
    });
    crates_of(&Path::new(DEMO).with_file_name("Cargo.toml"))
        .into_iter()
        .chain(zendo)
        .collect()
}

#[test]
fn the_demo_uses_no_zendo_code() {
    // TEA-1, ADR 0049: the demo is a crate of its own; it names no crate of zendo, and of the
    // code of zendo only `main` names the demo, to start it.
    let crates = demo_crates();
    let mut outward = Vec::new();
    for file in sources(&demo()) {
        let zendo = named(&file, &crates).into_iter().any(
            |name| matches!(name, Named::Outer(path) if path[0] == "zendo" || path[0].starts_with("zendo_")),
        );
        outward.extend(zendo.then(|| format!("{}: zendo", file.display())));
    }
    assert!(outward.is_empty(), "the demo uses zendo code: {outward:#?}");

    let allowed = root().join("src/main.rs");
    let names_the_demo = |file: &PathBuf| {
        fs::read_to_string(zendo_checks::at(file))
            .unwrap()
            .contains("tea_demo")
    };
    let inward: Vec<_> = zendo_checks::folders("src")
        .into_iter()
        .filter(|folder| root().join(folder) != demo())
        .flat_map(|folder| sources(&root().join(folder)))
        .filter(|f| *f != allowed && names_the_demo(f))
        .collect();
    assert!(inward.is_empty(), "zendo uses the demo: {inward:#?}");
}

/// True if a `cfg` condition holds only in a test build: `test`, alone or in `all(…)`. What
/// stands in `not(…)` or in `any(…)` does not make it so.
fn only_in_tests(condition: TokenStream) -> bool {
    let mut skip_the_group = false;
    condition.into_iter().any(|token| match token {
        TokenTree::Ident(name) => {
            skip_the_group = name == "not" || name == "any";
            name == "test"
        }
        TokenTree::Group(group) => !mem::take(&mut skip_the_group) && only_in_tests(group.stream()),
        _ => false,
    })
}

/// The modules that a file declares, with what breaks the one form of test code.
struct Modules {
    /// The name of the file that declares them, without `.rs`.
    subject: String,
    found: Vec<String>,
}

impl<'ast> Visit<'ast> for Modules {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        let condition = |attr: &syn::Attribute| {
            attr.meta
                .require_list()
                .map(|list| list.tokens.clone())
                .unwrap_or_default()
        };
        let for_tests = item
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("cfg"))
            .map(condition)
            .any(only_in_tests);
        let file = item
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("path"))
            .and_then(|attr| match &attr.meta.require_name_value().ok()?.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(file),
                    ..
                }) => Some(file.value()),
                _ => None,
            });
        let name = item.ident.unraw().to_string();
        let the_test_file = format!("{}_tests.rs", self.subject);
        if let Some(file) = &file
            && (name != "tests" || *file != the_test_file)
        {
            self.found.push(format!(
                "`mod {name}` from {file}: a `#[path]` is only for `mod tests` from {the_test_file}"
            ));
        }
        if name.ends_with("_tests") {
            self.found.push(format!(
                "`mod {name}`: the tests of a file are its `mod tests`, from {the_test_file}"
            ));
        }
        if (name == "tests" || name.starts_with("test_") || file.is_some()) && !for_tests {
            self.found
                .push(format!("`mod {name}` is test code with no `#[cfg(test)]`"));
        }
        visit::visit_item_mod(self, item);
    }
}

#[test]
fn test_code_is_only_for_tests() {
    // TEA-1, CORE-1, COMP-4: the checks of this file take a file as test code by its name, and
    // as the module `tests` of the file that it tests. So test code has one form: `x_tests.rs`
    // is `#[cfg(test)] #[path = "x_tests.rs"] mod tests;` in `x.rs`, a file of fixtures is a
    // `#[cfg(test)] mod test_…;`, and a `#[path]` leads to no other file.
    let mut found = Vec::new();
    for file in sources(&demo()) {
        let mut modules = Modules {
            subject: stem(&file),
            found: Vec::new(),
        };
        modules.visit_file(&parse(&file));
        found.extend(
            modules
                .found
                .into_iter()
                .map(|what| format!("{}: {what}", file.display())),
        );
        let subject = stem(&file)
            .strip_suffix("_tests")
            .map(|subject| file.with_file_name(format!("{subject}.rs")));
        found.extend(
            subject
                .filter(|subject| !zendo_checks::at(subject).exists())
                .map(|subject| format!("{}: no {} to test", file.display(), subject.display())),
        );
    }
    assert!(
        found.is_empty(),
        "test code that is not in its one form: {found:#?}"
    );
}

#[test]
fn the_demo_core_does_no_io() {
    // CORE-1, TEA-2: the list of `CORE_MAY_USE` is closed. Each other path into a crate or into
    // `std` fails: a file system, a network, a process, a thread, a clock, a random source, an
    // asynchronous runtime. So does a macro that reaches the outer world, a door to foreign
    // code, and a method that reads a clock.
    let crates = demo_crates();
    let mut found = Vec::new();
    for file in sources(&core()).into_iter().filter(|f| !is_test(f)) {
        let names = Names::of(&file);
        for name in named(&file, &crates) {
            if let Named::Outer(outer) = name
                && !CORE_MAY_USE.iter().any(|allowed| below(&outer, allowed))
            {
                found.push(format!("{}: {}", file.display(), outer.join("::")));
            }
        }
        let reaches_out = names
            .macros
            .iter()
            .filter(|name| OUTER_MACROS.contains(&name.as_str()));
        found.extend(reaches_out.map(|name| format!("{}: {name}!", file.display())));
        let reads_a_clock = names
            .methods
            .iter()
            .filter(|name| CLOCK_METHODS.contains(&name.as_str()));
        found.extend(reads_a_clock.map(|name| format!("{}: .{name}()", file.display())));
        found.extend((names.externs > 0).then(|| format!("{}: extern", file.display())));
    }
    found.sort();
    found.dedup();
    assert!(
        found.is_empty(),
        "the core of the demo names what is not on its list: {found:#?}"
    );
}

#[test]
fn the_core_does_not_name_the_runtime() {
    // CORE-1, CORE-4: the runtime depends on the core, never the reverse, also in a test. Each
    // path of the core into the demo stays in the core, so a name that the demo exports again
    // does not bring the runtime in.
    let crates = demo_crates();
    let found: Vec<String> = sources(&core())
        .into_iter()
        .flat_map(|file| foreign(&file, &crates, |path| below(path, "crate::core")))
        .collect();
    assert!(
        found.is_empty(),
        "the core names the demo outside the core: {found:#?}"
    );
}

#[test]
fn each_part_of_the_core_is_on_its_list() {
    // COMP-2: a new component or a new shared module gets the checks of this file only when it
    // is on its list. A folder below the root is a component too.
    let core = core();
    let mut folders = vec![core.clone()];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(zendo_checks::at(&folder))
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| zendo_checks::at(path).is_dir())
        {
            let name = entry
                .strip_prefix(&core)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            found.extend((name != ROOT).then_some(name));
            folders.push(entry);
        }
    }
    found.sort();
    assert_eq!(
        found, COMPONENTS,
        "the folders of the core and the list of the components differ"
    );

    let top = sources(&core)
        .into_iter()
        .filter(|f| f.parent() == Some(core.as_path()) && !is_test(f));
    let mut modules: Vec<String> = top
        .map(|file| stem(&file))
        .filter(|name| name != "mod")
        .collect();
    modules.sort();
    assert_eq!(
        modules, SHARED,
        "the files of the core and the list of the shared modules differ"
    );
}

#[test]
fn a_component_names_no_neighbor() {
    // COMP-2, COMP-4, COMP-7: a component, with its tests, names only itself, its children and
    // the shared types of the core: no sibling, no parent, and nothing of the root.
    let crates = demo_crates();
    let mut found = Vec::new();
    for component in COMPONENTS {
        let own = format!("crate::core::{}", component.replace('/', "::"));
        for file in files_of(component) {
            found.extend(foreign(&file, &crates, |path| {
                below(path, &own) || in_shared(path)
            }));
        }
    }
    assert!(
        found.is_empty(),
        "a component names a neighbor or its parent: {found:#?}"
    );
}

#[test]
fn the_shared_types_name_no_component() {
    // COMP-2: what every component uses knows none of them, and nothing of the root.
    let core = core();
    let crates = demo_crates();
    let shared = sources(&core)
        .into_iter()
        .filter(|f| f.parent() == Some(core.as_path()) && stem(f) != "mod");
    let found: Vec<String> = shared
        .flat_map(|file| foreign(&file, &crates, in_shared))
        .collect();
    assert!(
        found.is_empty(),
        "a shared type of the core names a component: {found:#?}"
    );
}

fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(named) => named
            .path
            .segments
            .last()
            .map(|segment| segment.ident.unraw().to_string()),
        _ => None,
    }
}

/// The models of the files: each type that has a method `update`.
#[derive(Default)]
struct Models {
    found: Vec<String>,
}

impl<'ast> Visit<'ast> for Models {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let has_update = item.items.iter().any(
            |inner| matches!(inner, syn::ImplItem::Fn(function) if function.sig.ident == "update"),
        );
        self.found
            .extend(type_name(&item.self_ty).filter(|_| item.trait_.is_none() && has_update));
    }
}

/// True if a type gives a `&mut` to a model, alone or inside a different type: `&mut Board`,
/// `Option<&mut Board>`, `&mut [Tile]`.
struct ToAModel<'m> {
    models: &'m [String],
    /// `Self` is a model in the `impl` of a model, and can be one in a trait.
    self_is_a_model: bool,
    behind_mut: usize,
    found: bool,
}

impl<'ast> Visit<'ast> for ToAModel<'_> {
    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        let mutable = usize::from(reference.mutability.is_some());
        self.behind_mut += mutable;
        visit::visit_type_reference(self, reference);
        self.behind_mut -= mutable;
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let name = path
            .segments
            .last()
            .map(|segment| segment.ident.unraw().to_string())
            .unwrap_or_default();
        let is_a_model = self.models.contains(&name) || (name == "Self" && self.self_is_a_model);
        self.found |= self.behind_mut > 0 && is_a_model;
        visit::visit_path(self, path);
    }
}

/// The functions and the fields of a component that let code outside its file change a model.
struct Changers<'m> {
    models: &'m [String],
    found: Vec<String>,
    /// A method of a trait can be called where the trait is seen, with no `pub` of its own.
    in_a_trait: bool,
    /// In the own `impl` of a model: the place of `update`.
    in_a_model: bool,
    self_is_a_model: bool,
}

impl Changers<'_> {
    fn changes_a_model(&self, signature: &syn::Signature) -> bool {
        let mut to_a_model = ToAModel {
            models: self.models,
            self_is_a_model: self.self_is_a_model,
            behind_mut: 0,
            found: false,
        };
        for input in &signature.inputs {
            match input {
                syn::FnArg::Receiver(receiver) => to_a_model.visit_type(&receiver.ty),
                syn::FnArg::Typed(typed) => to_a_model.visit_type(&typed.ty),
            }
        }
        to_a_model.found
    }

    fn check(&mut self, visibility: &syn::Visibility, signature: &syn::Signature) {
        let reachable = self.in_a_trait || !matches!(visibility, syn::Visibility::Inherited);
        let is_the_update = self.in_a_model && signature.ident == "update";
        if reachable && !is_the_update && self.changes_a_model(signature) {
            self.found.push(format!("fn {}", signature.ident));
        }
    }
}

impl<'ast> Visit<'ast> for Changers<'_> {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let of_a_model = type_name(&item.self_ty).is_some_and(|name| self.models.contains(&name));
        let outer = (self.in_a_trait, self.in_a_model, self.self_is_a_model);
        (self.in_a_trait, self.in_a_model, self.self_is_a_model) = (
            item.trait_.is_some(),
            item.trait_.is_none() && of_a_model,
            of_a_model,
        );
        visit::visit_item_impl(self, item);
        (self.in_a_trait, self.in_a_model, self.self_is_a_model) = outer;
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        let outer = (self.in_a_trait, self.self_is_a_model);
        (self.in_a_trait, self.self_is_a_model) = (true, true);
        visit::visit_item_trait(self, item);
        (self.in_a_trait, self.self_is_a_model) = outer;
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        self.check(&function.vis, &function.sig);
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        self.check(&function.vis, &function.sig);
    }

    fn visit_trait_item_fn(&mut self, function: &'ast syn::TraitItemFn) {
        self.check(&syn::Visibility::Inherited, &function.sig);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let open = item
            .fields
            .iter()
            .filter(|field| !matches!(field.vis, syn::Visibility::Inherited));
        if self.models.iter().any(|model| item.ident == model) {
            self.found
                .extend(open.map(|_| format!("a field of {} that is not private", item.ident)));
        }
    }
}

#[test]
fn a_component_changes_only_in_update() {
    // COMP-1, MSG-5: each component has a model with `update`, and that method is the only way
    // to change the model from outside its file, so the messages of the component list each
    // event that changes it. A function with any `pub`, a method of a trait and a field that is
    // not private count, and so does a `&mut` to a model inside a different type.
    let mut found = Vec::new();
    for component in COMPONENTS {
        let files: Vec<PathBuf> = files_of(component)
            .into_iter()
            .filter(|f| !is_test(f))
            .collect();
        let mut models = Models::default();
        files
            .iter()
            .for_each(|file| models.visit_file(&parse(file)));
        found.extend(
            models
                .found
                .is_empty()
                .then(|| format!("{component}: no model with `update`")),
        );
        for file in &files {
            let mut changers = Changers {
                models: &models.found,
                found: Vec::new(),
                in_a_trait: false,
                in_a_model: false,
                self_is_a_model: false,
            };
            changers.visit_file(&parse(file));
            found.extend(
                changers
                    .found
                    .into_iter()
                    .map(|what| format!("{}: {what}", file.display())),
            );
        }
    }
    found.sort();
    found.dedup();
    assert!(
        found.is_empty(),
        "a component changes outside `update`: {found:#?}"
    );
}

#[test]
fn the_core_holds_no_key() {
    // KEYMAP-5: the keys and their names on the screen are data of the keymap. The core names
    // the types of a key, and no key: no `KeyCode::Char`, and no method that compares with one.
    let mut found = Vec::new();
    for file in sources(&core()).into_iter().filter(|f| !is_test(f)) {
        let names = Names::of(&file);
        let a_key = |path: &Segments| {
            path.iter()
                .rev()
                .skip(1)
                .any(|segment| segment == "KeyCode" || segment == "KeyModifiers")
        };
        found.extend(
            names
                .paths
                .iter()
                .filter(|(_, path)| a_key(path))
                .map(|(_, path)| format!("{}: {}", file.display(), path.join("::"))),
        );
        let compares = names
            .methods
            .iter()
            .filter(|name| KEY_METHODS.contains(&name.as_str()));
        found.extend(compares.map(|name| format!("{}: .{name}()", file.display())));
    }
    assert!(found.is_empty(), "the core names a key: {found:#?}");
}

/// The variants of the message of the root that hold the message of a component.
fn wrappers() -> Vec<String> {
    // `Board(board::Msg)`, and also a field with a name or a message in a box.
    let holds_a_msg = |variant: &syn::Variant| {
        let mut names = Names::default();
        names.visit_fields(&variant.fields);
        names
            .paths
            .iter()
            .any(|(_, path)| path.len() > 1 && path.last().is_some_and(|name| name == "Msg"))
    };
    let root = parse(&core().join(ROOT).join("mod.rs"));
    let msg = root.items.iter().find_map(|item| match item {
        syn::Item::Enum(item) if item.ident == "Msg" => Some(item),
        _ => None,
    });
    msg.expect("the root has `enum Msg`")
        .variants
        .iter()
        .filter(|variant| holds_a_msg(variant))
        .map(|variant| variant.ident.to_string())
        .collect()
}

#[test]
fn only_the_loop_gives_a_result_its_address() {
    // COMP-6: the executor and each source build the message of their component; the wrapper of
    // the parent is named where the loop takes a command or a subscription apart: in each of
    // these two files, one time for each wrapper.
    let allowed = ["run_loop.rs", "sources.rs"];
    let wrappers = wrappers();
    assert!(
        wrappers.len() >= 4,
        "the wrappers of the root: {wrappers:?}"
    );
    let components: Vec<&str> = COMPONENTS
        .iter()
        .filter_map(|component| component.rsplit('/').next())
        .collect();
    let mut found = Vec::new();
    for file in sources(&demo().join("runtime"))
        .into_iter()
        .filter(|f| !is_test(f))
    {
        let names = Names::of(&file);
        let limit = usize::from(allowed.iter().any(|name| file.ends_with(name)));
        for wrapper in &wrappers {
            // `Msg::Store`, and not `store::Msg::…`, which is a message of the component.
            let of_the_root = |path: &Segments| match &path[..] {
                [.., module, msg, variant] => {
                    msg == "Msg" && variant == wrapper && !components.contains(&module.as_str())
                }
                [msg, variant] => msg == "Msg" && variant == wrapper,
                _ => false,
            };
            let times = names
                .paths
                .iter()
                .filter(|(_, path)| of_the_root(path))
                .count();
            found.extend((times > limit).then(|| format!("{}: Msg::{wrapper}", file.display())));
        }
    }
    assert!(
        found.is_empty(),
        "the runtime addresses a result outside the loop: {found:#?}"
    );
}
