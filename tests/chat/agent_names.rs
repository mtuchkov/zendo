//! The texts of the UI take the names of the agent from the config (CODEXCLI-4): no text of the
//! code that draws the UI or says something to the user names Claude itself.

use std::fs;
use std::path::{Path, PathBuf};

/// The folders and files whose texts the user sees; the core is in its crate, the shared types of
/// the core and the keys in the crate of base (ADR 0049).
const UI: [&str; 6] = [
    "crates/zendo-core/src/core",
    "crates/zendo-base/src/core",
    "crates/zendo-base/src/keys/actions.rs",
    "crates/zendo-base/src/keys/actions_edit.rs",
    "crates/zendo-base/src/keys/actions_later.rs",
    "crates/zendo-base/src/keys/actions_last.rs",
];

/// The profiles, the one place that holds the names of the agents; every text of the UI takes them
/// from there (CODEXCLI-4). Only the lines of its name constants are not scanned.
const PROFILES: &str = "crates/zendo-base/src/core/shared/profile.rs";

/// The `.rs` files under `p`, without the unit tests.
fn sources(p: &Path) -> Vec<PathBuf> {
    if p.is_file() {
        return vec![p.to_path_buf()];
    }
    let entries = fs::read_dir(p).unwrap().flatten().map(|e| e.path());
    entries
        .flat_map(|e| if e.is_dir() { sources(&e) } else { vec![e] })
        .filter(|f| {
            f.extension().is_some_and(|x| x == "rs") && !f.to_string_lossy().ends_with("_tests.rs")
        })
        .collect()
}

/// The lines of the name constants of the profiles, which hold the names by design: the exact
/// fields `name` and `cli_name` of `CLAUDE` and `CODEX`.
const NAME_CONSTANTS: [&str; 4] = [
    "name: \"Claude\",",
    "cli_name: \"Claude Code\",",
    "name: \"Codex\",",
    "cli_name: \"Codex\",",
];

fn is_name_constant(rel: &str, line: &str) -> bool {
    rel.ends_with(PROFILES) && NAME_CONSTANTS.contains(&line.trim())
}

/// Does the line of code `line` of the file `rel` name Claude in a text?
fn names_claude(rel: &str, line: &str) -> bool {
    !is_name_constant(rel, line) && texts(line).iter().any(|t| t.contains("Claude"))
}

/// The quoted texts of a line of code; a comment has none.
fn texts(line: &str) -> Vec<&str> {
    let code = line.trim_start();
    if code.starts_with("//") {
        return Vec::new();
    }
    code.split('"').skip(1).step_by(2).collect()
}

// CODEXCLI-4: each name of the agent in a text of the UI comes from the profile, through
// `App::names` or the marks `{agent}` and `{cli}`.
#[test]
fn no_text_of_the_ui_names_claude_itself() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let found: Vec<String> = UI
        .iter()
        .flat_map(|d| sources(&root.join(d)))
        .flat_map(|f| {
            let text = fs::read_to_string(&f).unwrap();
            let rel = f.strip_prefix(root).unwrap().display().to_string();
            text.lines()
                .enumerate()
                .filter(|(_, l)| names_claude(&rel, l))
                .map(|(n, l)| format!("{rel}:{}: {}", n + 1, l.trim()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        found.is_empty(),
        "texts that name Claude; use App::names:\n{}",
        found.join("\n")
    );
}

// CODEXCLI-4: of the profiles, only the lines of the name constants are free of the check; a text
// with the name elsewhere in that file fails.
#[test]
fn the_profiles_free_only_their_name_constants() {
    let rel = "crates/zendo-base/src/core/shared/profile.rs";
    assert!(!names_claude(rel, "    name: \"Claude\","));
    assert!(!names_claude(rel, "    cli_name: \"Claude Code\","));
    assert!(names_claude(rel, "    let hint = \"Ask Claude\";"));
    assert!(names_claude(rel, "    name: \"Ask Claude\","));
    assert!(names_claude(
        "crates/zendo-core/src/core/ui/x.rs",
        "    name: \"Claude\","
    ));
}
