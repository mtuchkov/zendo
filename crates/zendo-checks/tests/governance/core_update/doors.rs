//! COMP-11: the ways into the children of a parent past a message.

use crate::app_graph::pillars;
use crate::app_graph::rust_files::{of_tests, type_name};
use std::fs;
use std::path::{Path, PathBuf};
use syn::visit;
use syn::visit::Visit;

/// The ways into the children past a message: the fields of a parent that are not private, and
/// its functions that are not private and give a `&mut`, or take `&mut self` and are not its
/// `update`: such a function can change a child with no message. Also a free function that is
/// not private and takes the parent by `&mut`, and a function of a trait `impl` of the parent
/// (`AsMut`, `DerefMut`, `BorrowMut`) that takes `&mut self` or gives a `&mut` (B4D-3).
struct Doors<'a> {
    parent: &'a str,
    /// In an `impl` of the parent: none, or the name of its trait, empty for its own `impl`.
    in_the_parent: Option<String>,
    /// In an `impl` of another type: the name of its trait, empty for its own `impl` (B4D-13).
    in_another: Option<String>,
    /// The `impl` is for `&mut Parent`: each receiver `self` is a `&mut` of the parent.
    mut_self: bool,
    /// The file is a private part of the group of the parent, a module right under its module
    /// that it declares with no visibility or `pub(self)`: a `pub(super)` function in it stays
    /// inside the parent.
    home: bool,
    found: Vec<String>,
}

/// The doors of `parent` in the files of `dir`: its `impl` blocks can be in any file of its
/// module tree (`agent/reads.rs` of `Agent`), so each file is read (S13C-1).
pub fn of_the_files(dir: &Path, parent: &str) -> Vec<String> {
    let mut files = Vec::new();
    super::sources(dir, &mut files);
    of_these(files, parent)
}

/// The doors of `parent` in `files`, the files of its component (`files_of` of `core_update.rs`).
pub fn of_these(mut files: Vec<PathBuf>, parent: &str) -> Vec<String> {
    files.sort();
    let declares = |file: &&PathBuf| {
        fs::read_to_string(zendo_checks::at(file))
            .unwrap()
            .contains(&format!("pub struct {parent} "))
    };
    // The folder of the module of the parent: `docs.rs` and `docs/mod.rs` have `docs/`. Its
    // private parts are the modules that the file of the parent declares with no visibility or
    // `pub(self)` (`crate::pillars`); a child component of a pillar is no part (review R-2 of
    // #363).
    let home = files.iter().find(declares).map(|main| {
        let folder = if main.ends_with("mod.rs") {
            main.parent().unwrap().to_path_buf()
        } else {
            main.with_extension("")
        };
        (folder, pillars::parts(&super::parse(main)))
    });
    let at_home = |file: &Path| {
        home.as_ref().is_some_and(|(folder, parts)| {
            let stem = file.file_stem().unwrap_or_default().to_string_lossy();
            file.parent() == Some(folder.as_path()) && parts.contains(stem.as_ref())
        })
    };
    files
        .iter()
        .flat_map(|file| {
            of_in(&super::parse(file), parent, at_home(file))
                .into_iter()
                .map(move |what| format!("{}: {what}", file.display()))
        })
        .collect()
}

/// The doors of `parent` in `file`.
pub fn of(file: &syn::File, parent: &str) -> Vec<String> {
    of_in(file, parent, false)
}

/// The doors of `parent` in `file`; `home` when the file is a private part of the group of the
/// parent (a module that the file of the parent declares with no visibility or `pub(self)`).
fn of_in(file: &syn::File, parent: &str, home: bool) -> Vec<String> {
    let mut doors = Doors {
        parent,
        in_the_parent: None,
        in_another: None,
        mut_self: false,
        home,
        found: Vec::new(),
    };
    doors.visit_file(file);
    doors.found
}

