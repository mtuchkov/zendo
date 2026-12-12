//! The test programs of `tests/`: each top-level file is a test program of its own, so a new test
//! file goes into a module of a program; each folder with a `main.rs` is a program of the list
//! `PROGRAMS`, and each file of a program is a module of it (issue #183, plan of issue #177).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The folders of `tests/` that are a test program, with a `main.rs`. The list only grows: a new
/// program goes into it, and a folder with no `main.rs` (`common`, `snapshots`) is no program.
const PROGRAMS: [&str; 2] = ["evidence", "governance"];

/// The programs that stay alone: `lsp_end_all` ends every language server of its process,
/// `project_structure` is the quick check of the pre-commit hook, `write_mode_copies` sets the
/// global allocator, and `zz_scan` is a manual benchmark.
const ALONE: [&str; 4] = ["lsp_end_all", "project_structure", "write_mode_copies", "zz_scan"];

/// The files that Refactor 1.2 and 1.3 still move into a program. The list only shrinks: a file that
/// moves or goes leaves it in the same change.
const TO_MOVE: [&str; 111] = [
    "acp_mock", "active_panel", "activity", "agent_env", "agent_names", "annotations",
    "attention", "background", "board", "box_keys", "branch", "chat_flows", "chat_history",
    "chat_queue", "chat_tools", "chip_view", "cli_messages", "code_comments", "code_hover",
    "code_keys", "code_navigation", "code_search", "codex_hooks", "core_messages", "decoration",
    "delta_pane", "dev_scripts", "doc_tabs", "doctor_fix", "document_text", "driver_draw",
    "file_watch", "find", "find_code", "find_list", "find_modes", "find_pages", "find_rules",
    "find_search", "find_selection", "find_sort", "float", "fonts_tip", "forks", "handoff",
    "help_keys", "history", "interactivity", "jumps", "key_change", "key_hints", "keymap_cli",
    "keymap_hints", "language_servers", "layout", "links", "links_terminal", "lofi",
    "lsp_client", "mcp", "new_note", "note_to_spec", "notes_repo", "page_moves", "pane_click",
    "pane_drag", "program_terminal", "read_window_marks", "rename", "responsiveness",
    "selection_keys", "session_input", "session_names", "sessions", "side_chats", "side_panels",
    "start", "tab_waits", "table_selection", "tea_demo_terminal", "telemetry", "templates",
    "terminal", "terminal_mouse", "terminal_output", "text_input", "tips", "transcript_follow",
    "transcript_frames", "transcript_selection", "tree_fold", "tree_open", "tree_scroll",
    "tree_start", "tree_text", "tree_views", "ui_flows", "undo", "upgrade_button", "usage",
    "user_config", "view", "wakes", "watch_limit", "work", "worktree", "worktree_base",
    "worktree_moves", "worktree_submodules", "write_conflicts", "write_keys",
];

/// The stems of the `.rs` files at the top of `tests/`.
fn top_level() -> BTreeSet<String> {
    let dir = tests_dir();
    std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "rs")).filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned())).collect()
}

/// The folder `tests/` of the checkout.
fn tests_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}

// AGENTS.md, Tests; issue #183: `tests/` holds at its top only the files of the list, and each file
// of the list is there.
#[test]
fn the_top_of_tests_holds_only_the_listed_files() {
    let listed: BTreeSet<String> = ALONE.iter().chain(TO_MOVE.iter()).map(|s| (*s).to_string()).collect();
    let found = top_level();
    let new: Vec<&String> = found.difference(&listed).collect();
    let gone: Vec<&String> = listed.difference(&found).collect();
    assert!(new.is_empty(), "top-level files of tests/ that are no program of the list: move each into a module of a program, as tests/<program>/<file>.rs: {new:?}");
    assert!(gone.is_empty(), "files of the list that tests/ no longer holds at its top: remove them from TO_MOVE: {gone:?}");
}

/// The folders of `tests` that hold a `main.rs` and are not in `known`.
fn unknown_programs(tests: &Path, known: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(tests).unwrap().flatten().map(|e| e.path()).filter(|p| p.join("main.rs").is_file()).filter_map(|p| Some(p.file_name()?.to_string_lossy().into_owned())).filter(|name| !known.contains(&name.as_str())).collect();
    found.sort();
    found
}

/// The `.rs` files of the program folder `program`, its children too, that no file of the folder
/// declares with `mod <name>;` or `#[path = "..."]`. `main.rs` is the root of the program.
fn undeclared(program: &Path) -> Vec<PathBuf> {
    let files = rs_files(program);
    let declared: BTreeSet<PathBuf> = files.iter().flat_map(|f| declared_by(f)).collect();
    let root = program.join("main.rs");
    let mut lost: Vec<PathBuf> = files.into_iter().filter(|f| *f != root && !declared.contains(f)).collect();
    lost.sort();
    lost
}

