//! TEMPORARY until step C5 of the plan of real boundaries (#177, #191): then the crates of ADR 0049
//! stand, the compiler refuses a path up a layer, and this file goes.
//!
//! The layers of the crates of ADR 0049, still in one crate: each module of `src` gets the layer of
//! its future crate, and a path may point only down. Base (`core::shared`, `core::ui::memo`,
//! `text`, `keys`) uses nothing above it; the core (`core`, `responsiveness`) uses base; the
//! runtime (the IO and the libraries) uses the core and base; the root (`main`, `lib.rs`, the
//! mocks, `setup::doctor`) uses all. The helpers of the tests (`test_folder`, `testing`) use
//! nothing of zendo, and every layer may use them; the demo is a world of its own. The paths are
//! read as `tea_demo_source` reads them: from the syntax, in a `use`, in the code and in a macro,
//! also in a test, which moves up to the layer that it uses.

use std::collections::BTreeMap;
use std::fs;
use std::iter;
use std::path::{Path, PathBuf};

use syn::ext::IdentExt;

use crate::tea_demo_source::{Named, crates, named_in_text};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Layer {
    /// The helpers of the tests, the future `zendo-test-support`.
    Support,
    Base,
    Core,
    Runtime,
    Root,
    /// `zendo-tea-demo`, which depends on no zendo crate and which no zendo crate uses.
    Demo,
}

/// The layer of each module, by its path from the crate; the longest prefix wins.
const LAYERS: [(&str, Layer); 23] = [
    ("crate::test_folder", Layer::Support),
    ("crate::testing", Layer::Support),
    ("crate::text", Layer::Base),
    ("crate::keys", Layer::Base),
    ("crate::core::shared", Layer::Base),
    ("crate::core::ui::memo", Layer::Base),
    ("crate::core", Layer::Core),
    ("crate::responsiveness", Layer::Core),
    ("crate::runtime", Layer::Runtime),
    ("crate::agent", Layer::Runtime),
    ("crate::atomic", Layer::Runtime),
    ("crate::board", Layer::Runtime),
    ("crate::docs", Layer::Runtime),
    ("crate::lsp", Layer::Runtime),
    ("crate::mcp", Layer::Runtime),
    ("crate::procs", Layer::Runtime),
    ("crate::repo", Layer::Runtime),
    ("crate::session", Layer::Runtime),
    ("crate::telemetry", Layer::Runtime),
    ("crate::setup", Layer::Runtime),
    ("crate::setup::doctor", Layer::Root),
    ("crate", Layer::Root),
    ("crate::tea_demo", Layer::Demo),
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The layer of the module `path`. `crate` alone is `lib.rs`, the root.
fn layer(path: &[String]) -> Layer {
    LAYERS
        .iter()
        .filter(|(prefix, _)| {
            let prefix: Vec<&str> = prefix.split("::").collect();
            path.len() >= prefix.len() && path.iter().zip(&prefix).all(|(a, b)| a == b)
        })
        .max_by_key(|(prefix, _)| prefix.len())
        .map_or(Layer::Root, |(_, layer)| *layer)
}

/// True if code of the layer `from` may name a module of the layer `to`.
fn may_use(from: Layer, to: Layer) -> bool {
    match (from, to) {
        (Layer::Root, _) => true,
        (Layer::Demo, _) | (_, Layer::Demo) => from == to,
        _ => to <= from || to == Layer::Support,
    }
}

/// The module of each file of the library, found from `src/lib.rs` through each `mod x;` and its
/// `#[path]`, so that `super` resolves as rustc resolves it.
fn modules() -> BTreeMap<PathBuf, Vec<String>> {
    let mut found = BTreeMap::new();
    let mut files = vec![(root().join("src/lib.rs"), vec!["crate".to_owned()])];
    while let Some((file, module)) = files.pop() {
        let text = fs::read_to_string(&file).unwrap();
        let syntax = syn::parse_file(&text).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let own_dir = |name: &str| name == "lib" || name == "mod";
        let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
        let parent = file.parent().unwrap().to_path_buf();
        let children = if own_dir(&stem) {
            parent.clone()
        } else {
            parent.join(&stem)
        };
        declared(&syntax.items, &module, &parent, &children, &mut files);
        found.insert(file, module);
    }
    found
}

/// Push each file that the modules of `items` declare, with its module. `at` is the folder of a
/// `#[path]`, and `dir` the folder of a module with no `#[path]`.
fn declared(
    items: &[syn::Item],
    module: &[String],
    at: &Path,
    dir: &Path,
    files: &mut Vec<(PathBuf, Vec<String>)>,
) {
    for item in items {
        let syn::Item::Mod(item) = item else { continue };
        let name = item.ident.unraw().to_string();
        let inner: Vec<String> = module.iter().cloned().chain([name.clone()]).collect();
        if let Some((_, items)) = &item.content {
            declared(items, &inner, &dir.join(&name), &dir.join(&name), files);
            continue;
        }
        let path = item.attrs.iter().find_map(|attr| match &attr.meta {
            syn::Meta::NameValue(pair) if pair.path.is_ident("path") => match &pair.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(path),
                    ..
                }) => Some(path.value()),
                _ => None,
            },
            _ => None,
        });
        let file = match path {
            Some(path) => at.join(path),
            None if dir.join(format!("{name}.rs")).is_file() => dir.join(format!("{name}.rs")),
            None => dir.join(&name).join("mod.rs"),
        };
        files.push((file, inner));
    }
}