impl<'ast> Visit<'ast> for Doors<'_> {
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        if item.ident == self.parent {
            let open = item
                .fields
                .iter()
                .filter(|field| !matches!(field.vis, syn::Visibility::Inherited));
            self.found.extend(open.map(|field| {
                format!(
                    "field {}",
                    field.ident.as_ref().map_or("_".into(), ToString::to_string)
                )
            }));
        }
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let trait_name = item
            .trait_
            .as_ref()
            .map_or_else(String::new, |(_, path, _)| {
                path.segments
                    .last()
                    .map_or_else(String::new, |s| s.ident.to_string())
            });
        let outer = (
            self.in_the_parent.take(),
            self.in_another.take(),
            self.mut_self,
        );
        // An `impl` for `&mut Parent` is an `impl` of the parent too (B4D-13).
        self.mut_self = matches!(&*item.self_ty, syn::Type::Reference(r) if r.mutability.is_some() && type_name(&r.elem).as_deref() == Some(self.parent));
        let of_the_parent =
            self.mut_self || type_name(&item.self_ty).as_deref() == Some(self.parent);
        (self.in_the_parent, self.in_another) = if of_the_parent {
            (Some(trait_name), None)
        } else {
            (None, Some(trait_name))
        };
        visit::visit_item_impl(self, item);
        (self.in_the_parent, self.in_another, self.mut_self) = outer;
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        if let Some(trait_name) = self.in_another.clone() {
            // A function of another type is a way in as a free function is (B4D-13); the function
            // of a trait is as open as the trait.
            let of_trait = if trait_name.is_empty() {
                String::new()
            } else {
                format!("impl {trait_name} ")
            };
            let open = !trait_name.is_empty() || self.open(&function.vis);
            if open && self.takes_the_parent(&function.sig) && !of_tests(&function.attrs) {
                self.found
                    .push(format!("{of_trait}fn {}", function.sig.ident));
            }
            return;
        }
        let Some(trait_name) = &self.in_the_parent else {
            return;
        };
        let gives_mut =
            matches!(&function.sig.output, syn::ReturnType::Type(_, ty) if quote_mut(ty));
        let changes = function.sig.receiver().is_some_and(|receiver| {
            self.mut_self || (receiver.reference.is_some() && receiver.mutability.is_some())
        });
        // The function of a trait is as open as the trait; a method is as open as a free function
        // (review R-1 of #363).
        let open = !trait_name.is_empty() || self.open(&function.vis);
        if function.sig.ident != "update"
            && (gives_mut || changes)
            && open
            && !of_tests(&function.attrs)
        {
            let of_trait = if trait_name.is_empty() {
                String::new()
            } else {
                format!("impl {trait_name} ")
            };
            self.found
                .push(format!("{of_trait}fn {}", function.sig.ident));
        }
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        if self.open(&function.vis)
            && self.takes_the_parent(&function.sig)
            && !of_tests(&function.attrs)
        {
            self.found.push(format!("fn {}", function.sig.ident));
        }
    }
}

impl Doors<'_> {
    /// A function with this `pub` can be called from outside the parent: a `pub(super)` function
    /// or method of a private part of the group of the parent stays inside it; one of a child
    /// component or of the file of the parent does not.
    fn open(&self, vis: &syn::Visibility) -> bool {
        match vis {
            syn::Visibility::Inherited => false,
            syn::Visibility::Restricted(to) => !(self.home && to.path.is_ident("super")),
            syn::Visibility::Public(_) => true,
        }
    }

    /// The function takes the parent by `&mut`, also inside another type of a parameter, and is
    /// not its `update`. The root functions that take `&mut App` are the design of the root;
    /// another parent has only its `update` as a way in.
    fn takes_the_parent(&self, sig: &syn::Signature) -> bool {
        struct MutOf<'p>(&'p str, bool);
        impl<'ast> Visit<'ast> for MutOf<'_> {
            fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
                let named = |ty: &syn::Type| {
                    let mut names = Named(self.0, false);
                    names.visit_type(ty);
                    names.1
                };
                self.1 |= reference.mutability.is_some() && named(&reference.elem);
                visit::visit_type_reference(self, reference);
            }
        }
        struct Named<'p>(&'p str, bool);
        impl<'ast> Visit<'ast> for Named<'_> {
            fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
                self.1 |= segment.ident == self.0;
                visit::visit_path_segment(self, segment);
            }
        }
        let mut found = MutOf(self.parent, false);
        sig.inputs.iter().for_each(|input| {
            if let syn::FnArg::Typed(typed) = input {
                found.visit_type(&typed.ty)
            }
        });
        self.parent != "App" && sig.ident != "update" && found.1
    }
}

