//! The checks of the core that ADR 0050 drops with `tests/core-baseline.toml` (12a.3): the counts
//! of `view_takes_mut_app` (VIEW-1, then the compiler and the type pins of the view), `frame_reads`
//! (MOUSE-2), `app_methods` (COMP-1) and `test_arrange` (MODEL-3), the loop that calls no handler
//! (MSG-2, then the narrow interface of the core) and the view that names no renderer (VIEW-4).
//! The kept checks are in `tea_rules`.

use std::path::{Path, PathBuf};

use crate::tea_rules::{CORE, code, lines_with, sources, with_uses};
use std::fs;
use syn::visit::Visit;

#[path = "core_source/renderers.rs"]
mod renderers;
#[path = "core_source/wrapped.rs"]
mod wrapped;
#[path = "core_source/writes.rs"]
mod writes;

/// The methods of `impl App` blocks of one file.
#[derive(Default)]
struct AppMethods(usize);

impl<'ast> Visit<'ast> for AppMethods {
    fn visit_item_impl(&mut self, block: &'ast syn::ItemImpl) {
        let of_app = matches!(&*block.self_ty, syn::Type::Path(path) if path.path.is_ident("App"));
        if of_app && block.trait_.is_none() {
            self.0 += block
                .items
                .iter()
                .filter(|item| matches!(item, syn::ImplItem::Fn(_)))
                .count();
        }
    }
}

fn app_methods(files: &[(PathBuf, String)]) -> Vec<(String, usize)> {
    let count = |text: &String| {
        let mut methods = AppMethods::default();
        methods.visit_file(&syn::parse_file(text).expect("a source file of the core parses"));
        methods.0
    };
    files
        .iter()
        .map(|(path, text)| (path.display().to_string(), count(text)))
        .filter(|(_, n)| *n > 0)
        .collect()
}

fn check(key: &str, found: &[(String, usize)]) {
    check_in("tests/core-baseline.toml", key, found);
}

/// The total of `found` is the number of `key` in the file `baseline_file`, exactly.
pub(crate) fn check_in(baseline_file: &str, key: &str, found: &[(String, usize)]) {
    let text = fs::read_to_string(zendo_checks::at(baseline_file)).unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table[key].as_integer().unwrap()).unwrap();
    let total: usize = found.iter().map(|(_, n)| n).sum();
    let list: Vec<String> = found
        .iter()
        .map(|(path, n)| format!("{n:4} {path}"))
        .collect();
    assert_eq!(
        total,
        baseline,
        "`{key}` in {baseline_file} is {baseline}, the code has {total}:\n{}",
        list.join("\n")
    );
}

#[test]
fn the_writes_of_the_tests_into_the_model_are_the_baseline() {
    // MODEL-3: a test changes the model through messages and the steps of the driver; `arrange`
    // writes the world of a test that no message makes yet, one write a call, and a step writes
    // nothing itself. The calls are found in the syntax tree, in any form (B4D-2, B4D-11).
    let mut files = Vec::new();
    sources(Path::new("tests"), &mut files);
    files.sort();
    let writes: Vec<(String, writes::Writes)> = files
        .iter()
        .map(|path| {
            (
                path.display().to_string(),
                writes::of(&fs::read_to_string(zendo_checks::at(path)).unwrap()),
            )
        })
        .collect();
    let blocks: Vec<String> = writes
        .iter()
        .flat_map(|(path, w)| w.bad.iter().map(move |bad| format!("{path}: {bad}")))
        .collect();
    assert!(
        blocks.is_empty(),
        "a step that is no call of zendo, or an `arrange` that is no write of one path: {blocks:#?}"
    );
    let arranges: Vec<(String, usize)> = writes
        .iter()
        .filter(|(_, w)| w.arranges > 0)
        .map(|(path, w)| (path.clone(), w.arranges))
        .collect();
    check("test_arrange", &arranges);
}

#[test]
fn the_draw_functions_that_change_state_are_the_baseline() {
    // VIEW-1: a function of the view takes the app only to read it. The wrapper of the view in
    // `src/core/app` is a draw function too: a draw function of the core, in any of its folders,
    // that takes `&mut App` counts, also with a signature on several lines.
    let mut found = lines_with(&code(&["src/core/ui"]), &["&mut App"]);
    let outside: Vec<(PathBuf, String)> = code(&CORE)
        .into_iter()
        .filter(|(path, _)| !path.starts_with("src/core/ui"))
        .collect();
    found.extend(
        outside
            .iter()
            .map(|(path, text)| {
                (
                    path.display().to_string(),
                    wrapped::draws_with_mut_app(text),
                )
            })
            .filter(|(_, n)| *n > 0),
    );
    check("view_takes_mut_app", &found);
}

