//! The move to the core and the runtime (ADR 0028, docs/milestones/tea-architecture.md): the
//! number of each old pattern that is still in the code of the TUI. Each number is equal to its
//! baseline in `tests/core-baseline.toml`: a new use of an old pattern fails, and a stage that
//! removes uses lowers the number. At the end of the move each number is 0, and the strict checks
//! of `tests/tea_demo_source.rs` take the place of this file.

use std::path::{Path, PathBuf};

use syn::visit::Visit;

/// The code that becomes the core.
const CORE: [&str; 3] = ["src/app", "src/ui", "src/agent/work"];

/// Marks of IO in a line of code (CORE-1).
const IO: [&str; 31] = [
    "std::fs", "fs::", "File::", "read_to_string", "std::process", "Command::new", "std::thread", "thread::spawn", "mpsc", "tokio::",
    "Notify", "std::env", "env::var", "crate::atomic", ".save(", "notes::load", "load_all", "UserConfig::", ".exists()", ".is_file()",
    "metadata(", "read_dir", "git_branch", "git_head", ".send(", "cli.write", "paste()", "paste_image(", "select::copy", "load_from(", "try_recv",
];

/// Reads of a clock (CORE-1, MSG-3).
const CLOCK: [&str; 6] = ["Instant::now", "Local::now", "SystemTime::now", "Utc::now", ".elapsed()", "::elapsed("];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") && !path.to_string_lossy().ends_with("_tests.rs") {
            out.push(path);
        }
    }
}

/// The files of `folders` with their code lines: no comment line counts.
fn code(folders: &[&str]) -> Vec<(PathBuf, String)> {
    let mut paths = Vec::new();
    folders.iter().for_each(|folder| sources(Path::new(folder), &mut paths));
    paths.sort();
    let lines = |text: String| text.lines().filter(|line| !line.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
    paths.into_iter().map(|path| (path.clone(), lines(std::fs::read_to_string(path).unwrap()))).collect()
}

/// The lines that hold one of `marks`, for each file that has one.
fn lines_with(files: &[(PathBuf, String)], marks: &[&str]) -> Vec<(String, usize)> {
    let count = |text: &String| text.lines().filter(|line| marks.iter().any(|mark| line.contains(mark))).count();
    files.iter().map(|(path, text)| (path.display().to_string(), count(text))).filter(|(_, n)| *n > 0).collect()
}

/// The methods of `impl App` blocks of one file.
#[derive(Default)]
struct AppMethods(usize);

impl<'ast> Visit<'ast> for AppMethods {
    fn visit_item_impl(&mut self, block: &'ast syn::ItemImpl) {
        let of_app = matches!(&*block.self_ty, syn::Type::Path(path) if path.path.is_ident("App"));
        if of_app && block.trait_.is_none() {
            self.0 += block.items.iter().filter(|item| matches!(item, syn::ImplItem::Fn(_))).count();
        }
    }
}

fn app_methods(files: &[(PathBuf, String)]) -> Vec<(String, usize)> {
    let count = |text: &String| {
        let mut methods = AppMethods::default();
        methods.visit_file(&syn::parse_file(text).expect("a source file of the core parses"));
        methods.0
    };
    files.iter().map(|(path, text)| (path.display().to_string(), count(text))).filter(|(_, n)| *n > 0).collect()
}

fn check(key: &str, found: &[(String, usize)]) {
    let text = std::fs::read_to_string("tests/core-baseline.toml").unwrap();
    let table: toml::Table = text.parse().unwrap();
    let baseline = usize::try_from(table[key].as_integer().unwrap()).unwrap();
    let total: usize = found.iter().map(|(_, n)| n).sum();
    let list: Vec<String> = found.iter().map(|(path, n)| format!("{n:4} {path}")).collect();
    assert_eq!(total, baseline, "`{key}` in tests/core-baseline.toml is {baseline}, the code has {total}:\n{}", list.join("\n"));
}

#[test]
fn the_lines_with_io_are_the_baseline() {
    check("io_lines", &lines_with(&code(&CORE), &IO));
}

#[test]
fn the_reads_of_a_clock_are_the_baseline() {
    check("clock_reads", &lines_with(&code(&CORE), &CLOCK));
}

#[test]
fn the_core_does_not_name_the_runtime() {
    // CORE-8, MSG-3: the clock of the runtime is one way back to a read of the time.
    let named = lines_with(&code(&CORE), &["runtime::", "crate::runtime"]);
    assert!(named.is_empty(), "the code of the core names the runtime: {named:?}");
}

#[test]
fn the_times_that_a_default_reads_are_the_baseline() {
    // CORE-1, CORE-6: until `init` gets the time from the runtime, a default value of the state
    // takes it from `At::default()`, which the runtime implements.
    check("default_times", &lines_with(&code(&CORE), &["At::default()"]));
}

#[test]
fn the_draw_functions_that_change_state_are_the_baseline() {
    // VIEW-1: a function of the view takes the app only to read it.
    check("view_takes_mut_app", &lines_with(&code(&["src/ui"]), &["&mut App"]));
}

#[test]
fn the_reads_of_the_last_frame_are_the_baseline() {
    // MOUSE-2, LAYOUT-2: the code of the state takes no geometry from the last draw.
    check("frame_reads", &lines_with(&code(&["src/app", "src/agent/work"]), &["self.frame.", ".frame."]));
}

#[test]
fn the_keys_in_the_code_are_the_baseline() {
    // KEYMAP-5: the single key that the core may name is `esc`.
    let files = code(&["src/app", "src/agent/work"]);
    let keys: Vec<(PathBuf, String)> = files.into_iter().map(|(path, text)| (path, text.replace("KeyCode::Esc", ""))).collect();
    check("key_literals", &lines_with(&keys, &["KeyCode::"]));
}

#[test]
fn the_methods_of_the_one_large_state_are_the_baseline() {
    // COMP-1: each component has its own `update`; the state has no method that reaches each part.
    check("app_methods", &app_methods(&code(&CORE)));
}

#[test]
fn each_event_goes_through_update() {
    // MSG-2: the loop gives each event to `update` as a message, and calls no handler itself.
    let handlers = ["app.on_key(", "app.on_paste(", "app.on_mouse(", "app.on_focus(", "app.on_agent(", "app.tick()", "app.poll_find(", "app.edge_scroll("];
    let direct = lines_with(&code(&["src/tui"]), &handlers);
    assert!(direct.is_empty(), "the loop calls a handler of the state directly: {direct:?}");
}
