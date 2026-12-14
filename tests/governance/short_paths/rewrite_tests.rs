//! The rewrite of the short paths on fixtures (issue #304).

use std::collections::BTreeSet;

use super::{Known, rewrite, to_format};

fn known() -> Known {
    let set = |names: &[&str]| {
        names
            .iter()
            .map(|n| n.to_string())
            .collect::<BTreeSet<String>>()
    };
    let wraps = [("News", "Library"), ("Cmd", "Library")]
        .iter()
        .map(|(e, v)| (e.to_string(), v.to_string()))
        .collect();
    Known {
        roots: set(&["crate", "std", "zendo"]),
        ambiguous: set(&["News", "Cmd", "Msg", "Result", "Error", "Option"]),
        wraps,
    }
}

fn module(path: &str) -> Vec<String> {
    path.split("::").map(str::to_string).collect()
}

/// The text of `text`, the file of the module `at`, after the rewrite.
fn after(text: &str, at: &str) -> String {
    rewrite(text, &module(at), &known()).map_or_else(|| text.to_string(), |done| done.text)
}

// Issue #304: a type with a free name gets a `use` of the type; a name that two places define
// keeps its module; a function keeps its module; two modules of one name get names with their
// parents (`as`); a name that an item of the file has keeps its module.
#[test]
fn a_clash_keeps_the_module_or_takes_a_name_with_as() {
    let text = "use std::path::Path;\n\nstruct Opened;\n\nfn f(p: &Path) -> crate::core::docs::News {\n    let _ = crate::core::library::News::Seen;\n    let _ = crate::docs::News::Gone;\n    let _ = crate::docs::disk::Opened::default();\n    let _ = crate::core::shared::Ticket::default();\n    let _ = std::fs::read(p);\n    crate::core::docs::News::Large\n}\n";
    let want = "use std::path::Path;\nuse crate::docs as crate_docs;\nuse crate::core::{docs as core_docs, library};\nuse crate::core::shared::Ticket;\nuse crate::docs::disk;\nuse std::fs;\n\nstruct Opened;\n\nfn f(p: &Path) -> core_docs::News {\n    let _ = library::News::Seen;\n    let _ = crate_docs::News::Gone;\n    let _ = disk::Opened::default();\n    let _ = Ticket::default();\n    let _ = fs::read(p);\n    core_docs::News::Large\n}\n";
    assert_eq!(after(text, "crate::core::app"), want);
    // A function or a macro named as a crate hides no path of the crate.
    let text = "use proptest::prelude::proptest;\n\nfn zendo() {\n    zendo::setup::doctor::run();\n    proptest::sample::select(1);\n}\n";
    let want = "use proptest::prelude::proptest;\nuse proptest::sample;\nuse zendo::setup::doctor;\n\nfn zendo() {\n    doctor::run();\n    sample::select(1);\n}\n";
    let known = Known {
        roots: ["crate", "zendo", "proptest"].map(String::from).into(),
        ..known()
    };
    assert_eq!(
        rewrite(text, &module("crate"), &known)
            .map(|d| d.text)
            .as_deref(),
        Some(want)
    );
    // Two names with their parents that are the same take more names of their paths.
    let text = "fn f() {\n    let _ = std::sync::mpsc::channel::<u8>();\n    let _ = zendo::sync::mpsc::channel::<u8>();\n}\n";
    let want = "use std::sync::mpsc as std_sync_mpsc;\nuse zendo::sync::mpsc as zendo_sync_mpsc;\n\nfn f() {\n    let _ = std_sync_mpsc::channel::<u8>();\n    let _ = zendo_sync_mpsc::channel::<u8>();\n}\n";
    assert_eq!(after(text, "crate"), want);
}

// Issue #304: a path in the arguments of a macro is short too; the text of `stringify!`, the
// fixture of `parse_quote!` and the body of `macro_rules!` stay, and so does a path after `$`.
#[test]
fn a_path_in_a_macro_is_short_and_a_macro_of_text_stays() {
    let text = "use std::fmt;\n\nmacro_rules! made {\n    () => { $crate::core::docs::Docs::default() };\n}\n\nfn f() {\n    assert_eq!(crate::core::docs::Docs::default(), made!());\n    let _ = format!(\"{:?}\", std::time::Instant::now());\n    let _ = stringify!(crate::core::docs::Docs);\n    assert!(f(syn::parse_quote!(crate::core::docs::Docs)));\n}\n";
    let want = "use std::fmt;\nuse crate::core::docs::Docs;\nuse std::time::Instant;\n\nmacro_rules! made {\n    () => { $crate::core::docs::Docs::default() };\n}\n\nfn f() {\n    assert_eq!(Docs::default(), made!());\n    let _ = format!(\"{:?}\", Instant::now());\n    let _ = stringify!(crate::core::docs::Docs);\n    assert!(f(syn::parse_quote!(crate::core::docs::Docs)));\n}\n";
    assert_eq!(after(text, "crate::core::app"), want);
}

