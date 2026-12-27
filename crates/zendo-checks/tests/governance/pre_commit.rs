//! ADR 0041, plan of issue #190 (5.2b): a version for each release tag, not for each commit. The
//! hook `.githooks/pre-commit` checks no version: a commit that keeps the version of `Cargo.toml`
//! passes it. Each test runs the hook in a repository of its own, with a copy of the hooks of the
//! checkout.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo_test_support::test_folder;

fn hooks() -> PathBuf {
    zendo_checks::at(".githooks")
}

fn git(dir: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args)
        .output()
        .unwrap()
}

fn git_ok(dir: &Path, args: &[&str]) {
    let out = git(dir, args);
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A repository of its own with one commit of `Cargo.toml` and `Cargo.lock` at the version 0.1.0,
/// and a copy of each hook of the checkout in `.githooks`, as in a clone. `commit-msg` stays out:
/// it needs the skill `git-commit`, and the test checks `pre-commit`.
fn repo(name: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-pre-commit-{name}-{}", test_folder::tag())),
    );
    fs::create_dir_all(dir.join(".githooks")).unwrap();
    let hooks = fs::read_dir(zendo_checks::at(hooks()))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            zendo_checks::at(p).is_file() && p.file_name().is_some_and(|n| n != "commit-msg")
        });
    hooks.for_each(|hook| {
        fs::copy(&hook, dir.join(".githooks").join(hook.file_name().unwrap())).unwrap();
    });
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"zendo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"zendo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(dir.join("README.md"), "# zendo\n").unwrap();
    git_ok(&dir, &["init", "-q", "-b", "main"]);
    git_ok(&dir, &["add", "-A"]);
    git_ok(&dir, &["commit", "-q", "--no-verify", "-m", "chore: start"]);
    dir
}

/// A commit of the staged change of `dir`, with the hooks of `.githooks`.
fn commit(dir: &Path, message: &str) -> Output {
    git(
        dir,
        &[
            "-c",
            "core.hooksPath=.githooks",
            "commit",
            "-q",
            "-m",
            message,
        ],
    )
}

fn passes(out: &Output, what: &str) {
    assert!(
        out.status.success(),
        "{what} passes .githooks/pre-commit with no new version (ADR 0041): {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

// ADR 0041; AGENTS.md, Commits: a commit that changes no version passes the hook.
#[test]
fn a_commit_with_no_version_change_passes_the_hook() {
    let dir = repo("no-version");
    fs::write(dir.join("README.md"), "# zendo\n\nA quiet terminal app.\n").unwrap();
    git_ok(&dir, &["add", "README.md"]);
    passes(
        &commit(&dir, "docs: describe zendo"),
        "a change of README.md",
    );
}

// ADR 0041; AGENTS.md, Commits: a change of `Cargo.toml` that keeps its version passes the hook.
#[test]
fn a_change_of_cargo_toml_that_keeps_the_version_passes_the_hook() {
    let dir = repo("same-version");
    fs::write(dir.join("Cargo.toml"), "[package]\nname = \"zendo\"\nversion = \"0.1.0\"\nedition = \"2024\"\ndescription = \"A quiet terminal app.\"\n").unwrap();
    git_ok(&dir, &["add", "Cargo.toml"]);
    passes(
        &commit(&dir, "chore: describe the package"),
        "a change of Cargo.toml at the same version",
    );
}
