//! Visual evidence (docs/zendo/visual-evidence.md): `.githooks/evidence-comment.sh` attaches the
//! pictures of the screen to comments, and the fix of an investigation changes snapshots only on
//! purpose (EVID-5, EVID-21, AGENTS.md "Visual evidence", and the milestone visual-evidence).

use std::fs::{OpenOptions, Permissions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo_test_support::test_folder;

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/evidence-comment.sh");
const WORKFLOW: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/.github/workflows/investigate.yml"
);
const END: &str = "--end-of-call--";

/// A fake `gh` in `dir/bin`: it writes each argument of each call on a line of `dir/calls`, ends
/// each call with `END`, shows `help` for `--help`, and shows the calls so far for `view`.
fn fake_gh(dir: &Path, help: &str) -> PathBuf {
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let gh = bin.join("gh");
    let calls = dir.join("calls");
    let body = format!(
        "#!/bin/sh\nfor a in \"$@\"; do [ \"$a\" = --help ] && {{ printf '%s\\n' '{help}'; exit 0; }}; done\n[ \"$2\" = view ] && {{ cat '{calls}' 2>/dev/null; exit 0; }}\nprintf '%s\\n' \"$@\" '{END}' >> '{calls}'\n",
        calls = calls.display()
    );
    fs::write(&gh, body).unwrap();
    fs::set_permissions(&gh, Permissions::from_mode(0o755)).unwrap();
    bin
}

fn new_gh(dir: &Path) -> PathBuf {
    fake_gh(dir, "  --attach file   Attach a file")
}

/// True when the folder of the test tells the names `a` and `A` apart. A file system that does not,
/// as the one of macOS, cannot hold two pictures whose names differ only by case: a test of such
/// pictures says why it checks nothing there.
fn tells_case(dir: &Path) -> bool {
    let probe = dir.join("case");
    fs::create_dir_all(&probe).unwrap();
    fs::write(probe.join("a"), b"a").unwrap();
    let tells = !probe.join("A").exists();
    fs::remove_dir_all(&probe).unwrap();
    if !tells {
        eprintln!(
            "the folder {} does not tell a from A: it cannot hold the pictures of this test",
            dir.display()
        );
    }
    tells
}

fn pictures(dir: &Path, names: &[&str]) -> PathBuf {
    let folder = dir.join("evidence");
    fs::create_dir_all(&folder).unwrap();
    for name in names {
        fs::write(folder.join(name), b"x").unwrap();
    }
    folder
}

fn run(dir: &Path, bin: &Path, pictures: &Path, kind: &str, target: &str) -> Output {
    let path = format!("{}:{}", bin.display(), env::var("PATH").unwrap_or_default());
    Command::new("sh")
        .arg(SCRIPT)
        .arg(pictures)
        .args([kind, target])
        .current_dir(dir)
        .env("PATH", path)
        .output()
        .unwrap()
}