/// A type with a `&mut` in it.
fn quote_mut(ty: &syn::Type) -> bool {
    struct Mut(bool);
    impl<'ast> Visit<'ast> for Mut {
        fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
            self.0 |= reference.mutability.is_some();
            visit::visit_type_reference(self, reference);
        }
    }
    let mut found = Mut(false);
    found.visit_type(ty);
    found.0
}

#[test]
fn a_function_of_a_parent_that_changes_a_child_is_a_door() {
    // COMP-11 (S13B-1): a function that takes `&mut self` and gives no `&mut` back changes a
    // child as well; `update`, a private function and a reader are no door.
    let code = "pub struct Docs { writer: Writer, pub open: bool }
        impl Docs {
            pub fn update(&mut self, msg: Msg) {}
            pub fn m6_poke(&mut self) { self.writer = Default::default(); }
            pub(crate) fn m6_crate(&mut self) {}
            pub fn writer_mut(&mut self) -> &mut Writer { &mut self.writer }
            fn own(&mut self) {}
            pub fn writer(&self) -> &Writer { &self.writer }
        }
        impl Other { pub fn poke(&mut self) {} }";
    assert_eq!(
        of(&syn::parse_file(code).unwrap(), "Docs"),
        ["field open", "fn m6_poke", "fn m6_crate", "fn writer_mut"]
    );
}

#[test]
fn a_door_in_a_second_impl_of_a_parent_in_another_file_counts() {
    // COMP-11 (S13C-1): the mutation of the review, `m6_door` in the `impl Agent` of
    // `agent/reads.rs`.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("doors-second-impl");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("agent")).unwrap();
    fs::write(dir.join("agent.rs"), "pub struct Agent { hold: Option<u8> } impl Agent { pub fn update(&mut self, msg: Msg) {} }").unwrap();
    fs::write(dir.join("agent/reads.rs"), "impl Agent { pub fn hold(&self) -> Option<u8> { self.hold } pub fn m6_door(&mut self) { self.hold = None; } }").unwrap();
    fs::write(
        dir.join("jobs.rs"),
        "impl Jobs { pub fn poke(&mut self) {} }",
    )
    .unwrap();
    assert_eq!(
        of_the_files(&dir, "Agent"),
        [format!(
            "{}: fn m6_door",
            dir.join("agent/reads.rs").display()
        )]
    );
}

#[test]
fn a_free_function_or_a_trait_of_a_parent_that_gives_a_child_is_a_door() {
    // COMP-11 (B4D-3): the probe of the review, a free function of any `pub` that takes the parent
    // by `&mut`, and a trait `impl` of the parent whose function gives a `&mut`; a free `update`, a
    // private function, a reader and a trait function with no `&mut` are no door.
    let code = "pub struct Docs { writer: Writer }
        pub fn b4d_door(docs: &mut Docs) -> &mut Writer { &mut docs.writer }
        pub(crate) fn b4d_poke(n: u8, docs: &mut Docs) {}
        pub fn update(docs: &mut Docs, msg: Msg) {}
        fn own(docs: &mut Docs) {}
        pub fn read(docs: &Docs) -> &Writer { &docs.writer }
        impl AsMut<Writer> for Docs { fn as_mut(&mut self) -> &mut Writer { &mut self.writer } }
        impl std::ops::DerefMut for Docs { fn deref_mut(&mut self) -> &mut Writer { &mut self.writer } }
        impl Default for Docs { fn default() -> Self { todo!() } }
        impl AsMut<Writer> for Other { fn as_mut(&mut self) -> &mut Writer { todo!() } }";
    assert_eq!(
        of(&syn::parse_file(code).unwrap(), "Docs"),
        [
            "fn b4d_door",
            "fn b4d_poke",
            "impl AsMut fn as_mut",
            "impl DerefMut fn deref_mut"
        ]
    );
    // A `pub(super)` function of a private part of the parent stays inside it.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("doors-free-functions");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::write(
        dir.join("docs.rs"),
        "mod loads; pub struct Docs { writer: Writer } pub(super) fn out(docs: &mut Docs) {}",
    )
    .unwrap();
    fs::write(
        dir.join("docs/loads.rs"),
        "pub(super) fn save(docs: &mut Docs) {} pub(crate) fn b4d(docs: &mut Docs) {}",
    )
    .unwrap();
    assert_eq!(
        of_the_files(&dir, "Docs"),
        [
            format!("{}: fn b4d", dir.join("docs/loads.rs").display()),
            format!("{}: fn out", dir.join("docs.rs").display())
        ]
    );
}

