//! The core is the crate `zendo-core` since step C5 of the plan of real boundaries (#177, #191):
//! the compiler refuses each path from the runtime to an item that the core does not make `pub`.
//! This check reads the files of the core in their crate (`src/core` stands for
//! `crates/zendo-core/src/core`, `zendo_checks::at`) and keeps their visibilities as C4 left them,
//! until step C6 decides on the source checks.
//!
//! The interface of the core (C4, ADR 0049 Visibility): a crate above the core (the runtime and the
//! root) shall name only `pub` items of the core. While the core and the runtime are one crate, the
//! compiler holds this rule when each item that only the core may see says `pub(in crate::core)`:
//! a path from the runtime to it does not build, in a method call, a field, a glob `use` and a
//! macro as in a path. This check keeps `pub(crate)`, each `pub(in …)` whose path does not start
//! with `crate::core` and, in `src/core/mod.rs` whose parent is the crate, `pub(super)`, which the
//! runtime could reach, out of the files of `src/core`, its unit tests too, and reads the
//! visibilities from the syntax, so a comment does not count.

use std::fs;
use std::path::{Path, PathBuf};

use syn::visit::{self, Visit};

/// The Rust files of `dir` and of its folders, the unit tests too.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(zendo_checks::at(dir)).unwrap().flatten() {
        let path = dir.join(entry.file_name());
        if zendo_checks::at(&path).is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

/// The visibilities of a source that open an item to the whole crate: `pub(crate)`, each
/// `pub(in …)` whose path does not start with `crate::core` (a chain of `super` can climb out of
/// the core), and in the top module of the core, whose parent is the crate, `pub(super)` outside a
/// module of its own in that file.
#[derive(Default)]
struct Crate {
    found: usize,
    /// The file is `src/core/mod.rs`.
    top: bool,
    /// The modules written in the file around the visibility.
    depth: usize,
}

impl<'ast> Visit<'ast> for Crate {
    fn visit_vis_restricted(&mut self, vis: &'ast syn::VisRestricted) {
        let parent = self.top && self.depth == 0 && vis.path.is_ident("super");
        let outside = vis.in_token.is_some() && !in_the_core(&vis.path);
        self.found += usize::from(vis.path.is_ident("crate") || parent || outside);
        visit::visit_vis_restricted(self, vis);
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.visit_visibility(&item.vis);
        self.depth += 1;
        item.content
            .iter()
            .flat_map(|(_, items)| items)
            .for_each(|inner| self.visit_item(inner));
        self.depth -= 1;
    }
}

/// The path `path` of a `pub(in …)` starts with `crate::core`, so it stays in the core.
fn in_the_core(path: &syn::Path) -> bool {
    let mut names = path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string());
    names.next().as_deref() == Some("crate") && names.next().as_deref() == Some("core")
}

/// The number of the visibilities of the source `text` of the file `name` that open an item to
/// the whole crate.
fn crate_wide(text: &str, name: &str) -> usize {
    let file = syn::parse_file(text).unwrap_or_else(|e| panic!("{name}: {e}"));
    let mut found = Crate {
        top: Path::new(name) == Path::new("src/core/mod.rs"),
        ..Crate::default()
    };
    found.visit_file(&file);
    found.found
}

/// Each file of `src/core` with its visibilities `pub(crate)`.
fn crate_wide_in_core() -> Vec<(String, usize)> {
    let mut files = Vec::new();
    rust_files(Path::new("src/core"), &mut files);
    files.sort();
    files
        .iter()
        .map(|file| {
            let text = fs::read_to_string(zendo_checks::at(file)).unwrap();
            let name = file.display().to_string();
            let n = crate_wide(&text, &name);
            (name, n)
        })
        .filter(|(_, n)| *n > 0)
        .collect()
}

#[test]
fn only_the_visibility_pub_crate_counts() {
    // ADR 0049 (Visibility), C4: `pub(crate)` counts, also on a field, a method and a `use`;
    // `pub(in crate::core)`, `pub(super)`, `pub` and a comment do not.
    let text = "pub(crate) struct S { pub(crate) a: u8, pub(in crate::core) b: u8 }
                impl S { pub(crate) fn f(&self) {} pub(super) fn g(&self) {} }
                pub(crate) use std::fmt;
                // pub(crate) fn h() {}
                pub fn i() {}";
    assert_eq!(crate_wide(text, "plant.rs"), 4);
}

#[test]
fn pub_in_crate_counts_as_pub_crate() {
    // ADR 0049 (Visibility), C4: `pub(in crate)` is `pub(crate)` written another way.
    let text = "pub(in crate) fn f() {}\npub(in crate::core) fn g() {}";
    assert_eq!(crate_wide(text, "src/core/app/plant.rs"), 1);
}

#[test]
fn pub_super_counts_only_in_the_top_module_of_the_core() {
    // ADR 0049 (Visibility), C4: in `src/core/mod.rs` the parent is the crate, so `pub(super)`
    // there opens an item to the runtime; in a module of its own inside that file, and in any
    // other file of the core, the parent is in the core.
    let text = "pub(super) fn f() {}\nmod inner { pub(super) fn h() {} }";
    assert_eq!(crate_wide(text, "src/core/mod.rs"), 1);
    assert_eq!(crate_wide(text, "src/core/app/plant.rs"), 0);
}

#[test]
fn pub_in_a_path_outside_the_core_counts() {
    // ADR 0049 (Visibility), C4: a chain of `super` can climb out of the core, as
    // `pub(in super::super)` in `src/core/ui/mod.rs` reaches the crate; so each `pub(in …)` whose
    // path does not start with `crate::core` counts, in any file of the core.
    let text = "pub(in super::super) fn f() {}
                pub(in super) fn g() {}
                pub(in self) fn h() {}
                pub(in crate::core) fn i() {}
                pub(in crate::core::ui) fn j() {}";
    assert_eq!(crate_wide(text, "src/core/ui/mod.rs"), 3);
    assert_eq!(crate_wide(text, "src/core/mod.rs"), 3);
}

#[test]
#[should_panic(expected = "plant.rs: ")]
fn a_file_that_does_not_parse_is_named() {
    // ADR 0049 (Visibility), C4: a syntax error fails the check with the name of its file.
    let _ = crate_wide("fn (", "plant.rs");
}

#[test]
fn no_item_of_the_core_is_open_to_the_whole_crate() {
    // ADR 0049 (Visibility), C4: an item of the core is `pub` (the interface) or narrower than the
    // core, so the compiler refuses a path from the runtime to it.
    let found = crate_wide_in_core();
    assert!(found.is_empty(), "`pub(crate)` in src/core: {found:#?}");
}