/// Each path of a file of the library to a module of a higher layer. The binaries (`main`, the
/// mocks) are crates above the library, and no `mod` of `lib.rs` reaches them.
fn upward() -> Vec<String> {
    let crates = crates();
    let mut found = Vec::new();
    for (file, module) in modules() {
        let relative = file.strip_prefix(root()).unwrap().display().to_string();
        let text = fs::read_to_string(&file).unwrap();
        found
            .extend(up_in(&text, &relative, &module, &crates).map(|up| format!("{relative} {up}")));
    }
    found.sort();
    found.dedup();
    found
}

/// Each path of the source `text` of the file `name`, the module `module`, to a module of a higher
/// layer, as `(<layer>): <path> (<layer>)`.
fn up_in(
    text: &str,
    name: &str,
    module: &[String],
    crates: &[String],
) -> impl Iterator<Item = String> {
    let from = layer(module);
    named_in_text(text, name, module, crates)
        .into_iter()
        .filter_map(|name| match name {
            Named::Own(path) => Some(path),
            // The library can name itself as the crate `zendo` (`extern crate self as zendo`).
            Named::Outer(path) if path[0] == "zendo" => Some(
                iter::once("crate".to_owned())
                    .chain(path[1..].to_vec())
                    .collect(),
            ),
            _ => None,
        })
        .map(move |path| (layer(&path), path))
        .filter(move |(to, _)| !may_use(from, *to))
        .map(move |(to, path)| format!("({from:?}): {} ({to:?})", path.join("::")))
}

#[test]
fn a_path_up_is_found_in_each_form() {
    // ADR 0049 (Layers): planted paths from a module of base up to the core and the runtime: a
    // `use`, a path in the code, `super`, a path in a macro, and a path through the name of the
    // crate (`extern crate self as zendo`). A path down or into a crate outside passes.
    let module: Vec<String> = ["crate", "text", "plant"].map(String::from).to_vec();
    let text = "use crate::core::app::App;
                use crate::core::shared::At;
                fn f() {
                    super::super::runtime::platform::clock::now();
                    println!(\"{}\", crate::lsp::x());
                    zendo::docs::disk::look();
                    std::fs::read(\"a\");
                    crate::text::ink::lay();
                }
";
    let found: Vec<String> = up_in(text, "src/text/plant.rs", &module, &crates()).collect();
    assert_eq!(
        found,
        [
            "(Base): crate::core::app::App (Core)",
            "(Base): crate::runtime::platform::clock::now (Runtime)",
            "(Base): crate::lsp::x (Runtime)",
            "(Base): crate::docs::disk::look (Runtime)",
        ]
    );
}

#[test]
#[should_panic(expected = "src/text/plant.rs: ")]
fn a_file_that_does_not_parse_is_named() {
    // ADR 0049 (Layers): a syntax error in `src` fails the guard with the name of its file.
    let module: Vec<String> = ["crate", "text", "plant"].map(String::from).to_vec();
    let _ = up_in("fn (", "src/text/plant.rs", &module, &crates()).count();
}

#[test]
fn each_top_module_has_a_layer() {
    // ADR 0049 (Layers): a new top module of `src` gets its layer here, not the root by default.
    let named = |module: &Vec<String>| LAYERS.iter().any(|(path, _)| *path == module.join("::"));
    let missing: Vec<String> = modules()
        .into_values()
        .filter(|module| module.len() == 2 && !named(module))
        .map(|module| module.join("::"))
        .collect();
    assert!(missing.is_empty(), "top modules with no layer: {missing:?}");
}

/// The paths up the layers that step C1 has not cut yet. WHEN a cut removes some, its commit
/// lowers the number; C1 ends at 0.
const LEFT: usize = 21;

#[test]
fn no_module_names_a_module_of_a_higher_layer() {
    // ADR 0049 (Layers, Tests): a path points down the layers only, also in a test.
    let found = upward();
    assert_eq!(
        found.len(),
        LEFT,
        "the paths up the layers of ADR 0049 are not as many as LEFT: {found:#?}"
    );
}