// Issue #304: a path in the arguments of an attribute is short too; a condition stays.
#[test]
fn a_path_in_an_attribute_is_short() {
    let text = "#[derive(SmartDefault)]\nstruct S {\n    #[default(crate::core::music::Output::System)]\n    out: crate::core::music::Output,\n    #[cfg(feature = \"crate::core::music::Output\")]\n    on: bool,\n}\n";
    let want = "use crate::core::music::Output;\n\n#[derive(SmartDefault)]\nstruct S {\n    #[default(Output::System)]\n    out: Output,\n    #[cfg(feature = \"crate::core::music::Output\")]\n    on: bool,\n}\n";
    assert_eq!(after(text, "crate::runtime"), want);
}

// Issue #304: a `use` item stays as it is, and a path that it names takes its name; a new name
// of the same module joins a private `use` item of that module.
#[test]
fn a_path_in_a_use_stays_and_its_name_serves_the_paths() {
    let text = "use crate::core::docs::Docs as Group;\nuse std::path::Path;\npub use crate::core::library::Library;\n\nfn f(_: &std::path::PathBuf, _: &std::path::Path) -> crate::core::docs::Docs {\n    use crate::core::tree::FileTree;\n    Group::default()\n}\n";
    let want = "use crate::core::docs::Docs as Group;\nuse std::path::{Path, PathBuf};\npub use crate::core::library::Library;\n\nfn f(_: &PathBuf, _: &Path) -> Group {\n    use crate::core::tree::FileTree;\n    Group::default()\n}\n";
    assert_eq!(after(text, "crate::core::app"), want);
}

// Issue #304: the rewrite edits only the text of the paths, so a file that waits for rustfmt
// keeps its layout, and the run formats only the changed files that the list does not name.
#[test]
fn a_file_on_the_unformatted_list_keeps_its_layout() {
    let text =
        "fn  f( )  ->  crate::core::docs::Docs   {   crate::core::docs::Docs::default( )   }\n";
    let want = "use crate::core::docs::Docs;\n\nfn  f( )  ->  Docs   {   Docs::default( )   }\n";
    assert_eq!(after(text, "crate::core::app"), want);
    let changed = ["src/a.rs".to_string(), "src/b.rs".to_string()];
    assert_eq!(to_format(&changed, "src/a.rs\nsrc/c.rs\n"), [&changed[1]]);
}

// Issue #304: a second run of the rewrite changes nothing.
#[test]
fn a_second_run_changes_nothing() {
    let text = "use std::fmt;\n\nfn f() -> crate::core::docs::News {\n    let _ = std::fs::read(\"a\");\n    assert!(crate::core::app::Msg::Docs(crate::core::docs::News::Library(crate::core::library::News::Seen)).is_docs());\n    crate::core::docs::News::Large\n}\n";
    let once = after(text, "crate::core::tree");
    assert_ne!(once, text);
    assert!(
        rewrite(&once, &module("crate::core::tree"), &known()).is_none(),
        "the second run changed:\n{once}"
    );
}

// Issue #304: the wrap of a child of the docs group becomes the constructor of the root; a
// variant with no `From` keeps its path in the constructor; a pattern stays.
#[test]
fn a_wrap_of_the_docs_group_becomes_the_constructor_of_the_root() {
    let text = "use crate::core::docs;\n\nfn f(app: &mut App, c: &Cmd) {\n    app.send(Msg::Docs(crate::core::docs::News::Library(crate::core::library::News::Seen)));\n    app.run(Cmd::Docs(docs::Cmd::Tabs { session: 1 }));\n    assert!(matches!(c, Cmd::Docs(docs::Cmd::Library(_))));\n    assert!(app.sent(Msg::Docs(docs::News::Library(\n        crate::core::library::News::Seen,\n    ))));\n}\n";
    let want = "use crate::core::{docs, library};\n\nfn f(app: &mut App, c: &Cmd) {\n    app.send(Msg::docs(library::News::Seen));\n    app.run(Cmd::docs(docs::Cmd::Tabs { session: 1 }));\n    assert!(matches!(c, Cmd::Docs(docs::Cmd::Library(_))));\n    assert!(app.sent(Msg::docs(\n        library::News::Seen,\n    )));\n}\n";
    assert_eq!(after(text, "crate::core::app::step"), want);
}

// Issue #304: a path under `#[cfg]` gets a `use` under the same condition; a path of the module
// of the file or of its child needs no `use`.
#[test]
fn a_path_under_cfg_gets_a_use_under_cfg_and_a_path_of_the_module_none() {
    let text = "use std::fmt;\n\nfn f() -> crate::core::docs::Docs {\n    #[cfg(unix)]\n    let _ = std::os::unix::fs::MetadataExt::dev;\n    let _ = crate::core::docs::large::News::Read;\n    crate::core::docs::Docs::default()\n}\n";
    let want = "use std::fmt;\n#[cfg(unix)]\nuse std::os::unix::fs::MetadataExt;\n\nfn f() -> Docs {\n    #[cfg(unix)]\n    let _ = MetadataExt::dev;\n    let _ = large::News::Read;\n    Docs::default()\n}\n";
    assert_eq!(after(text, "crate::core::docs"), want);
    // A C type of libc is a type, so its constant has a path of two names, which stays.
    let known = Known {
        roots: ["crate", "libc"].map(String::from).into(),
        ..known()
    };
    assert!(
        rewrite(
            "fn f() -> i32 {\n    libc::c_int::MAX\n}\n",
            &module("crate"),
            &known
        )
        .is_none()
    );
}
