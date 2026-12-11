//! The screen scenarios with snapshots (EVID-27, EVID-28, EVID-30 of
//! docs/zendo/visual-evidence.md): one for each panel and one for each main edge case.
//! `ZENDO_UPDATE_SNAPSHOTS=1 cargo nextest run --test snapshots` writes their snapshots.

mod common;
mod evidence;

use common::*;
use evidence::snapshot::Frame;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use zendo::core::app::{Focus, Msg};
use zendo::runtime::Driver as App;

const NOTE: &str = "docs/notes/2026-11-20-a.md";
const TEXT: &str = "# A note\n\nThe first paragraph of the note, with a [link](b.md) and some **bold** text.\n\nПо-русски: съешь же ещё этих мягких французских булок, да выпей *чаю*.\n\n- one item\n- another item\n\n```rust\nfn main() {}\n```\n";

/// The local time of each file of a scenario: the header of a file shows it to the minute, in the
/// time zone of the machine, so the scenario fixes the time that it shows, not the instant.
fn pinned_time() -> std::time::SystemTime {
    let local = chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 11, 20, 10, 30, 0).unwrap();
    std::time::SystemTime::from(local)
}

/// A repository of a scenario: its files have the time of `pinned_time`.
fn scene_repo(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let root = repo(&format!("snap-{name}"), files);
    for (path, _) in files {
        std::fs::File::options().write(true).open(root.join(path)).unwrap().set_modified(pinned_time()).unwrap();
    }
    root
}

/// The app of `root` on a fixed machine: the help names no version, commit or folder of the build,
/// and dates take the format of the locale C, whatever the machine has (EVID-6).
fn scene_app(root: &std::path::Path) -> App {
    let machine = zendo::core::app::Machine { version: "zendo (test)".to_string(), dates: zendo::text::editor::DateFormat::from_locale("C"), ..Default::default() };
    App::on_machine(config(root), machine).unwrap()
}

/// The app of a scenario on a terminal of `w` × `h` cells, with `files`.
fn scene(name: &str, files: &[(&str, &str)], w: u16, h: u16) -> (std::path::PathBuf, App) {
    let root = scene_repo(name, files);
    let mut a = scene_app(&root);
    a.send(Msg::Resize { width: w, height: h });
    (root, a)
}

/// The frame of `app` on a test terminal of `w` × `h` cells.
fn frame(app: &mut App, w: u16, h: u16) -> Frame {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| app.draw(f)).unwrap();
    Frame::of(&mut terminal)
}

/// Check the frame of `app` against the snapshot of `scenario`, and remove the repository.
fn snap(scenario: &str, root: std::path::PathBuf, app: &mut App, w: u16, h: u16) {
    let f = frame(app, w, h);
    let _ = std::fs::remove_dir_all(&root);
    evidence::check(scenario, &[f]);
}

/// The scenarios of EVID-30, by the name of their snapshot.
const SCENARIOS: [&str; 11] = ["note", "tree", "chat", "delta", "bars", "find", "help", "themes", "empty", "long-line", "small"];