#[test]
fn a_function_of_another_type_that_takes_the_parent_is_a_door() {
    // COMP-11 (B4D-13): the probe of the review, an associated function of another type that takes
    // the parent by `&mut`, also inside another type of the parameter; a private one is no door.
    let code = "pub struct Docs { writer: Writer }
        impl Writer {
            pub fn b4d_in(docs: &mut Docs) -> &mut Writer { &mut docs.writer }
            pub(crate) fn b4d_boxed(docs: Option<&mut Box<Docs>>) {}
            fn own(docs: &mut Docs) {}
            pub fn read(docs: &Docs) {}
        }
        impl Default for Writer { fn default() -> Self { todo!() } }
        impl From<&mut Docs> for Writer { fn from(docs: &mut Docs) -> Self { todo!() } }";
    assert_eq!(
        of(&syn::parse_file(code).unwrap(), "Docs"),
        ["fn b4d_in", "fn b4d_boxed", "impl From fn from"]
    );
}

#[test]
fn a_trait_for_a_mut_reference_of_the_parent_is_a_door() {
    // COMP-11 (B4D-13, fix review): the probe of the critic, a trait `impl` for `&mut Docs`: its
    // function with a `self` receiver gives a way into the children.
    let code = "pub struct Docs { writer: Writer }
        impl<'a> OpenWriter<'a> for &'a mut Docs { fn open_writer(self) -> &'a mut Writer { &mut self.writer } }
        impl<'a> Named for &'a Docs { fn name(self) -> String { todo!() } }";
    assert_eq!(
        of(&syn::parse_file(code).unwrap(), "Docs"),
        ["impl OpenWriter fn open_writer"]
    );
}

#[test]
fn only_a_private_part_of_the_group_is_home() {
    // COMP-11, COMP-2 (#363, review R-1, R-2): a `pub(super)` function on the parent stays inside
    // it only in a private part of its group (`mod said;`), a method and a free function alike.
    // In the file of a child component of the pillar (`pub(in crate::core::agent) mod titles;`)
    // and in the `mod.rs` of the group itself, it is a door.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("doors-private-parts");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("agent")).unwrap();
    fs::write(
        dir.join("agent/mod.rs"),
        "mod said; pub(in crate::core::agent) mod titles;
        pub struct Agent { hold: u8 }
        impl Agent { pub fn update(&mut self, msg: Msg) {} pub(super) fn in_mod(&mut self) {} }
        pub(super) fn free_in_mod(a: &mut Agent) {}",
    )
    .unwrap();
    fs::write(
        dir.join("agent/said.rs"),
        "impl Agent { pub(super) fn method(&mut self) {} }
        pub(super) fn free(group: &mut Agent) {}",
    )
    .unwrap();
    fs::write(
        dir.join("agent/titles.rs"),
        "pub(super) fn x(a: &mut super::Agent) {}
        impl super::Agent { pub(super) fn y(&mut self) {} }",
    )
    .unwrap();
    let file = |name: &str| dir.join("agent").join(name).display().to_string();
    assert_eq!(
        of_the_files(&dir, "Agent"),
        [
            format!("{}: fn in_mod", file("mod.rs")),
            format!("{}: fn free_in_mod", file("mod.rs")),
            format!("{}: fn x", file("titles.rs")),
            format!("{}: fn y", file("titles.rs")),
        ]
    );
}
