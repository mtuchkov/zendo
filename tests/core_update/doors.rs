//! COMP-11: the ways into the children of a parent past a message.

use syn::visit::Visit;

/// The ways into the children past a message: the fields of a parent that are not private, and
/// its functions that are not private and give a `&mut`, or take `&mut self` and are not its
/// `update`: such a function can change a child with no message.
struct Doors {
    parent: &'static str,
    /// In the own `impl` of the parent.
    in_the_parent: bool,
    found: Vec<String>,
}

/// The doors of `parent` in the files of `dir`: its `impl` blocks can be in any file of its
/// module tree (`agent/reads.rs` of `Agent`), so each file is read (S13C-1).
pub fn of_the_files(dir: &std::path::Path, parent: &'static str) -> Vec<String> {
    let mut files = Vec::new();
    super::sources(dir, &mut files);
    files.sort();
    files.iter().flat_map(|file| of(&super::parse(file), parent).into_iter().map(move |what| format!("{}: {what}", file.display()))).collect()
}

/// The doors of `parent` in `file`.
pub fn of(file: &syn::File, parent: &'static str) -> Vec<String> {
    let mut doors = Doors { parent, in_the_parent: false, found: Vec::new() };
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
        let outer = self.in_the_parent;
        self.in_the_parent = item.trait_.is_none() && super::type_name(&item.self_ty).as_deref() == Some(self.parent);
        syn::visit::visit_item_impl(self, item);
        self.in_the_parent = outer;
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        let gives_mut = matches!(&function.sig.output, syn::ReturnType::Type(_, ty) if quote_mut(ty));
        let changes = function.sig.receiver().is_some_and(|receiver| receiver.reference.is_some() && receiver.mutability.is_some());
        let door = self.in_the_parent && function.sig.ident != "update" && (gives_mut || changes);
        if door && !matches!(function.vis, syn::Visibility::Inherited) && !super::of_tests(&function.attrs) {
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