/// The calls of the fake `gh`, each as its list of arguments.
fn calls(dir: &Path) -> Vec<Vec<String>> {
    let text = fs::read_to_string(dir.join("calls")).unwrap_or_default();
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
    let files = call
        .windows(2)
        .filter(|pair| pair[0] == "--attach")
        .map(|pair| &pair[1]);
    files
        .map(|file| {
            Path::new(file)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

fn ok(out: &Output) {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn the_evidence_comments_hold_at_most_four_pictures() {
    // EVID-5: each comment holds at most 4 pictures; only PNG and GIF files, each file once and
    // whole, also with a space in its name.
    let dir = test_folder::temp("evidence-four");
    let bin = new_gh(&dir);
    let folder = pictures(
        &dir,
        &[
            "a.png",
            "b.png",
            "c.png",
            "d.png",
            "e.png",
            "f.gif",
            "g h.png",
            "notes.txt",
        ],
    );
    ok(&run(&dir, &bin, &folder, "pr", "17"));
    let calls = calls(&dir);
    assert_eq!(calls.len(), 2, "two comments: {calls:?}");
    assert!(
        calls.iter().all(|c| c[..3] == ["pr", "comment", "17"]),
        "{calls:?}"
    );
    let all: Vec<String> = calls.iter().flat_map(|c| attached(c)).collect();
    assert_eq!(
        (attached(&calls[0]).len(), attached(&calls[1]).len()),
        (4, 3),
        "{calls:?}"
    );
    let mut sorted = all.clone();
    sorted.sort();
    assert_eq!(
        sorted,
        [
            "a.png", "b.png", "c.png", "d.png", "e.png", "f.gif", "g h.png"
        ],
        "{calls:?}"
    );
}

#[test]
fn a_scenario_gets_one_comment_before_and_after() {
    // EVID-21: the pictures of one scenario with the same extension come in one comment, the
    // picture before first; a picture with no pair comes alone, and each picture comes once.
    let dir = test_folder::temp("evidence-pairs");
    let bin = new_gh(&dir);
    let names = [
        "menu-after.gif",
        "menu-after.png",
        "menu-before.png",
        "new tab-after.gif",
        "tab-before.gif",
    ];
    let folder = pictures(&dir, &names);
    ok(&run(&dir, &bin, &folder, "issue", "7"));
    let calls = calls(&dir);
    let comments: Vec<Vec<String>> = calls.iter().map(|c| attached(c)).collect();
    let expected = [
        vec!["menu-before.png", "menu-after.png"],
        vec!["tab-before.gif"],
        vec!["menu-after.gif"],
        vec!["new tab-after.gif"],
    ];
    assert_eq!(comments, expected, "{calls:?}");
}

#[test]
fn no_picture_posts_no_comment() {
    // EVID-5: a fix that makes no picture gets no comment, with no folder or with a
    // folder of other files.
    let dir = test_folder::temp("evidence-none");
    let bin = new_gh(&dir);
    ok(&run(&dir, &bin, &dir.join("missing"), "issue", "7"));
    let folder = pictures(&dir, &["notes.txt"]);
    ok(&run(&dir, &bin, &folder, "issue", "7"));
    assert!(calls(&dir).is_empty());
}

#[test]
fn an_old_gh_posts_nothing_and_names_the_version() {
    // EVID-5: without `--attach` (gh older than 2.99.0) the script fails and says why.
    let dir = test_folder::temp("evidence-old-gh");
    let bin = fake_gh(&dir, "  --body text   The comment body");
    let folder = pictures(&dir, &["a.png"]);
    let out = run(&dir, &bin, &folder, "issue", "7");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("2.99.0"));
    assert!(calls(&dir).is_empty());
}

#[test]
fn the_fix_updates_the_snapshots_it_means_to_change() {
    // AGENTS.md "Visual evidence", and the temporary rule of the milestone
    // visual-evidence-snapshots for changes over time: the fix changes a snapshot only on purpose
    // and commits it; the workflow of the pull request shows the pictures, so the
    // investigation makes and attaches none itself.
    // The prompt wraps its lines: compare with each run of white space as one space.
    let workflow = fs::read_to_string(WORKFLOW)
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for text in [
        "ZENDO_UPDATE_SNAPSHOTS=1",
        "only where the change of the screen is the purpose of the fix",
        "commit the snapshots",
        "While the code has no perception tests, describe in words in the pull request a change of what the user perceives over time",
    ] {
        assert!(workflow.contains(text), "investigate.yml has {text}");
    }
    for text in [
        "evidence_scratch",
        "ZENDO_EVIDENCE_DIR",
        "evidence-comment.sh",
    ] {
        assert!(!workflow.contains(text), "investigate.yml has no {text}");
    }
}

#[test]
fn a_second_run_posts_no_picture_again() {
    // EVID-5: a run again after a failure, or after a run that posted, posts each picture once;
    // an extension in capitals is a picture too.
    let dir = test_folder::temp("evidence-again");
    let bin = new_gh(&dir);
    let folder = pictures(
        &dir,
        &["a.png", "B.PNG", "menu-before.gif", "menu-after.gif"],
    );
    ok(&run(&dir, &bin, &folder, "issue", "7"));
    let first = calls(&dir);
    ok(&run(&dir, &bin, &folder, "issue", "7"));
    assert_eq!(calls(&dir), first, "the second run posts nothing");
    let comments: Vec<Vec<String>> = first.iter().map(|c| attached(c)).collect();
    assert_eq!(
        comments,
        [
            vec!["menu-before.gif", "menu-after.gif"],
            vec!["B.PNG", "a.png"]
        ],
        "{first:?}"
    );
}

#[test]
fn a_new_picture_after_is_posted_again() {
    // EVID-5: a push that changes a snapshot again gives a new picture after with the same name;
    // the script posts the pair again, and posts no other picture twice.
    let dir = test_folder::temp("evidence-changed");
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["menu-before.png", "menu-after.png", "a.png"]);
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    fs::write(folder.join("menu-after.png"), b"new").unwrap();
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let comments: Vec<Vec<String>> = calls(&dir).iter().map(|c| attached(c)).collect();
    assert_eq!(
        comments,
        [
            vec!["menu-before.png", "menu-after.png"],
            vec!["a.png"],
            vec!["menu-before.png", "menu-after.png"]
        ]
    );
}

#[test]
fn a_new_picture_alone_is_the_only_post() {
    // EVID-5: a new picture beside posted ones goes into a comment of its own; the others are not
    // posted again.
    let dir = test_folder::temp("evidence-added");
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["a.png", "b.png", "c.png", "d.png", "e.png"]);
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    fs::write(folder.join("aa.png"), b"x").unwrap();
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let comments: Vec<Vec<String>> = calls(&dir).iter().map(|c| attached(c)).collect();
    assert_eq!(
        comments,
        [
            vec!["a.png", "b.png", "c.png", "d.png"],
            vec!["e.png"],
            vec!["aa.png"]
        ]
    );
}

#[test]
fn a_picture_back_to_an_earlier_content_is_posted_again() {
    // EVID-5: the newest comment with a picture shows its current content, also after a revert.
    let dir = test_folder::temp("evidence-revert");
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["a.png"]);
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    fs::write(folder.join("a.png"), b"b").unwrap();
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    fs::write(folder.join("a.png"), b"x").unwrap();
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let calls = calls(&dir);
    assert_eq!(calls.len(), 3, "the revert is posted");
    assert_eq!(attached(&calls[2]), ["a.png"]);
}

