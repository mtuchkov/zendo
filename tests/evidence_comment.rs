//! Visual evidence (docs/zendo/visual-evidence.md): `.githooks/evidence-comment.sh` attaches the
//! pictures of the screen to comments, and the investigation asks for them (EVID-5, EVID-19,
//! EVID-21, and the temporary rule of the milestone visual-evidence).

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/evidence-comment.sh");
const WORKFLOW: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/workflows/investigate.yml");
const END: &str = "--end-of-call--";

/// A fake `gh` in `dir/bin`: it writes each argument of each call on a line of `dir/calls`, ends
/// each call with `END`, and shows `help` for `--help`.
fn fake_gh(dir: &Path, help: &str) -> PathBuf {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let gh = bin.join("gh");
    let calls = dir.join("calls");
    let body = format!(
        "#!/bin/sh\nfor a in \"$@\"; do [ \"$a\" = --help ] && {{ printf '%s\\n' '{help}'; exit 0; }}; done\nprintf '%s\\n' \"$@\" '{END}' >> '{}'\n",
        calls.display()
    );
    std::fs::write(&gh, body).unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

fn new_gh(dir: &Path) -> PathBuf {
    fake_gh(dir, "  --attach file   Attach a file")
}

fn pictures(dir: &Path, names: &[&str]) -> PathBuf {
    let folder = dir.join("evidence");
    std::fs::create_dir_all(&folder).unwrap();
    for name in names {
        std::fs::write(folder.join(name), b"x").unwrap();
    }
    folder
}

fn run(dir: &Path, bin: &Path, pictures: &Path, kind: &str, target: &str) -> Output {
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    Command::new("sh").arg(SCRIPT).arg(pictures).args([kind, target]).current_dir(dir).env("PATH", path).output().unwrap()
}

/// The calls of the fake `gh`, each as its list of arguments.
fn calls(dir: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(dir.join("calls")).unwrap_or_default();
    let mut calls = vec![Vec::new()];
    for line in text.lines() {
        if line == END {
            calls.push(Vec::new());
        } else {
            calls.last_mut().unwrap().push(line.to_string());
        }
    }
    calls.pop();
    calls
}

/// The names of the files that a call attaches, in order.
fn attached(call: &[String]) -> Vec<String> {
    let files = call.windows(2).filter(|pair| pair[0] == "--attach").map(|pair| &pair[1]);
    files.map(|file| Path::new(file).file_name().unwrap().to_string_lossy().into_owned()).collect()
}

fn ok(out: &Output) {
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn the_evidence_comments_hold_at_most_four_pictures() {
    // EVID-5: each comment holds at most 4 pictures; only PNG and GIF files, each file once and
    // whole, also with a space in its name.
    let dir = zendo::test_folder::temp("evidence-four");
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["a.png", "b.png", "c.png", "d.png", "e.png", "f.gif", "g h.png", "notes.txt"]);
    ok(&run(&dir, &bin, &folder, "pr", "17"));
    let calls = calls(&dir);
    assert_eq!(calls.len(), 2, "two comments: {calls:?}");
    assert!(calls.iter().all(|c| c[..3] == ["pr", "comment", "17"]), "{calls:?}");
    let all: Vec<String> = calls.iter().flat_map(|c| attached(c)).collect();
    assert_eq!((attached(&calls[0]).len(), attached(&calls[1]).len()), (4, 3), "{calls:?}");
    let mut sorted = all.clone();
    sorted.sort();
    assert_eq!(sorted, ["a.png", "b.png", "c.png", "d.png", "e.png", "f.gif", "g h.png"], "{calls:?}");
}

#[test]
fn a_scenario_gets_one_comment_before_and_after() {
    // EVID-21: the pictures of one scenario with the same extension come in one comment, the
    // picture before first; a picture with no pair comes alone, and each picture comes once.
    let dir = zendo::test_folder::temp("evidence-pairs");
    let bin = new_gh(&dir);
    let names = ["menu-after.gif", "menu-after.png", "menu-before.png", "new tab-after.gif", "tab-before.gif"];
    let folder = pictures(&dir, &names);
    ok(&run(&dir, &bin, &folder, "issue", "7"));
    let calls = calls(&dir);
    let comments: Vec<Vec<String>> = calls.iter().map(|c| attached(c)).collect();
    let expected = [vec!["menu-after.gif"], vec!["menu-before.png", "menu-after.png"], vec!["new tab-after.gif"], vec!["tab-before.gif"]];
    assert_eq!(comments, expected, "{calls:?}");
}

#[test]
fn no_picture_posts_no_comment() {
    // EVID-5: a fix that makes no picture gets no comment, with no folder or with a
    // folder of other files.
    let dir = zendo::test_folder::temp("evidence-none");
    let bin = new_gh(&dir);
    ok(&run(&dir, &bin, &dir.join("missing"), "issue", "7"));
    let folder = pictures(&dir, &["notes.txt"]);
    ok(&run(&dir, &bin, &folder, "issue", "7"));
    assert!(calls(&dir).is_empty());
}

#[test]
fn an_old_gh_posts_nothing_and_names_the_version() {
    // EVID-5: without `--attach` (gh older than 2.99.0) the script fails and says why.
    let dir = zendo::test_folder::temp("evidence-old-gh");
    let bin = fake_gh(&dir, "  --body text   The comment body");
    let folder = pictures(&dir, &["a.png"]);
    let out = run(&dir, &bin, &folder, "issue", "7");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("2.99.0"));
    assert!(calls(&dir).is_empty());
}

