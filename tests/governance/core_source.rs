//! The move to the core and the runtime (ADR 0028, docs/milestones/tea-architecture.md). The
//! checks of the stages that are done are strict: the core does no IO, reads no clock, holds no
//! handle and does not name the runtime. For the stages to come, the number of each old pattern
//! that is still in the code of the TUI is equal to its baseline in `tests/core-baseline.toml`:
//! a new use of an old pattern fails, and a stage that removes uses lowers the number.

use std::path::{Path, PathBuf};

use crate::{exceptions, pillars};
use std::fmt::Debug;
use std::fs;
use syn::visit;
use syn::visit::Visit;
use zendo::core::app;
use zendo::core::app::{App, step};

#[path = "core_source/paths.rs"]
pub(crate) mod paths;
#[path = "core_source/renderers.rs"]
mod renderers;
#[path = "core_source/runtime_paths.rs"]
mod runtime_paths;
#[path = "core_source/use_paths.rs"]
mod use_paths;
#[path = "core_source/wrapped.rs"]
mod wrapped;
#[path = "core_source/writes.rs"]
mod writes;

/// The code that becomes the core.
const CORE: [&str; 1] = ["src/core"];

/// The models outside the core that stay free of IO, a clock and a handle: data and pure functions,
/// as the core. The windows of a large document and the links are used by the core; the parsers of
/// the JSON answers of the language servers (`lsp::symbols`, `answers`, `progress`, `tokens`) are
/// used by the runtime now, since the values of the servers are in `core::shared::lsp`. They stay
/// in the list: no other check scans them, and a read of the disk or a clock there would be a
/// defect of the same kind as one in the core.
const MODELS: [&str; 6] = [
    "src/text/windows",
    "src/lsp/symbols.rs",
    "src/lsp/answers.rs",
    "src/lsp/progress.rs",
    "src/lsp/tokens.rs",
    "src/docs/link_find.rs",
];

/// Marks of IO in a line of code (CORE-1): the file system, a process, a thread, the network,
/// the environment, the clipboard, and the functions of the services that read or write.
const IO: [&str; 48] = [
    "std::fs",
    "fs::",
    "File::",
    "read_to_string",
    "std::process",
    "Command::new",
    "std::thread",
    "thread::spawn",
    "tokio::",
    "std::env",
    "env::var",
    "crate::atomic",
    "notes::load",
    "load_all",
    "UserConfig::load",
    "load_from(",
    ".exists()",
    ".is_file()",
    ".is_dir()",
    "metadata(",
    "read_dir",
    "git_branch",
    "select::copy",
    "select::paste",
    "paste_image(",
    "procs::list",
    "procs::stop",
    "group_exists",
    "Journal",
    "now_ms",
    "proc_alive",
    "repo_of(",
    "State::load",
    "Logs::load",
    "structure::load(",
    "notes::load_all(",
    "disk::load_structure(",
    "worktree::of(",
    "tree_git::diff",
    "agent::spawn",
    "disk::look(",
    "disk::read(",
    "search_dirs",
    "current_terminal",
    "::on_path",
    "stdout()",
    "println!",
    "try_recv",
];

/// Marks of the JSON text of a `CallItem`, which `lsp::symbols` alone makes and reads (MODEL-2): the
/// core keeps the item whole. `json_text` has no other owner, so its mark is exact. They are not in
/// `IO`: `lsp::symbols` is a model that the check of the models scans with `IO`.
const CALL_ITEM_JSON: [&str; 2] = ["CallItem::new(", ".json_text()"];

/// Reads of a clock (CORE-1, MSG-3).
const CLOCK: [&str; 7] = [
    "Instant::now",
    "Local::now",
    "SystemTime::now",
    "Utc::now",
    ".elapsed()",
    "::elapsed(",
    "At::default()",
];

/// Types that hold a channel, a thread, a process or shared memory of another thread (MODEL-2).
const HANDLES: [&str; 12] = [
    "Receiver",
    "Sender<",
    "JoinHandle",
    "Arc<",
    "Mutex",
    "RwLock",
    "AtomicBool",
    "AtomicU",
    "Notify",
    "mpsc",
    "oneshot",
    "Child",
];