#[test]
fn a_quoted_mark_does_not_count() {
    // EVID-5: a reply that quotes an old comment holds its mark behind "> "; the newest picture
    // is still the one that the script posted, so nothing is posted again.
    let dir = test_folder::temp("evidence-quote");
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["a.png"]);
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let old = fs::read_to_string(dir.join("calls")).unwrap();
    let mark = old
        .lines()
        .find(|l| l.starts_with("<!-- evidence:"))
        .unwrap()
        .to_string();
    fs::write(folder.join("a.png"), b"y").unwrap();
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let mut calls_file = OpenOptions::new()
        .append(true)
        .open(dir.join("calls"))
        .unwrap();
    Write::write_all(&mut calls_file, format!("> {mark}\n").as_bytes()).unwrap();
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    assert_eq!(calls(&dir).len(), 2, "the quote posts nothing");
}

#[test]
fn a_stage_word_inside_a_name_does_not_pair() {
    // EVID-21: only "-before" or "-after" right before the extension names a stage.
    let dir = test_folder::temp("evidence-inner");
    let bin = new_gh(&dir);
    let folder = pictures(
        &dir,
        &[
            "x-before.y-after.png",
            "x-after.png",
            "m-before.PNG",
            "m-after.png",
        ],
    );
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let comments: Vec<Vec<String>> = calls(&dir).iter().map(|c| attached(c)).collect();
    assert_eq!(
        comments,
        [
            vec!["m-before.PNG", "m-after.png"],
            vec!["x-after.png"],
            vec!["x-before.y-after.png"]
        ]
    );
}

#[test]
fn a_name_that_ends_a_comment_is_skipped() {
    // EVID-5: a name with "-->" would end the hidden mark; the script skips it and says so.
    let dir = test_folder::temp("evidence-arrow");
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["a-->b.png", "c.png"]);
    let out = run(&dir, &bin, &folder, "pr", "5");
    ok(&out);
    assert!(String::from_utf8_lossy(&out.stderr).contains("a-->b.png"));
    let comments: Vec<Vec<String>> = calls(&dir).iter().map(|c| attached(c)).collect();
    assert_eq!(comments, [vec!["c.png"]]);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "the default APFS does not tell a from A"
)]
fn a_second_picture_after_of_another_case_comes_alone() {
    // EVID-21: of `m-after.png` and `m-after.PNG`, one pairs with `m-before.png`, and the other
    // still comes, alone.
    let dir = test_folder::temp("evidence-two-cases");
    if !tells_case(&dir) {
        return;
    }
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["m-before.png", "m-after.png", "m-after.PNG"]);
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let mut all: Vec<String> = calls(&dir).iter().flat_map(|c| attached(c)).collect();
    all.sort();
    assert_eq!(all, ["m-after.PNG", "m-after.png", "m-before.png"]);
}