/// The `.rs` files of `dir` and of its child folders.
fn rs_files(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).flat_map(|p| if p.is_dir() { rs_files(&p) } else { vec![p] }).filter(|p| p.extension().is_some_and(|x| x == "rs")).collect()
}

/// The files that the `mod` lines of `file` declare: the path of a `#[path = "..."]` before the
/// line, or else `<name>.rs` and `<name>/mod.rs` in the folder of the modules of `file`.
fn declared_by(file: &Path) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let dir = file.parent().unwrap();
    let root = file.file_name().is_some_and(|n| n == "main.rs" || n == "mod.rs");
    let own = if root { dir.to_path_buf() } else { dir.join(file.file_stem().unwrap()) };
    let mut attribute = None;
    text.lines().map(str::trim).flat_map(|line| {
        if let Some(path) = line.strip_prefix("#[path = \"").and_then(|l| l.strip_suffix("\"]")) {
            attribute = Some(normal(&dir.join(path)));
            return Vec::new();
        }
        mod_name(line).map_or_else(Vec::new, |name| attribute.take().map_or_else(|| vec![own.join(format!("{name}.rs")), own.join(name).join("mod.rs")], |path| vec![path]))
    }).collect()
}

/// The name of the module that the line `mod <name>;`, `pub mod <name>;` or `pub(crate) mod
/// <name>;` declares.
fn mod_name(line: &str) -> Option<&str> {
    let (before, rest) = line.split_once("mod ")?;
    let name = rest.strip_suffix(';')?.trim();
    let named = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    ((before.is_empty() || before.starts_with("pub")) && named).then_some(name)
}

/// `path` with each `..` taken away with the folder before it.
fn normal(path: &Path) -> PathBuf {
    path.components().fold(PathBuf::new(), |mut out, part| {
        if part == std::path::Component::ParentDir {
            out.pop();
        } else {
            out.push(part);
        }
        out
    })
}

/// A folder of its own for a fixture of the test `name`.
fn fixture(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-test-binaries-{name}-{}", zendo::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dir
}

// Issue #183: a folder with a `main.rs` that is not in the list is found; a folder with no
// `main.rs` and a listed folder are not.
#[test]
fn an_unlisted_program_folder_is_found() {
    let dir = fixture("programs", &[("known/main.rs", ""), ("new/main.rs", ""), ("common/mod.rs", ""), ("top.rs", "")]);
    assert_eq!(unknown_programs(&dir, &["known"]), ["new"]);
}

// Issue #183: `tests/` holds no test program folder that the list `PROGRAMS` does not name.
#[test]
fn each_program_folder_of_tests_is_listed() {
    let new = unknown_programs(&tests_dir(), &PROGRAMS);
    assert!(new.is_empty(), "folders of tests/ with a main.rs that are not in PROGRAMS of tests/governance/test_binaries.rs: add each to PROGRAMS (the list only grows), or move its files into a module of a listed program: {new:?}");
}

// Issue #183: a file of a program that no `mod` line and no `#[path]` declares is found, also in a
// child folder; a file that `mod`, `pub mod` or `#[path]` declares is not.
#[test]
fn an_undeclared_file_of_a_program_is_found() {
    let main = "mod a;\n#[path = \"mod.rs\"]\nmod helper;\nmod b;\n";
    let b = "#[path = \"b/c.rs\"]\nmod c;\npub mod d;\n";
    let files = [("p/main.rs", main), ("p/a.rs", ""), ("p/mod.rs", ""), ("p/b.rs", b), ("p/b/c.rs", ""), ("p/b/d.rs", ""), ("p/b/lost.rs", ""), ("p/orphan.rs", "")];
    let dir = fixture("modules", &files);
    let found: Vec<String> = undeclared(&dir.join("p")).iter().map(|p| p.strip_prefix(&dir).unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(found, ["p/b/lost.rs", "p/orphan.rs"]);
}

// Issue #183: each `.rs` file of each test program folder is a module of its program, so that its
// tests run.
#[test]
fn each_file_of_a_program_is_a_module() {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lost: Vec<String> = PROGRAMS.iter().flat_map(|p| undeclared(&tests_dir().join(p))).map(|f| f.strip_prefix(checkout).unwrap_or(&f).display().to_string()).collect();
    assert!(lost.is_empty(), "files of a test program that no file of the program declares, so their tests do not run: declare each with `mod <name>;` in main.rs or in its parent module, or with `#[path = \"...\"]`: {lost:?}");
}