// EVID-27, EVID-28, EVID-30: the note.
#[test]
fn note() {
    let (root, mut a) = scene("note", &[(NOTE, TEXT)], 100, 30);
    a.open_file(root.join(NOTE));
    snap("note", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30: the file tree.
#[test]
fn tree() {
    let files = [(NOTE, TEXT), ("docs/b.md", "# B\n"), ("src/main.rs", "fn main() {}\n"), ("README.md", "# R\n")];
    let (root, mut a) = scene("tree", &files, 100, 30);
    a.open_file(root.join(NOTE));
    a.toggle_tree();
    snap("tree", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30: the chat.
#[tokio::test]
async fn chat() {
    let (root, mut a) = scene("chat", &[(NOTE, TEXT)], 120, 30);
    a.open_file(root.join(NOTE));
    a.open_panel();
    a.focus_on(Focus::Claude);
    // The mock agent starts in its own process: the scenario waits for the end of its start, so
    // that the frame does not depend on how fast the machine is.
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while frame(&mut a, 120, 30).rows().iter().any(|r| r.contains("starting zendo-mock-agent")) {
        assert!(std::time::Instant::now() < end, "the mock agent did not start");
        a.tick();
        a.next_message(std::time::Duration::from_millis(50)).await;
    }
    let (thread, at) = (zendo::core::app::info::key(&a), a.now());
    let replay = |user: bool, text: &str| Msg::Agent(zendo::agent::Event::Replay { key: thread.clone(), user, text: text.to_string() });
    a.send_at(replay(true, "What does the note say?"), at);
    a.send_at(replay(false, "The note has **one paragraph**, a list of two items and a block of Rust code."), at);
    a.send_at(Msg::Tick, at);
    snap("chat", root, &mut a, 120, 30);
}

// EVID-27, EVID-28, EVID-30: the delta.
#[test]
fn delta() {
    let before = "# A note\n\nThe first paragraph.\n\nA line that goes.\n";
    let now = "# A note\n\nThe first paragraph, longer now.\n\nA line that comes.\n";
    let root = scene_repo("delta", &[(NOTE, now)]);
    saved(&root, |s| {
        let at = chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 11, 20, 10, 0, 0).unwrap();
        s.file(NOTE).seen = Some(zendo::setup::state::Snapshot { hash: zendo::setup::state::hash(before), text: before.to_string(), at });
    });
    let mut a = scene_app(&root);
    a.send(Msg::Resize { width: 120, height: 30 });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('d'));
    // The delta starts on the base of the worktree; `b` takes the last visit, which this scenario
    // keeps (WORK-6, WORK-14 of docs/zendo/work.md).
    key(&mut a, KeyCode::Char('b'));
    snap("delta", root, &mut a, 120, 30);
}

// EVID-27, EVID-28, EVID-30: the top bar and the status bar in write mode.
#[test]
fn bars() {
    let (root, mut a) = scene("bars", &[(NOTE, TEXT)], 100, 12);
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    snap("bars", root, &mut a, 100, 12);
}

// EVID-27, EVID-28, EVID-30: the find panel.
#[test]
fn find() {
    let (root, mut a) = scene("find", &[(NOTE, TEXT), ("docs/b.md", "# B\n\nthe other file\n")], 100, 30);
    a.open_file(root.join(NOTE));
    a.open_find();
    snap("find", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30: the help.
#[test]
fn help() {
    let (root, mut a) = scene("help", &[(NOTE, TEXT)], 100, 30);
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(1));
    snap("help", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30: the theme picker.
#[test]
fn themes() {
    let (root, mut a) = scene("themes", &[(NOTE, TEXT)], 120, 30);
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('t'));
    snap("themes", root, &mut a, 120, 30);
}

// EVID-27, EVID-28, EVID-30: the edge case of an empty repository.
#[test]
fn empty() {
    let (root, mut a) = scene("empty", &[], 100, 30);
    snap("empty", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30: the edge case of a line longer than its pane.
#[test]
fn long_line() {
    let long = format!("# Long\n\n{}\n\n```\n{}\n```\n", "word ".repeat(80), "x".repeat(200));
    let (root, mut a) = scene("long-line", &[(NOTE, &long)], 80, 24);
    a.open_file(root.join(NOTE));
    snap("long-line", root, &mut a, 80, 24);
}

// EVID-27, EVID-28, EVID-30: the edge case of a terminal of 40 × 12 cells.
#[test]
fn small() {
    let (root, mut a) = scene("small", &[(NOTE, TEXT)], 40, 12);
    a.open_file(root.join(NOTE));
    snap("small", root, &mut a, 40, 12);
}

// EVID-30: each panel and each main edge case of the milestone has a scenario and a snapshot.
#[test]
fn each_panel_has_a_scenario() {
    let source = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots.rs")).unwrap();
    for name in SCENARIOS {
        assert!(source.contains(&format!("snap(\"{name}\"")), "the scenario {name} has a test");
        // A run that writes the snapshots runs this test beside the scenarios that write them.
        let writing = std::env::var("ZENDO_UPDATE_SNAPSHOTS").is_ok_and(|v| v == "1");
        assert!(writing || evidence::folder().join(format!("{name}.frames")).exists(), "the scenario {name} has a snapshot");
    }
    let files = std::fs::read_dir(evidence::folder()).unwrap().filter(|e| e.as_ref().unwrap().path().extension().is_some_and(|x| x == "frames")).count();
    if !std::env::var("ZENDO_UPDATE_SNAPSHOTS").is_ok_and(|v| v == "1") {
        assert_eq!(files, SCENARIOS.len(), "each snapshot has its scenario in SCENARIOS");
    }
}

/// Run git in `dir`, with a user, and give its success.
fn git(dir: &std::path::Path, args: &[&str]) -> bool {
    let out = std::process::Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "init.defaultBranch=main"]).args(args).current_dir(dir).output().unwrap();
    out.status.success()
}

// EVID-40: two branches that change different lines of one snapshot do not merge: git stops at a
// conflict in the snapshot, by the attributes of the snapshot folder.
#[test]
fn two_branches_do_not_merge_a_snapshot() {
    let dir = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-snap-merge-{}", zendo::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    let snaps = dir.join("tests/snapshots");
    std::fs::create_dir_all(&snaps).unwrap();
    std::fs::copy(evidence::folder().join(".gitattributes"), snaps.join(".gitattributes")).unwrap();
    let file = snaps.join("menu.frames");
    // The rows that change lie far apart, so that git merges them by lines without the attributes.
    let lines = |a: &str, b: &str| format!("zendo snapshot 1\nframe 3 6 cursor -\n|{a}|\n|ccc|\n|ddd|\n|eee|\n|fff|\n|{b}|\nend\n");
    std::fs::write(&file, lines("aaa", "bbb")).unwrap();
    assert!(git(&dir, &["init", "-q"]) && git(&dir, &["add", "."]) && git(&dir, &["commit", "-qm", "base"]));
    assert!(git(&dir, &["checkout", "-qb", "one"]));
    std::fs::write(&file, lines("AAA", "bbb")).unwrap();
    assert!(git(&dir, &["commit", "-qam", "one"]) && git(&dir, &["checkout", "-q", "main"]));
    std::fs::write(&file, lines("aaa", "BBB")).unwrap();
    assert!(git(&dir, &["commit", "-qam", "two"]));
    assert!(!git(&dir, &["merge", "-q", "one"]), "the merge stops");
    let out = std::process::Command::new("git").args(["diff", "--name-only", "--diff-filter=U"]).current_dir(&dir).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "tests/snapshots/menu.frames");
    let _ = std::fs::remove_dir_all(&dir);
}

// EVID-6: a scenario on a root folder in a temp folder of the test writes a snapshot with no path
// of the temp folder, the home folder or the checkout, and no user name.
#[test]
fn a_snapshot_holds_no_machine_path() {
    let (root, mut a) = scene("machine", &[(NOTE, TEXT)], 100, 30);
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(1));
    let text = evidence::snapshot::text(&[frame(&mut a, 100, 30)]);
    let _ = std::fs::remove_dir_all(&root);
    evidence::machine_free(&text).unwrap();
    assert!(!text.contains(&root.to_string_lossy().into_owned()), "{text}");
    let home = std::env::var("HOME").unwrap();
    let marked = format!("{text}|{home}/x|");
    assert!(evidence::machine_free(&marked).is_err(), "the check finds a path of the home folder");
}
