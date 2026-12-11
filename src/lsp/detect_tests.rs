use super::*;
use crate::lsp::entry::languages;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A repository of its own for the test `name`, with the files `files` (path, text).
fn repo(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = crate::test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("target/test-files/lsp-detect-{name}-{}", crate::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    crate::repo::tests::make_repo(&dir);
    for (f, text) in files {
        let path = dir.join(f);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dir
}

fn found(root: &Path) -> Vec<String> {
    let langs = languages(&BTreeMap::new());
    detected(root, &langs).into_iter().map(|l| l.name.clone()).collect()
}

// LSP-2: a `Cargo.toml` that git does not ignore shows Rust, also deep in the tree.
#[test]
fn a_file_that_git_does_not_ignore_shows_the_language() {
    assert_eq!(found(&repo("root", &[("Cargo.toml", "[package]\n")])), ["rust"]);
    assert_eq!(found(&repo("deep", &[("tools/x/Cargo.toml", "[package]\n")])), ["rust"]);
}

// LSP-2, LSP-10: a `Cargo.toml` that git ignores, or in a worktree of zendo or in `.git`, shows
// nothing.
#[test]
fn an_ignored_file_shows_nothing() {
    let root = repo("ignored", &[(".gitignore", "/vendor\n"), ("vendor/Cargo.toml", ""), (".worktrees/1/Cargo.toml", ""), (".git/Cargo.toml", ""), ("README.md", "")]);
    assert!(found(&root).is_empty());
    assert!(found(&repo("none", &[("src/main.go", "")])).is_empty());
}

// LSP-2: an `.ignore` file is no file of git: a `Cargo.toml` that only it names shows Rust.
#[test]
fn an_ignore_file_that_git_does_not_read_hides_nothing() {
    assert_eq!(found(&repo("dot-ignore", &[(".ignore", "Cargo.toml\n"), ("Cargo.toml", "")])), ["rust"]);
}

// LSP-2, Design: the search has a bound of depth and of entries, so a large repository does not
// stall doctor and init.
#[test]
fn the_search_has_a_bound() {
    let langs = languages(&BTreeMap::new());
    let deep = repo("too-deep", &[("a/b/c/d/e/f/g/h/i/Cargo.toml", "")]);
    assert!(detected(&deep, &langs).is_empty());
    let wide = repo("too-many", &[("a1", ""), ("a2", ""), ("a3", ""), ("a4", ""), ("z/Cargo.toml", "")]);
    assert_eq!(detected_within(&wide, &langs, Bound { depth: 4, entries: 100 }).len(), 1);
    assert!(detected_within(&wide, &langs, Bound { depth: 4, entries: 3 }).is_empty());
}

// LSP-2: the files of the root come first, so the bound is not spent in folders that sort before
// them.
#[test]
fn a_file_of_the_root_is_found_before_the_bound() {
    let early: Vec<(String, &str)> = (0..10).map(|i| (format!("Alpha/f{i}"), "")).collect();
    let mut files: Vec<(&str, &str)> = early.iter().map(|(f, t)| (f.as_str(), *t)).collect();
    files.push(("Cargo.toml", ""));
    let root = repo("root-first", &files);
    let langs = languages(&BTreeMap::new());
    assert_eq!(detected_within(&root, &langs, Bound { depth: 8, entries: 5 }).len(), 1);
    // A root file that git ignores stays ignored.
    let root = repo("root-ignored", &[(".gitignore", "/Cargo.toml\n"), ("Cargo.toml", "")]);
    assert!(detected_within(&root, &langs, Bound { depth: 8, entries: 5 }).is_empty());
}
