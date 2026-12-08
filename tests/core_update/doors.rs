//! COMP-11: the ways into the children of a parent past a message.

use syn::visit::Visit;

/// The ways into the children past a message: the fields of a parent that are not private, and
/// its functions that are not private and give a `&mut`, or take `&mut self` and are not its
/// `update`: such a function can change a child with no message. Also a free function that is
/// not private and takes the parent by `&mut`, and a function of a trait `impl` of the parent
/// (`AsMut`, `DerefMut`, `BorrowMut`) that takes `&mut self` or gives a `&mut` (B4D-3).
struct Doors {
    parent: &'static str,
    /// In an `impl` of the parent: none, or the name of its trait, empty for its own `impl`.
    in_the_parent: Option<String>,
    /// The file is a module right under the module of the parent: a `pub(super)` function in it
    /// stays inside the parent.
    home: bool,
    found: Vec<String>,
}

/// The doors of `parent` in the files of `dir`: its `impl` blocks can be in any file of its
/// module tree (`agent/reads.rs` of `Agent`), so each file is read (S13C-1).
pub fn of_the_files(dir: &std::path::Path, parent: &'static str) -> Vec<String> {
    let mut files = Vec::new();
    super::sources(dir, &mut files);
    files.sort();
    let declares = |file: &&std::path::PathBuf| std::fs::read_to_string(file).unwrap().contains(&format!("pub struct {parent} "));
    // The folder of the module of the parent: `docs.rs` and `docs/mod.rs` have `docs/`.
    let folder = files.iter().find(declares).map(|file| if file.ends_with("mod.rs") { file.parent().unwrap().to_path_buf() } else { file.with_extension("") });
    files.iter().flat_map(|file| of_in(&super::parse(file), parent, folder.as_deref() == file.parent()).into_iter().map(move |what| format!("{}: {what}", file.display()))).collect()
}

/// The doors of `parent` in `file`.
pub fn of(file: &syn::File, parent: &'static str) -> Vec<String> {
    of_in(file, parent, false)
}

/// The doors of `parent` in `file`, a module right under the module of the parent when `home`.
fn of_in(file: &syn::File, parent: &'static str, home: bool) -> Vec<String> {
    let mut doors = Doors { parent, in_the_parent: None, home, found: Vec::new() };
    doors.visit_file(file);
    doors.found
}

impl<'ast> Visit<'ast> for Doors {
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        if item.ident == self.parent {
            let open = item.fields.iter().filter(|field| !matches!(field.vis, syn::Visibility::Inherited));
            self.found.extend(open.map(|field| format!("field {}", field.ident.as_ref().map_or("_".into(), ToString::to_string))));
        }
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let trait_name = item.trait_.as_ref().map_or_else(String::new, |(_, path, _)| path.segments.last().map_or_else(String::new, |s| s.ident.to_string()));
        let outer = self.in_the_parent.take();
        self.in_the_parent = (super::type_name(&item.self_ty).as_deref() == Some(self.parent)).then_some(trait_name);
        syn::visit::visit_item_impl(self, item);
        self.in_the_parent = outer;
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        let Some(trait_name) = &self.in_the_parent else { return };
        let gives_mut = matches!(&function.sig.output, syn::ReturnType::Type(_, ty) if quote_mut(ty));
        let changes = function.sig.receiver().is_some_and(|receiver| receiver.reference.is_some() && receiver.mutability.is_some());
        // The function of a trait is as open as the trait.
        let open = !trait_name.is_empty() || !matches!(function.vis, syn::Visibility::Inherited);
        if function.sig.ident != "update" && (gives_mut || changes) && open && !super::of_tests(&function.attrs) {
            let of_trait = if trait_name.is_empty() { String::new() } else { format!("impl {trait_name} ") };
            self.found.push(format!("{of_trait}fn {}", function.sig.ident));
        }
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        // The root functions that take `&mut App` are the design of the root; another parent has
        // only its `update` as a way in.
        let takes_the_parent = function.sig.inputs.iter().any(|input| matches!(input, syn::FnArg::Typed(typed) if matches!(&*typed.ty, syn::Type::Reference(r) if r.mutability.is_some() && super::type_name(&r.elem).as_deref() == Some(self.parent))));
        let door = self.parent != "App" && takes_the_parent && function.sig.ident != "update";
        let inside = match &function.vis {
            syn::Visibility::Inherited => true,
            syn::Visibility::Restricted(to) => self.home && to.path.is_ident("super"),
            syn::Visibility::Public(_) => false,
        };
        if door && !inside && !super::of_tests(&function.attrs) {
            self.found.push(format!("fn {}", function.sig.ident));
        }
    }
}

/// A type with a `&mut` in it.
fn quote_mut(ty: &syn::Type) -> bool {
    struct Mut(bool);
    impl<'ast> Visit<'ast> for Mut {
        fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
            self.0 |= reference.mutability.is_some();
            syn::visit::visit_type_reference(self, reference);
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
    assert_eq!(of(&syn::parse_file(code).unwrap(), "Docs"), ["field open", "fn m6_poke", "fn m6_crate", "fn writer_mut"]);
}

#[test]
fn a_door_in_a_second_impl_of_a_parent_in_another_file_counts() {
    // COMP-11 (S13C-1): the mutation of the review, `m6_door` in the `impl Agent` of
    // `agent/reads.rs`.
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("doors-second-impl");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("agent")).unwrap();
    std::fs::write(dir.join("agent.rs"), "pub struct Agent { hold: Option<u8> } impl Agent { pub fn update(&mut self, msg: Msg) {} }").unwrap();
    std::fs::write(dir.join("agent/reads.rs"), "impl Agent { pub fn hold(&self) -> Option<u8> { self.hold } pub fn m6_door(&mut self) { self.hold = None; } }").unwrap();
    std::fs::write(dir.join("jobs.rs"), "impl Jobs { pub fn poke(&mut self) {} }").unwrap();
    assert_eq!(of_the_files(&dir, "Agent"), [format!("{}: fn m6_door", dir.join("agent/reads.rs").display())]);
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
    assert_eq!(of(&syn::parse_file(code).unwrap(), "Docs"), ["fn b4d_door", "fn b4d_poke", "impl AsMut fn as_mut", "impl DerefMut fn deref_mut"]);
    // A `pub(super)` function of a module right under the module of the parent stays inside it.
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("doors-free-functions");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::fs::write(dir.join("docs.rs"), "pub struct Docs { writer: Writer } pub(super) fn out(docs: &mut Docs) {}").unwrap();
    std::fs::write(dir.join("docs/loads.rs"), "pub(super) fn save(docs: &mut Docs) {} pub(crate) fn b4d(docs: &mut Docs) {}").unwrap();
    assert_eq!(of_the_files(&dir, "Docs"), [format!("{}: fn b4d", dir.join("docs/loads.rs").display()), format!("{}: fn out", dir.join("docs.rs").display())]);
}