#[test]
fn the_fix_asks_for_pictures_before_and_after() {
    // EVID-19, EVID-5, and the milestone visual-evidence: the prompt of the fix asks for the pictures before the change
    // first, names them, and asks for words while no renderer exists; the step after the fix
    // attaches them to the issue and to the open pull request, and its failure does not fail
    // the investigation.
    // The prompt wraps its lines: compare with each run of white space as one space.
    let workflow = std::fs::read_to_string(WORKFLOW).unwrap().split_whitespace().collect::<Vec<_>>().join(" ");
    for text in [
        "before you change any code",
        "names the first picture `<scenario>-before` and the next `<scenario>-after`",
        "an evidence test in `tests/`: an ignored test that saves the pictures of one scenario",
        "cargo test --test evidence_scratch -- --ignored --exact <name>",
        "Check that each run reports 1 passed",
        "The scenario is the name of the evidence test",
        "Do not commit the evidence test",
        "`tests/evidence_scratch.rs`",
        "stage each file by its name",
        "run it again after each later change of the code",
        "The evidence test passes clippy like every test",
        "While the code has no test renderer, write no evidence test",
        "describe the change of the screen in words",
        "ZENDO_EVIDENCE_DIR: ${{ runner.temp }}/evidence",
        "GH_REPO: ${{ github.repository }}",
        "continue-on-error: true",
        "evidence-comment.sh \"$ZENDO_EVIDENCE_DIR\" issue \"$N\"",
        "gh pr list --head \"fix/issue-$N\" --state open",
        "evidence-comment.sh \"$ZENDO_EVIDENCE_DIR\" pr \"$pr\"",
    ] {
        assert!(workflow.contains(text), "investigate.yml has {text}");
    }
}

#[test]
fn the_evidence_test_file_stays_out_of_git() {
    // EVID-23: git ignores the file of the evidence test, so it cannot go into a commit.
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("git").args(["-C", root, "check-ignore", "-q", "tests/evidence_scratch.rs"]).status().unwrap();
    assert!(out.success(), "git ignores tests/evidence_scratch.rs");
    let out = Command::new("git").args(["-C", root, "check-ignore", "-q", "tests/evidence_comment.rs"]).status().unwrap();
    assert!(!out.success(), "git keeps the other tests");
}
