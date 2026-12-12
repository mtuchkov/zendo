//! The top-level files of `tests/`: each is a test program of its own, so a new test file goes into
//! a module of a program (issue #183, plan of issue #177; the milestone of the structural
//! refactor, `docs/milestones/structural-refactor.md`, names this list).

use std::collections::BTreeSet;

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
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "rs")).filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned())).collect()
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