/// What the code of the core, its unit tests and `#[cfg(test)]` helpers too, does not name
/// (CORE-4): the waits of a test for another thread or process, `testing::waits`, also behind a
/// `use` of the module or a new name for it (`wrapped::waits_renamed`: the forms of a `use`, so
/// that a text such as "waits as it is" is no mark), a sleep, a thread, a channel and the
/// asynchronous runtime. The clock stays allowed: a test reads it for the time of its messages,
/// and times a pure function with `testing::within_three_runs_now` and `testing::over`. A bare
/// `thread::` is no mark: the core has modules named `thread`.
const TEST_WAITS: [&str; 8] = [
    "testing::waits",
    "waits::",
    "thread::sleep",
    "thread::spawn",
    "std::thread",
    "recv_timeout",
    "mpsc",
    "tokio",
];

pub(crate) fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    files(dir, false, out);
}

/// The Rust files of `dir`; the unit tests too when `tests` says so.
fn files(dir: &Path, tests: bool, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, tests, out);
        } else if path.extension().is_some_and(|x| x == "rs")
            && (tests || !path.to_string_lossy().ends_with("_tests.rs"))
        {
            out.push(path);
        }
    }
}

/// The files of `folders` with their code lines: no comment line counts.
fn code(folders: &[&str]) -> Vec<(PathBuf, String)> {
    code_of(folders, false)
}

