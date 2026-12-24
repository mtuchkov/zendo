//! ADR 0041, plan of issue #190 (5.3a): the release workflow builds only from a tag `vX.Y.Z` that
//! names a commit of `main` whose `Cargo.toml` holds the version `X.Y.Z`.
//! `.githooks/release-check.sh` checks it in the first job of `.github/workflows/release.yml`;
//! each test runs it on a repository of its own.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo_test_support::test_folder;

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/release-check.sh");

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "tag.gpgSign=false",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A `Cargo.toml` of the version `version`, with a dependency of another version after it.
fn manifest(dir: &Path, version: &str) {
    let text = format!(
        "[package]\nname = \"zendo\"\nversion = \"{version}\"\nedition = \"2024\"\n\n[dependencies]\nserde = {{ version = \"1.0.0\" }}\n\n[workspace.package]\nversion = \"9.9.9\"\n"
    );
    fs::write(dir.join("Cargo.toml"), text).unwrap();
}

/// A repository of its own: `main` at the version 0.2.0 after a commit at 0.1.0, `origin/main` at
/// the head of `main`, and the branch `work` at 0.3.0 that `main` does not hold.
fn repo(name: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-release-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    for version in ["0.1.0", "0.2.0"] {
        manifest(&dir, version);
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-q", "-m", version]);
    }
    git(&dir, &["update-ref", "refs/remotes/origin/main", "main"]);
    git(&dir, &["switch", "-q", "-c", "work"]);
    manifest(&dir, "0.3.0");
    git(&dir, &["commit", "-q", "-a", "-m", "0.3.0"]);
    git(&dir, &["switch", "-q", "main"]);
    dir
}

fn check(dir: &Path, tag: &str) -> Output {
    Command::new("sh")
        .arg(SCRIPT)
        .arg(tag)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn passes(out: &Output) {
    assert!(
        out.status.success(),
        "the check should pass: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn fails_with(out: &Output, text: &str) {
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && err.contains(text),
        "the check should fail with {text:?}: {err}"
    );
}

// ADR 0041: a tag on main with the version of its Cargo.toml passes, annotated or not.
#[test]
fn a_tag_on_main_with_the_version_of_cargo_toml_passes() {
    let dir = repo("passes");
    git(&dir, &["tag", "v0.2.0"]);
    passes(&check(&dir, "v0.2.0"));
    git(
        &dir,
        &["tag", "-a", "-m", "the first release", "v0.1.0", "main~1"],
    );
    passes(&check(&dir, "v0.1.0"));
}

// ADR 0041: a tag of a commit that main does not hold fails, also with the version of its
// Cargo.toml.
#[test]
fn a_tag_off_main_fails() {
    let dir = repo("off-main");
    git(&dir, &["tag", "v0.3.0", "work"]);
    fails_with(&check(&dir, "v0.3.0"), "is not on origin/main");
}

// ADR 0041: a tag whose version differs from the version of Cargo.toml at the tag fails.
#[test]
fn a_tag_with_another_version_than_cargo_toml_fails() {
    let dir = repo("mismatch");
    git(&dir, &["tag", "v0.2.1"]);
    fails_with(&check(&dir, "v0.2.1"), "Cargo.toml has the version 0.2.0");
    git(&dir, &["tag", "v0.2.0", "main~1"]);
    fails_with(&check(&dir, "v0.2.0"), "Cargo.toml has the version 0.1.0");
}

// ADR 0041: a name that is not `vX.Y.Z`, or a tag that does not exist, fails.
#[test]
fn a_tag_that_is_not_a_release_tag_fails() {
    let dir = repo("not-a-release");
    git(&dir, &["tag", "v0.2"]);
    fails_with(&check(&dir, "v0.2"), "is not a release tag vX.Y.Z");
    fails_with(&check(&dir, "0.2.0"), "is not a release tag vX.Y.Z");
    fails_with(&check(&dir, "v9.9.9"), "no tag v9.9.9");
}

// ADR 0041: the check without a tag fails with its usage.
#[test]
fn the_check_without_a_tag_fails_with_its_usage() {
    let dir = repo("no-argument");
    let out = Command::new("sh")
        .arg(SCRIPT)
        .current_dir(&dir)
        .output()
        .unwrap();
    fails_with(&out, "usage: release-check.sh <tag> [<main>]");
}
