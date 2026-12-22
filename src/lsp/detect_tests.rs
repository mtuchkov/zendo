use super::{Bound, Language, Path, detected, detected_within};
use crate::core::shared::lsp::entry::languages;
use crate::repo::tests;
use crate::test_folder;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// A repository of its own for the test `name`, with the files `files` (path, text).
fn repo(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/lsp-detect-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    tests::make_repo(&dir);
    for (f, text) in files {
        let path = dir.join(f);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

fn found(root: &Path) -> Vec<String> {
    let langs = languages(&BTreeMap::new());
    detected(root, &langs)
        .into_iter()
        .map(|l| l.name.clone())
        .collect()
}

// LSP-2: a `Cargo.toml` that git does not ignore shows Rust, also deep in the tree.
#[test]
fn a_file_that_git_does_not_ignore_shows_the_language() {
    assert_eq!(
        found(&repo("root", &[("Cargo.toml", "[package]\n")])),
        ["rust"]
    );
    assert_eq!(
        found(&repo("deep", &[("tools/x/Cargo.toml", "[package]\n")])),
        ["rust"]
    );
}

// LSP-2, LSP-10: a `Cargo.toml` that git ignores, or in a worktree of zendo or in `.git`, shows
// nothing.
#[test]
fn an_ignored_file_shows_nothing() {
    let root = repo(
        "ignored",
        &[
            (".gitignore", "/vendor\n"),
            ("vendor/Cargo.toml", ""),
            (".worktrees/1/Cargo.toml", ""),
            (".git/Cargo.toml", ""),
            ("README.md", ""),
        ],
    );
    assert!(found(&root).is_empty());
    assert!(found(&repo("none", &[("src/main.go", "")])).is_empty());
}

// LSP-2: an `.ignore` file is no file of git: a `Cargo.toml` that only it names shows Rust.
#[test]
fn an_ignore_file_that_git_does_not_read_hides_nothing() {
    assert_eq!(
        found(&repo(
            "dot-ignore",
            &[(".ignore", "Cargo.toml\n"), ("Cargo.toml", "")]
        )),
        ["rust"]
    );
}

// LSP-2, Design: the search has a bound of depth and of entries, so a large repository does not
// stall doctor and init.
#[test]
fn the_search_has_a_bound() {
    let langs = languages(&BTreeMap::new());
    let deep = repo("too-deep", &[("a/b/c/d/e/f/g/h/i/Cargo.toml", "")]);
    assert!(detected(&deep, &langs).is_empty());
    let wide = repo(
        "too-many",
        &[
            ("a1", ""),
            ("a2", ""),
            ("a3", ""),
            ("a4", ""),
            ("z/Cargo.toml", ""),
        ],
    );
    assert_eq!(
        detected_within(
            &wide,
            &langs,
            Bound {
                depth: 4,
                entries: 100
            }
        )
        .len(),
        1
    );
    assert!(
        detected_within(
            &wide,
            &langs,
            Bound {
                depth: 4,
                entries: 3
            }
        )
        .is_empty()
    );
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
    assert_eq!(
        detected_within(
            &root,
            &langs,
            Bound {
                depth: 8,
                entries: 5
            }
        )
        .len(),
        1
    );
    // A root file that git ignores stays ignored.
    let root = repo(
        "root-ignored",
        &[(".gitignore", "/Cargo.toml\n"), ("Cargo.toml", "")],
    );
    assert!(
        detected_within(
            &root,
            &langs,
            Bound {
                depth: 8,
                entries: 5
            }
        )
        .is_empty()
    );
}

/// A language of the config with the names `detect`.
fn language(name: &str, detect: &[&str]) -> Language {
    Language {
        name: name.into(),
        command: vec!["x".into()],
        extensions: vec!["x".into()],
        detect: detect.iter().map(|d| d.to_string()).collect(),
        install: Vec::new(),
        on: Vec::new(),
        off: Vec::new(),
        options: None,
    }
}

// LSP-22: a name of `detect` is a glob of a file name: `*.proto` finds a file of protobuf deep in
// the tree, and one that git ignores counts for nothing.
#[test]
fn a_glob_of_detect_finds_the_language() {
    let langs = [language("proto", &["*.proto"])];
    let root = repo("glob", &[("api/v1/store.proto", ""), ("README.md", "")]);
    assert_eq!(detected(&root, &langs).len(), 1);
    let ignored = repo(
        "glob-ignored",
        &[
            (".gitignore", "/gen\n"),
            ("gen/store.proto", ""),
            ("proto.txt", ""),
        ],
    );
    assert!(
        detected(&ignored, &langs).is_empty(),
        "a glob matches the whole name, and git ignores gen/"
    );
    // A plain name stays a plain name, also one with a char that a glob reads, as `[`.
    let langs = [language("odd", &["a[1.txt"])];
    assert_eq!(
        detected(&repo("glob-literal", &[("a[1.txt", "")]), &langs).len(),
        1
    );
}