/// The files of `folders`, the unit tests too when `tests` says so, with their code lines; a path
/// of `folders` can be a file.
fn code_of(folders: &[&str], tests: bool) -> Vec<(PathBuf, String)> {
    let mut paths = Vec::new();
    let add = |paths: &mut Vec<PathBuf>, path: &Path| {
        if path.is_file() {
            paths.push(path.to_path_buf())
        } else {
            files(path, tests, paths)
        }
    };
    folders
        .iter()
        .for_each(|folder| add(&mut paths, Path::new(folder)));
    paths.sort();
    let lines = |text: String| {
        text.lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    paths
        .into_iter()
        .map(|path| (path.clone(), lines(fs::read_to_string(path).unwrap())))
        .collect()
}

/// The lines that hold one of `marks`, for each file that has one.
fn lines_with(files: &[(PathBuf, String)], marks: &[&str]) -> Vec<(String, usize)> {
    let count = |text: &String| {
        text.lines()
            .filter(|line| marks.iter().any(|mark| line.contains(mark)))
            .count()
    };
    files
        .iter()
        .map(|(path, text)| (path.display().to_string(), count(text)))
        .filter(|(_, n)| *n > 0)
        .collect()
}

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
    let text = fs::read_to_string(baseline_file).unwrap();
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

/// The files with a line for each path of their `use` items, so that a mark finds a path of a
/// group (issue #304).
fn with_uses(files: Vec<(PathBuf, String)>) -> Vec<(PathBuf, String)> {
    files
        .into_iter()
        .map(|(path, text)| (path, use_paths::expanded(&text)))
        .collect()
}

/// No line of the core has one of `marks`, also in a group of a `use`.
fn none(what: &str, marks: &[&str]) {
    let found = lines_with(&with_uses(code(&CORE)), marks);
    let list: Vec<String> = found
        .iter()
        .map(|(path, n)| format!("{n:4} {path}"))
        .collect();
    assert!(
        found.is_empty(),
        "the code of the core {what}:\n{}",
        list.join("\n")
    );
}

// CORE-1, issue #304: a mark of IO finds a path that a group of a `use` brings, as
// `use std::{env, process};`, whose code then writes only `process::exit`.
#[test]
fn a_mark_finds_a_path_in_a_group_of_a_use() {
    let file = (
        PathBuf::from("src/core/a.rs"),
        "use std::{env, process};\nfn f() { process::exit(1); }\n".to_string(),
    );
    assert_eq!(
        lines_with(&with_uses(vec![file]), &IO),
        [("src/core/a.rs".to_string(), 2)],
        "`use std::env;` and `use std::process;`"
    );
}

// CORE-1: a core call of `structure::load` reads the disk; its mark names the function, not the
// method that it was before step 14.
#[test]
fn a_core_call_of_structure_load_is_io() {
    for call in [
        "let s = structure::load(root);",
        "let s = docs::structure::load(root);",
    ] {
        let file = (
            PathBuf::from("src/core/a.rs"),
            format!("fn f() {{ {call} }}\n"),
        );
        assert_eq!(
            lines_with(&with_uses(vec![file]), &IO),
            [("src/core/a.rs".to_string(), 1)],
            "{call}"
        );
    }
}

// MODEL-2: the JSON text of a `CallItem` is made and read by `lsp::symbols` alone; a file
// of the core that builds an item or reads its text breaks the mark. `json_text` has no other
// owner, so its mark is exact.
#[test]
fn a_core_use_of_the_json_of_a_call_item_is_found() {
    for call in [
        "let i = CallItem::new(text);",
        "let i = client::CallItem::new(text);",
        "let t = item.json_text();",
    ] {
        let file = (
            PathBuf::from("src/core/a.rs"),
            format!("fn f() {{ {call} }}\n"),
        );
        assert_eq!(
            lines_with(&with_uses(vec![file]), &CALL_ITEM_JSON),
            [("src/core/a.rs".to_string(), 1)],
            "{call}"
        );
    }
}

// MODEL-2: the code of the core does not make an item of a call and does not read its text.
#[test]
fn the_core_keeps_the_item_of_a_call_whole() {
    none("makes or reads the JSON of a call item", &CALL_ITEM_JSON);
}

// CORE-1: a core call of `notes::load_all` or `disk::load_structure` reads the disk; each has a
// mark of its own, since step 15 moved the data of both out of their IO modules.
#[test]
fn a_core_call_of_a_loader_of_the_docs_is_io() {
    for call in [
        "let n = notes::load_all(dir, locks);",
        "let n = docs::notes::load_all(dir, locks);",
        "let s = disk::load_structure(root);",
        "let s = docs::disk::load_structure(root);",
    ] {
        let file = (
            PathBuf::from("src/core/a.rs"),
            format!("fn f() {{ {call} }}\n"),
        );
        assert_eq!(
            lines_with(&with_uses(vec![file]), &IO),
            [("src/core/a.rs".to_string(), 1)],
            "{call}"
        );
    }
}

// CORE-1: the core does no IO: it uses no file system, no network, no process and no thread.
#[test]
fn the_core_uses_no_io() {
    none("does IO", &IO);
}

// CORE-1 (issue #229): `text` does no IO outside `text::clipboard`, which the app graph counts as
// a module that does IO (`IO` of tests/governance/app_graph.rs): the rest of `text`, which the
// core names, reads no file, no process, no environment and no clock. (Its caches hold a `Mutex`:
// `text` is no model, so the handles of MODEL-2 are not checked here.)
#[test]
fn text_does_no_io_outside_the_clipboard() {
    // A mark that starts with a letter starts a word: `syntax_refs::` is no `fs::`.
    let word = |line: &str, mark: &str| {
        line.match_indices(mark).any(|(at, _)| {
            !mark.starts_with(|c: char| c.is_alphanumeric())
                || !line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')
        })
    };
    let marked = |text: &String| {
        text.lines()
            .filter(|line| IO.iter().chain(&CLOCK).any(|mark| word(line, mark)))
            .count()
    };
    let files = with_uses(code(&["src/text"]))
        .into_iter()
        .filter(|(path, _)| !path.ends_with("src/text/clipboard.rs"));
    let found: Vec<(String, usize)> = files
        .map(|(path, text)| (path.display().to_string(), marked(&text)))
        .filter(|(_, n)| *n > 0)
        .collect();
    let list: Vec<String> = found
        .iter()
        .map(|(path, n)| format!("{n:4} {path}"))
        .collect();
    assert!(
        found.is_empty(),
        "these files of src/text do IO: move the IO into the runtime, which gives its result to the code of text:\n{}",
        list.join("\n")
    );
}

// CORE-1, MSG-3, CORE-6: the core reads no clock: the time comes with each message, and `init`
// gets the time of the start.
#[test]
fn the_core_reads_no_clock() {
    none("reads a clock", &CLOCK);
}

// MODEL-2: the model is data only: it holds no channel, no handle of a task, a thread or a
// process, and no memory that another thread writes.
#[test]
fn the_model_holds_no_handle() {
    none("holds a handle", &HANDLES);
}

// CORE-4: the core is tested with values only: a unit test of the core, and each test helper of
// the core, gives a model and messages with their times, and waits for no thread, no process and
// no channel.
#[test]
fn the_tests_of_the_core_wait_for_nothing() {
    let code = code_of(&CORE, true);
    assert!(
        code.iter()
            .any(|(path, _)| path.to_string_lossy().ends_with("_tests.rs")),
        "the unit tests of the core"
    );
    let mut found = lines_with(&with_uses(code.clone()), &TEST_WAITS);
    found.extend(
        code.iter()
            .map(|(path, text)| (path.display().to_string(), wrapped::waits_renamed(text)))
            .filter(|(_, n)| *n > 0),
    );
    let list: Vec<String> = found
        .iter()
        .map(|(path, n)| format!("{n:4} {path}"))
        .collect();
    assert!(
        found.is_empty(),
        "a unit test of the core waits for a thread, a process or a channel:\n{}",
        list.join("\n")
    );
}

// A6b draft (windows), A6W-8: the model of the windows of a large document does no IO, reads no
// clock and holds no handle: it says which bytes to read, and the runtime reads them.
#[test]
fn the_models_outside_the_core_are_pure() {
    let found = lines_with(
        &with_uses(code(&MODELS)),
        &[&IO[..], &CLOCK, &HANDLES].concat(),
    );
    assert!(
        !code(&MODELS).is_empty() && found.is_empty(),
        "a model outside the core does IO, reads a clock or holds a handle: {found:?}"
    );
}

/// The fields that hold commands and the functions that take them out, in one file: a command
/// that waits in the model for the end of the step.
struct Waiting {
    path: PathBuf,
    found: Vec<String>,
}

/// The queues of the model that wait longer than a step, the table `long_queues` of
/// `tests/core-baseline.toml`: each `<file>:<field or function>`, with its reason and its end
/// (issue #229).
fn queues() -> Vec<(String, String)> {
    let entries = exceptions::list("tests/core-baseline.toml", "long_queues");
    let split = |name: &str| {
        name.rsplit_once(':')
            .map(|(file, item)| (file.to_string(), item.to_string()))
    };
    entries
        .iter()
        .map(|e| split(&e.name).unwrap_or_else(|| panic!("{} is no `<file>:<item>`", e.name)))
        .collect()
}

impl Waiting {
    fn found(&mut self, kind: &str, name: String) {
        if !queues()
            .iter()
            .any(|(file, item)| self.path.ends_with(file) && name == *item)
        {
            self.found.push(format!("{kind} {name}"));
        }
    }
}

impl<'ast> Visit<'ast> for Waiting {
    // `Commands` of `commands.rs` is the context of one step, which `update` makes and returns,
    // and a command of a component (`Cmd`) carries what it asks: not the model.
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let step = item.ident == "Commands" && self.path.ends_with("src/core/app/commands.rs");
        if !step && item.ident != "Cmd" {
            visit::visit_item_struct(self, item);
        }
    }

    // A message, an out or a command carries commands by design: it keeps none. Any other enum
    // is a part of the model.
    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        let name = item.ident.to_string();
        if !["Msg", "Out", "Cmd"].iter().any(|end| name.ends_with(end)) {
            visit::visit_item_enum(self, item);
        }
    }

    fn visit_field(&mut self, field: &'ast syn::Field) {
        // A command in any type of the field: a list, a queue, an option, a tuple.
        let mut names = CommandTypes {
            in_music: self.path.starts_with("src/runtime/media/music"),
            found: false,
        };
        names.visit_type(&field.ty);
        if names.found {
            self.found(
                "field",
                field.ident.as_ref().map_or("_".into(), ToString::to_string),
            );
        }
        visit::visit_field(self, field);
    }

    fn visit_signature(&mut self, sig: &'ast syn::Signature) {
        if ["take_out", "take_asks", "take_clip", "take_command"]
            .contains(&sig.ident.to_string().as_str())
        {
            self.found("fn", sig.ident.to_string());
        }
    }
}