/// The lines of `files` that read the last frame: the frame of the view, its places or the cache
/// of a draw, also through a group of a `use` (issue #304); a method chain on several lines is
/// one line.
fn frame_reads(files: Vec<(PathBuf, String)>) -> Vec<(String, usize)> {
    let marks = [
        "self.frame.",
        ".frame.",
        "ui::Frame",
        "ratatui::Frame",
        ".hits()",
        "ui::Cache",
        "&mut Cache",
        "&Cache",
    ];
    let files: Vec<(PathBuf, String)> = with_uses(files)
        .into_iter()
        .map(|(path, text)| (path, wrapped::chains_joined(&text)))
        .collect();
    lines_with(&files, &marks)
}

#[test]
fn the_reads_of_the_last_frame_are_the_baseline() {
    // MOUSE-2, LAYOUT-2: the code of the state takes no geometry from the last draw. The model
    // has no field `frame` any more; what a draw leaves is the frame of the view (`ui::Frame`)
    // and its places (`hits`), which only the wrapper of the draw names: it gives them to the
    // runtime. A line of the state that names the frame, its places or the cache of a draw counts.
    check("frame_reads", &frame_reads(code(&["src/core/app"])));
}

// MOUSE-2, issue #304: a frame or a cache of the view that a group of a `use` brings counts.
#[test]
fn a_frame_from_a_group_of_a_use_is_a_read() {
    let file = (
        PathBuf::from("src/core/app/a.rs"),
        "use crate::core::ui::{Cache, Frame};\nfn f(fr: Frame, c: Cache) {}\n".to_string(),
    );
    assert_eq!(
        frame_reads(vec![file]),
        [("src/core/app/a.rs".to_string(), 2)]
    );
}

#[test]
fn the_methods_of_the_one_large_state_are_the_baseline() {
    // COMP-1: each component has its own `update`; the state has no method that reaches each part.
    check("app_methods", &app_methods(&code(&CORE)));
}

#[test]
fn each_event_goes_through_update() {
    // MSG-2: the loop gives each event to `update` as a message, and calls no handler itself.
    // A call of a handler, with a path or imported by `use`: the name at a word boundary.
    let handlers = [
        "on_key",
        "on_paste",
        "on_mouse",
        "on_focus",
        "on_agent",
        "edge_scroll",
    ];
    let calls = |line: &str| {
        handlers.iter().any(|name| {
            line.match_indices(&format!("{name}("))
                .any(|(at, _)| !line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_'))
        })
    };
    let direct: Vec<(String, usize)> = code(&["src/runtime"])
        .into_iter()
        .filter(|(path, _)| {
            let path = path.to_string_lossy();
            [
                "src/runtime/platform/event_loop",
                "src/runtime/platform/terminal",
                "src/runtime/terminal",
            ]
            .iter()
            .any(|loop_file| path.contains(loop_file))
        })
        .collect::<Vec<_>>()
        .iter()
        .map(|(path, text)| {
            (
                path.display().to_string(),
                text.lines().filter(|line| calls(line)).count(),
            )
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    assert!(
        direct.is_empty(),
        "the loop calls a handler of the state directly: {direct:?}"
    );
}

// VIEW-4 (S81-83, S81-121, B4D-12): the view calls no renderer: it takes the rows of markdown, of
// code and of a diff from the model or the cache of the view. The renderers are found in the
// syntax tree: a `use` with braces, a rename or a glob, and a module alias, name them too.
#[test]
fn the_view_names_no_renderer() {
    let mut files = Vec::new();
    sources(Path::new("src/core/ui"), &mut files);
    files.sort();
    let module =
        renderers::Uses::of(&fs::read_to_string(zendo_checks::at("src/core/ui/mod.rs")).unwrap());
    let found: Vec<String> = files
        .iter()
        .flat_map(|path| {
            renderers::named(
                &fs::read_to_string(zendo_checks::at(path)).unwrap(),
                &module,
            )
            .into_iter()
            .map(move |what| format!("{}: {what}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "a file of the view names a renderer: {found:#?}"
    );
}
