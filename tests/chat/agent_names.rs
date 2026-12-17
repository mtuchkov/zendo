//! The texts of the UI take the names of the agent from the config (CODEXCLI-4): no text of the
//! code that draws the UI or says something to the user names Claude itself.

use std::fs;
use std::path::{Path, PathBuf};

/// The folders and files whose texts the user sees.
const UI: [&str; 5] = [
    "src/core",
    "src/keys/actions.rs",
    "src/keys/actions_edit.rs",
    "src/keys/actions_later.rs",
    "src/keys/actions_last.rs",
];

/// The profiles, the one place that holds the names of the agents; every text of the UI takes them
/// from there (CODEXCLI-4).
const PROFILES: &str = "src/core/shared/profile.rs";

/// The `.rs` files under `p`, without the unit tests and the profiles.
fn sources(p: &Path) -> Vec<PathBuf> {
    if p.is_file() {
        return vec![p.to_path_buf()];
    }
    let entries = fs::read_dir(p).unwrap().flatten().map(|e| e.path());
    entries
        .flat_map(|e| if e.is_dir() { sources(&e) } else { vec![e] })
        .filter(|f| {
            f.extension().is_some_and(|x| x == "rs")
                && !f.to_string_lossy().ends_with("_tests.rs")
                && !f.ends_with(PROFILES)
        })
        .collect()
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
                .filter(|(_, l)| texts(l).iter().any(|t| t.contains("Claude")))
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