/// A type that names a command of the runtime, or an ask of the board or the music (`Ask` alone
/// in `src/runtime/media/music`, else `music::Ask`; the `Ask` of the agent is a question, no
/// command).
struct CommandTypes {
    in_music: bool,
    found: bool,
}

impl<'ast> Visit<'ast> for CommandTypes {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let last = names.last().map_or("", String::as_str);
        let music = self.in_music || names.iter().any(|n| n == "music");
        self.found |=
            ["Cmd", "TermCmd", "FindCmd", "BoardAsk"].contains(&last) || (last == "Ask" && music);
        visit::visit_path(self, path);
    }
}

// MODEL-2, COMMAND-6: the commands of a step live in the context of `update`, not in the model:
// no field holds a list of commands, and no function takes them out of the model.
#[test]
fn the_model_holds_no_command() {
    let found: Vec<String> = code(&["src/core", "src/runtime/media/music"])
        .iter()
        .flat_map(|(path, text)| {
            let mut waiting = Waiting {
                path: path.clone(),
                found: vec![],
            };
            waiting.visit_file(&syn::parse_file(text).expect("a source file of the core parses"));
            waiting
                .found
                .into_iter()
                .map(move |what| format!("{}: {what}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "the model keeps commands:\n{}",
        found.join("\n")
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
                writes::of(&fs::read_to_string(path).unwrap()),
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
fn the_core_does_not_name_the_runtime() {
    // CORE-8, MSG-3: the clock of the runtime is one way back to a read of the time. The unit
    // tests of the core count too: they take their time and their folders from `crate::testing`
    // and `crate::test_folder`, and a test of the seam with the runtime lives in the runtime.
    let mut paths = Vec::new();
    CORE.iter()
        .for_each(|folder| files(Path::new(folder), true, &mut paths));
    let found: Vec<String> = paths
        .iter()
        .flat_map(|path| {
            runtime_paths::of(&fs::read_to_string(path).unwrap())
                .into_iter()
                .map(move |reach| format!("{}: {reach}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "the core or its tests name the runtime:\n{found:#?}"
    );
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
fn the_keys_in_the_code_are_the_baseline() {
    // KEYMAP-5: the single key that the core may name is `esc`.
    // The whole core: the components are files and folders of `src/core` since stage 5.
    let files = code(&CORE);
    let keys: Vec<(PathBuf, String)> = files
        .into_iter()
        .map(|(path, text)| (path, text.replace("KeyCode::Esc", "")))
        .collect();
    check("key_literals", &lines_with(&keys, &["KeyCode::"]));
}

#[test]
fn a_message_and_a_command_hold_data_only() {
    // MSG-6, COMMAND-4: a message and a command hold data only: their enums name no function,
    // no handle and no channel, and each is a value that goes to another thread and prints.
    // COMMAND-3: the commands are one enum, the one that `update` returns.
    let files: Vec<(PathBuf, String)> = code(&["src/core/app"])
        .into_iter()
        .filter(|(path, _)| path.ends_with("msg.rs") || path.ends_with("cmd.rs"))
        .collect();
    assert_eq!(files.len(), 2, "the message and the command of the core");
    let marks = [
        "fn(",
        "Fn(",
        "FnOnce(",
        "FnMut(",
        "dyn ",
        "Sender",
        "Receiver",
        "JoinHandle",
        "Arc<",
        "Rc<",
        "Mutex",
        "RefCell",
        "Notify",
        "Child",
        "File>",
    ];
    let found = lines_with(&files, &marks);
    assert!(
        found.is_empty(),
        "a message or a command holds more than data: {found:?}"
    );
    fn data<T: Send + Debug + 'static>() {}
    data::<app::Msg>();
    data::<app::Cmd>();
    let _: fn(&mut App, app::Msg, app::At) -> Vec<app::Cmd> = step::update;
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
            path.to_string_lossy()
                .contains("src/runtime/platform/terminal")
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

/// The lines of each component of `src/core` that name its parent, the root, or a sibling: the
/// parents (`jobs`, and each group, `crate::pillars`: the group of each pillar and `look` in
/// `screen`) and the modules of the root (`app`, `ui`, `work`) are not components; a parent stays
/// one when it is a child of a pillar (`jobs` in `agent`). The leaving group and the ending are
/// code of the root (`app::leaving_group`, `app::ending`, #363), which this check does not read;
/// the ending names no neighbour.
fn neighbors() -> Vec<(String, usize)> {
    let (files, components) = component_files();
    // The aliases of `src/core/mod.rs` (`pub use editor::read as reader`) name their component.
    let aliases = aliases();
    files
        .iter()
        .map(|path| {
            let text = fs::read_to_string(path).unwrap();
            // The component of a file is the one of its module: a file that a component includes
            // with `#[path]` is a part of it.
            let me = owner(path);
            (
                path.display().to_string(),
                paths::named(&text, &paths::module_of(path))
                    .iter()
                    .filter(|p| names_a_neighbor(&me, p, &components, &aliases))
                    .count(),
            )
        })
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// The component of a file of `src/core`, by its module: a child of a pillar too.
fn owner(path: &Path) -> String {
    let module = paths::module_of(path);
    let names = module.get(2..).unwrap_or_default();
    pillars::component_in_core(names)
        .unwrap_or_default()
        .to_string()
}

/// The files of the components of `src/core`, and the names of the components.
fn component_files() -> (Vec<PathBuf>, Vec<String>) {
    let core = Path::new("src/core");
    let top: Vec<(PathBuf, String)> = code(&CORE)
        .into_iter()
        .filter(|(path, _)| path.parent() == Some(core))
        .collect();
    let stem = |path: &Path| path.file_stem().unwrap().to_string_lossy().into_owned();
    let parents = ["mod", "jobs", "shared"];
    // A child of a group is its file and its folder in the folder of the group; a child that is a
    // group itself (`look` in `screen`) is a parent.
    let groups = pillars::children();
    let children: Vec<(String, String)> = groups
        .values()
        .flatten()
        .filter(|c| !parents.contains(&c.as_str()) && !groups.contains_key(*c))
        .map(|c| (pillars::module_of(c).join("/"), c.clone()))
        .collect();
    let components: Vec<String> = top
        .iter()
        .map(|(path, _)| stem(path))
        .filter(|s| !parents.contains(&s.as_str()))
        .chain(children.iter().map(|(_, c)| c.clone()))
        .collect();
    // A file in the folder of a component (`src/core/agent/terms_io/terminals.rs`) is a part of
    // it; a child of a pillar is its file and its folder in the folder of the pillar.
    let homes = components
        .iter()
        .filter(|c| !children.iter().any(|(_, kid)| kid == *c))
        .cloned()
        .chain(children.iter().map(|(home, _)| home.clone()));
    let inner: Vec<(PathBuf, String)> = homes
        .flat_map(|home| {
            let file = core.join(format!("{home}.rs"));
            let folder = core.join(&home);
            let own = file.is_file() && !top.iter().any(|(path, _)| path == &file);
            let own = if own {
                code(&[&file.display().to_string()])
            } else {
                Vec::new()
            };
            let inside = if folder.is_dir() {
                code(&[&folder.display().to_string()])
            } else {
                Vec::new()
            };
            own.into_iter().chain(inside)
        })
        .collect();
    let files: Vec<PathBuf> = top
        .into_iter()
        .chain(inner)
        .map(|(path, _)| path)
        .filter(|path| components.contains(&owner(path)))
        .collect();
    (files, components)
}

/// Whether the `path` that the component `me` names is its parent, the root, or a sibling, with
/// the `aliases` of `src/core/mod.rs`. A path into a child of a pillar, or of a group in it, names
/// the child; a path into a group elsewhere names the group, a parent.
fn names_a_neighbor(
    me: &str,
    path: &[String],
    components: &[String],
    aliases: &[(String, String)],
) -> bool {
    let part = |name: &str| {
        aliases
            .iter()
            .find(|(alias, _)| alias == name)
            .map_or(name.to_string(), |(_, of)| of.clone())
    };
    let first = path.get(2).map(|name| part(name)).into_iter();
    let names: Vec<String> = first.chain(path.iter().skip(3).cloned()).collect();
    let named = pillars::component_in_core(&names);
    let parent =
        |name: &str| ["app", "jobs"].contains(&name) || pillars::children().contains_key(name);
    match (path.get(1).map(String::as_str), named) {
        (Some("app"), _) => true,
        (Some("core"), Some(name)) => {
            parent(name)
                || (components.iter().any(|c| c == name)
                    && name != me
                    && !name.starts_with(&format!("{me}_")))
        }
        _ => false,
    }
}

/// The aliases of `src/core/mod.rs`: the alias, and the component that it names.
fn aliases() -> Vec<(String, String)> {
    let text = fs::read_to_string("src/core/mod.rs").unwrap();
    let alias = |line: &str| {
        let rest = line.trim().strip_prefix("pub use ")?.strip_suffix(';')?;
        let (path, name) = rest.split_once(" as ")?;
        Some((name.to_string(), path.split("::").next()?.to_string()))
    };
    text.lines().filter_map(alias).collect()
}

// COMP-2, the acceptance test of components.md: a component names no type of its parent or of a
// sibling. The lines that still do are the baseline (S12 of the plan).
#[test]
fn the_shared_types_name_no_component() {
    // COMP-2: what every component uses knows none of them, and nothing of the root: the files
    // of `src/core/shared.rs` and of its folder, with their `super` paths.
    let mut files = vec![PathBuf::from("src/core/shared.rs")];
    sources(Path::new("src/core/shared"), &mut files);
    let named: Vec<String> = files
        .iter()
        .flat_map(|path| {
            let text = fs::read_to_string(path).unwrap();
            let found = paths::named(&text, &paths::module_of(path))
                .into_iter()
                .filter(|p| {
                    p.get(1).is_some_and(|r| r == "app")
                        || (p.get(1).is_some_and(|r| r == "core")
                            && p.get(2).is_some_and(|c| c != "shared"))
                });
            found
                .map(|p| format!("{}: {}", path.display(), p.join("::")))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        named.is_empty(),
        "a shared type of the core names a part of the core: {named:#?}"
    );
}

// COMP-2: the check of the neighbors sees each child of a pillar as a component with its files,
// and a path into the group of its pillar as a path into its parent (#363).
#[test]
fn the_neighbors_of_a_child_of_a_pillar_are_checked() {
    let (files, components) = component_files();
    let model = Path::new("src/core/media/music/model.rs");
    assert!(
        ["attention", "music"]
            .iter()
            .all(|c| components.iter().any(|n| n == c)),
        "attention and music are components: {components:?}"
    );
    assert!(files.iter().any(|f| f == model), "the files hold {model:?}");
    assert_eq!(owner(model), "music");
    let path = |text: &str| text.split("::").map(str::to_string).collect::<Vec<_>>();
    let into = |p: &str| names_a_neighbor("music", &path(p), &components, &[]);
    assert!(into("crate::core::media::Msg"), "the group is the parent");
    assert!(
        into("crate::core::media::attention::Msg"),
        "the attention is a sibling"
    );
    assert!(
        !into("crate::core::media::music::Msg"),
        "the music is the music itself"
    );
}

// COMP-2 (#363): a visibility restricted to the group (`pub(in crate::core::docs)`) names no item,
// so it names no neighbour; a path in the code does.
#[test]
fn a_visibility_names_no_neighbor() {
    let text = "pub(in crate::core::docs) fn f() {}\npub(in crate::core::docs) struct S;\n\
                fn g() -> crate::core::docs::Msg { todo!() }\n";
    let module: Vec<String> = ["core", "docs", "tabs"].map(str::to_string).into();
    let found = paths::named(text, &module);
    assert_eq!(
        found,
        [["crate", "core", "docs", "Msg"].map(str::to_string)]
    );
}

// COMP-2 (#363): a group in a pillar (`look` in `screen`) is a parent, as before its move: no
// component, and each of its children (`fonts`, `picker`) is a component with its files; a path
// into a child names the child, a path into the group elsewhere names the parent.
#[test]
fn the_children_of_a_group_in_a_pillar_are_checked() {
    let (files, components) = component_files();
    assert!(
        !components.iter().any(|c| c == "look"),
        "the look is a parent: {components:?}"
    );
    assert!(
        ["fonts", "picker", "tips", "rekey"]
            .iter()
            .all(|c| components.iter().any(|n| n == c)),
        "the children of the look and of the pillar are components: {components:?}"
    );
    let fonts = Path::new("src/core/screen/look/fonts.rs");
    assert!(files.iter().any(|f| f == fonts), "the files hold {fonts:?}");
    assert!(
        !files
            .iter()
            .any(|f| f == Path::new("src/core/screen/look/mod.rs")),
        "no file of the group is checked as a component"
    );
    assert_eq!(owner(fonts), "fonts");
    let path = |text: &str| text.split("::").map(str::to_string).collect::<Vec<_>>();
    let into = |p: &str| names_a_neighbor("fonts", &path(p), &components, &[]);
    assert!(
        into("crate::core::screen::look::Msg"),
        "the look is the parent"
    );
    assert!(
        into("crate::core::screen::look::picker::Msg"),
        "the picker is a sibling"
    );
    assert!(
        into("crate::core::screen::tips::Msg"),
        "a child of the pillar is a component"
    );
    assert!(
        !into("crate::core::screen::look::fonts::Msg"),
        "the fonts are the fonts themselves"
    );
}

// COMP-2 (#363): a parent that is a child of a pillar (`jobs` in `agent`) stays a parent, as
// before its move: no component, and a path into it from its child names the parent.
#[test]
fn a_parent_in_a_pillar_is_no_component() {
    let (files, components) = component_files();
    assert!(
        pillars::is_child("agent", "jobs"),
        "the jobs are a child of the agent pillar"
    );
    assert!(
        !components.iter().any(|c| c == "jobs"),
        "the jobs are a parent: {components:?}"
    );
    let jobs = Path::new("src/core/agent/jobs");
    assert!(
        !files
            .iter()
            .any(|f| f.starts_with(jobs) || f == &jobs.with_extension("rs")),
        "no file of the jobs is checked as a component"
    );
    assert!(components.iter().any(|c| c == "recaps"), "{components:?}");
    let path = "crate::core::agent::jobs::Msg"
        .split("::")
        .map(str::to_string);
    assert!(
        names_a_neighbor("recaps", &path.collect::<Vec<_>>(), &components, &[]),
        "the jobs are the parent of the recaps"
    );
}

#[test]
fn a_component_names_no_neighbor() {
    check("component_neighbors", &neighbors());
}

// VIEW-4 (S81-83, S81-121, B4D-12): the view calls no renderer: it takes the rows of markdown, of
// code and of a diff from the model or the cache of the view. The renderers are found in the
// syntax tree: a `use` with braces, a rename or a glob, and a module alias, name them too.
#[test]
fn the_view_names_no_renderer() {
    let mut files = Vec::new();
    sources(Path::new("src/core/ui"), &mut files);
    files.sort();
    let module = renderers::Uses::of(&fs::read_to_string("src/core/ui/mod.rs").unwrap());
    let found: Vec<String> = files
        .iter()
        .flat_map(|path| {
            renderers::named(&fs::read_to_string(path).unwrap(), &module)
                .into_iter()
                .map(move |what| format!("{}: {what}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "a file of the view names a renderer: {found:#?}"
    );
}
