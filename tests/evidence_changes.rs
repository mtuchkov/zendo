//! The pictures of the snapshots that a pull request changes (EVID-29, EVID-32, EVID-33, EVID-34
//! of docs/zendo/visual-evidence.md and docs/zendo/visual-evidence-snapshots.md).

mod evidence;

use evidence::changes;
use evidence::snapshot::{self, Frame};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use std::path::{Path, PathBuf};

/// A folder of the test, empty: an interrupted run left nothing in it.
fn folder(name: &str) -> PathBuf {
    let d = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-changes-{name}-{}", zendo::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The snapshot text of one frame of 12 × 2 cells that shows `text`.
fn snap(text: &str) -> String {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 2));
    buffer.set_string(0, 0, text, Style::new());
    snapshot::text(&[Frame { buffer, cursor: None }])
}

fn write(dir: &Path, files: &[(&str, &str)]) {
    std::fs::create_dir_all(dir).unwrap();
    files.iter().for_each(|(name, text)| std::fs::write(dir.join(format!("{name}.frames")), snap(text)).unwrap());
}

/// The files of `dir`, sorted.
fn listed(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

/// The step of the workflow of a pull request draws the pictures of the snapshots that differ
/// between the folders of `ZENDO_EVIDENCE_BEFORE` and `ZENDO_EVIDENCE_AFTER` into
/// `ZENDO_EVIDENCE_OUT` (EVID-29). It checks nothing.
#[test]
#[ignore = "a step of the workflow of a pull request runs it"]
fn draw_the_changed_snapshots() {
    let var = |name: &str| PathBuf::from(std::env::var(name).unwrap_or_else(|_| panic!("{name} names a folder")));
    let (before, after, out) = (var("ZENDO_EVIDENCE_BEFORE"), var("ZENDO_EVIDENCE_AFTER"), var("ZENDO_EVIDENCE_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let drawn = changes::draw(&before, &after, &out).unwrap();
    println!("pictures: {}", drawn.pictures.join(" "));
    println!("others: {}", drawn.others.join(" "));
}

// EVID-29, EVID-33: a changed snapshot gets a picture before and after, a new one only after, a
// deleted one only before, and a snapshot that did not change none.
#[test]
fn the_pull_request_shows_its_changed_snapshots() {
    let d = folder("shows");
    write(&d.join("before"), &[("menu", "old"), ("gone", "bye"), ("same", "same")]);
    write(&d.join("after"), &[("menu", "new"), ("added", "hi"), ("same", "same")]);
    let out = d.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let drawn = changes::draw(&d.join("before"), &d.join("after"), &out).unwrap();
    assert_eq!(drawn.pictures, ["added-after.png", "gone-before.png", "menu-before.png", "menu-after.png"]);
    assert_eq!(listed(&out), ["added-after.png", "gone-before.png", "menu-after.png", "menu-before.png"]);
    assert!(drawn.others.is_empty());
    let _ = std::fs::remove_dir_all(&d);
}

// EVID-32: of 25 changed snapshots, 20 get pictures and the other 5 are named.
#[test]
fn twenty_snapshots_at_most() {
    let d = folder("twenty");
    let names: Vec<String> = (0..25).map(|i| format!("s{i:02}")).collect();
    let (old, new): (Vec<_>, Vec<_>) = names.iter().map(|n| ((n.as_str(), "old"), (n.as_str(), "new"))).unzip();
    write(&d.join("before"), &old);
    write(&d.join("after"), &new);
    let out = d.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let drawn = changes::draw(&d.join("before"), &d.join("after"), &out).unwrap();
    assert_eq!(drawn.pictures.len(), 40, "before and after of 20 snapshots");
    assert_eq!(drawn.others, ["s20", "s21", "s22", "s23", "s24"]);
    assert_eq!(std::fs::read_to_string(out.join("others.txt")).unwrap(), "s20\ns21\ns22\ns23\ns24\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// Run git in `dir`, with a user, and give its success.
fn git(dir: &Path, args: &[&str]) -> bool {
    let out = std::process::Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "init.defaultBranch=main"]).args(args).current_dir(dir).output().unwrap();
    out.status.success()
}

// EVID-33, EVID-34: the picture before is the snapshot at the merge base, and a snapshot that only
// `main` changed after it does not show.
#[test]
fn the_picture_before_comes_from_the_merge_base() {
    let d = folder("base");
    let (repo, snaps) = (d.join("repo"), d.join("repo/tests/snapshots"));
    write(&snaps, &[("main-only", "base"), ("panel", "base"), ("deleted", "base")]);
    assert!(git(&repo, &["init", "-q"]) && git(&repo, &["add", "."]) && git(&repo, &["commit", "-qm", "base"]));
    assert!(git(&repo, &["checkout", "-qb", "pr"]));
    write(&snaps, &[("panel", "pull"), ("new", "pull")]);
    std::fs::remove_file(snaps.join("deleted.frames")).unwrap();
    assert!(git(&repo, &["add", "-A"]) && git(&repo, &["commit", "-qm", "pr"]) && git(&repo, &["checkout", "-q", "main"]));
    write(&snaps, &[("main-only", "main"), ("panel", "main")]);
    assert!(git(&repo, &["commit", "-qam", "main"]) && git(&repo, &["checkout", "-q", "pr"]));

    // A snapshot of an earlier run in the folder after does not hide the deleted one.
    write(&d.join("after"), &[("deleted", "base")]);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join(".githooks/evidence-snapshots.sh");
    let status = std::process::Command::new("sh").arg(script).args(["main"]).arg(d.join("before")).arg(d.join("after")).current_dir(&repo).status().unwrap();
    assert!(status.success());
    assert_eq!(std::fs::read_to_string(d.join("before/panel.frames")).unwrap(), snap("base"), "before is the merge base, not main");
    let out = d.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let drawn = changes::draw(&d.join("before"), &d.join("after"), &out).unwrap();
    assert_eq!(drawn.pictures, ["deleted-before.png", "new-after.png", "panel-before.png", "panel-after.png"]);
    let _ = std::fs::remove_dir_all(&d);
}

// EVID-29, EVID-32, EVID-34, EVID-45: the workflow of a pull request that changes snapshots copies
// them at the merge base and in the pull request, draws the changed ones, attaches them, and names
// the snapshots past the limit; for a pull request from a fork, it attaches none and tells so.
#[test]
fn the_workflow_draws_and_attaches_the_changed_snapshots() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/evidence.yml");
    let workflow = std::fs::read_to_string(path).unwrap();
    for text in [
        "pull_request:",
        "paths: [ \"tests/snapshots/**\" ]",
        "fetch-depth: 0",
        "sh .githooks/evidence-snapshots.sh \"$BASE\" \"$RUNNER_TEMP/before\" \"$RUNNER_TEMP/after\"",
        "cargo test --test evidence_changes -- --ignored --exact draw_the_changed_snapshots",
        "sh .githooks/evidence-comment.sh \"$OUT\" pr \"$PR\"",
        "others.txt",
        "pull-requests: write",
        "draw_the_changed_snapshots.\"",
    ] {
        assert!(workflow.contains(text), "evidence.yml has {text}");
    }
    // The steps that install gh and attach run only for a pull request of the repository, and the
    // notice only for a fork.
    let (own, fork) = ("== github.repository", "!= github.repository");
    for (step, side) in [("- name: Tell that a pull request from a fork", fork), ("- name: Install gh", own), ("- name: Attach the pictures", own)] {
        let rest = &workflow[workflow.find(step).unwrap_or_else(|| panic!("evidence.yml has {step}"))..];
        let guard = rest.lines().nth(1).unwrap_or_default().trim();
        assert_eq!(guard, format!("if: github.event.pull_request.head.repo.full_name {side}"), "{step}");
    }
}

// EVID-29: in a snapshot of several frames, the pictures show the first frame that differs.
#[test]
fn the_pictures_show_the_first_frame_that_differs() {
    let d = folder("frames");
    let frame = |text: &str| {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 2));
        buffer.set_string(0, 0, text, Style::new());
        Frame { buffer, cursor: None }
    };
    for (dir, first) in [("before", "one"), ("after", "two")] {
        std::fs::create_dir_all(d.join(dir)).unwrap();
        std::fs::write(d.join(dir).join("anim.frames"), snapshot::text(&[frame(first), frame("same")])).unwrap();
    }
    let out = d.join("out");
    std::fs::create_dir_all(&out).unwrap();
    changes::draw(&d.join("before"), &d.join("after"), &out).unwrap();
    let (b, a) = (std::fs::read(out.join("anim-before.png")).unwrap(), std::fs::read(out.join("anim-after.png")).unwrap());
    assert_ne!(b, a, "the pictures show the frames that differ");
    let _ = std::fs::remove_dir_all(&d);
}