#[test]
fn a_folder_of_skipped_names_needs_no_gh() {
    // EVID-5: a folder whose only picture has "-->" in its name posts nothing, also with an old gh.
    let dir = test_folder::temp("evidence-only-arrow");
    let bin = fake_gh(&dir, "  --body text   The comment body");
    let folder = pictures(&dir, &["a-->b.png"]);
    let out = run(&dir, &bin, &folder, "pr", "5");
    ok(&out);
    assert!(calls(&dir).is_empty());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("a-->b.png"),
        "the skip is named"
    );
}

#[test]
fn a_mark_matches_its_whole_name() {
    // EVID-5: the mark of `a.png x.png` is no mark of `a.png`; a second run posts nothing.
    let dir = test_folder::temp("evidence-prefix");
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["a.png", "a.png x.png"]);
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    assert_eq!(calls(&dir).len(), 1);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "the default APFS does not tell a from A"
)]
fn each_picture_after_goes_into_one_pair() {
    // EVID-21: two pictures before of one scenario share no picture after; a pair keeps one case
    // of the extension when it can.
    let dir = test_folder::temp("evidence-cases");
    if !tells_case(&dir) {
        return;
    }
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["m-before.png", "m-before.PNG", "m-after.png"]);
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let comments: Vec<Vec<String>> = calls(&dir).iter().map(|c| attached(c)).collect();
    assert_eq!(
        comments,
        [vec!["m-before.png", "m-after.png"], vec!["m-before.PNG"]]
    );
    let dir = test_folder::temp("evidence-four-cases");
    let bin = new_gh(&dir);
    let folder = pictures(
        &dir,
        &["m-before.png", "m-before.PNG", "m-after.png", "m-after.PNG"],
    );
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let comments: Vec<Vec<String>> = calls(&dir).iter().map(|c| attached(c)).collect();
    assert_eq!(
        comments,
        [
            vec!["m-before.PNG", "m-after.PNG"],
            vec!["m-before.png", "m-after.png"]
        ]
    );
}

#[test]
fn an_arrow_in_another_file_is_no_warning() {
    // EVID-5: only a picture with "-->" in its name is skipped with a message.
    let dir = test_folder::temp("evidence-arrow-text");
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["a-->b.txt", "c.png"]);
    let out = run(&dir, &bin, &folder, "pr", "5");
    ok(&out);
    assert!(
        out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "the default APFS does not tell a from A"
)]
fn a_stage_word_in_capitals_pairs_with_its_like() {
    // EVID-21: `m-BEFORE.png` pairs with `m-AFTER.png`, and `m-before.png` with `m-after.png`.
    let dir = test_folder::temp("evidence-stage-case");
    if !tells_case(&dir) {
        return;
    }
    let bin = new_gh(&dir);
    let folder = pictures(
        &dir,
        &["m-BEFORE.png", "m-before.png", "m-after.png", "m-AFTER.png"],
    );
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let comments: Vec<Vec<String>> = calls(&dir).iter().map(|c| attached(c)).collect();
    assert_eq!(
        comments,
        [
            vec!["m-BEFORE.png", "m-AFTER.png"],
            vec!["m-before.png", "m-after.png"]
        ]
    );
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "the default APFS does not tell a from A"
)]
fn a_stage_word_in_title_case_pairs_with_its_like() {
    // EVID-21: `m-Before.png` pairs with `m-After.png`; `m-after.png` comes alone.
    let dir = test_folder::temp("evidence-title-case");
    if !tells_case(&dir) {
        return;
    }
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["m-Before.png", "m-After.png", "m-after.png"]);
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let comments: Vec<Vec<String>> = calls(&dir).iter().map(|c| attached(c)).collect();
    assert_eq!(
        comments,
        [vec!["m-Before.png", "m-After.png"], vec!["m-after.png"]]
    );
}

#[test]
fn pictures_after_alone_come_before_the_others() {
    // EVID-21: the comments come in the order that the header of the script states.
    let dir = test_folder::temp("evidence-order");
    let bin = new_gh(&dir);
    let folder = pictures(&dir, &["a.png", "b.png", "c.png", "d.png", "z-after.png"]);
    ok(&run(&dir, &bin, &folder, "pr", "5"));
    let comments: Vec<Vec<String>> = calls(&dir).iter().map(|c| attached(c)).collect();
    assert_eq!(
        comments,
        [
            vec!["z-after.png"],
            vec!["a.png", "b.png", "c.png", "d.png"]
        ]
    );
}
