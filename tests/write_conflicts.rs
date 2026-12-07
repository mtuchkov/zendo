//! Write conflicts and the recovery of a backup `name~~` (docs/zendo/internals/file-writes/
//! write-conflicts.md, WRITE-23 of file-writes.md): the runtime of the test on real files, each
//! test in a repository of its own.

mod common;

use common::*;
use ratatui::crossterm::event::KeyCode;
use std::path::{Path, PathBuf};
use zendo::core::app::{Focus, Mode};
use zendo::runtime::Driver as App;

const A: &str = "docs/notes/2026-11-20-a.md";

fn read(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

fn backup(path: &Path) -> PathBuf {
    PathBuf::from(format!("{}~~", path.display()))
}

/// The screen of the app as one text.
fn screen(a: &mut App) -> String {
    draw(a, 120, 40).join("\n")
}

/// The note A open in write mode, with "mine" typed at the end of its first line and not saved.
fn writes_first_line(root: &Path) -> App {
    let mut a = app(root);
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer().mode(), Mode::Write);
    a.editor(zendo::core::editor::Msg::Cursor { row: 0, col: 3 });
    typ(&mut a, " mine");
    a
}

/// Another program changes the first line of A, and the disk tells it.
fn outside_changes_first_line(a: &mut App, root: &Path) {
    std::fs::write(root.join(A), "# A theirs\n\nfirst\n").unwrap();
    a.reload();
}

// WRITE-18, WRITE-19, WRITE-20 (the lines that can be lost): the version from outside stays in the
// file, the text of zendo goes into `name~~`, and the screen asks which version stays and shows
// the line of `name~~` that the file does not have.
#[tokio::test]
async fn a_conflict_keeps_both_versions() {
    let root = repo("conflict-keeps-both", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    outside_changes_first_line(&mut a, &root);
    let path = root.join(A);
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"), "the file keeps the version from outside");
    assert_eq!(read(&backup(&path)).as_deref(), Some("# A mine\n\nfirst\n"), "the backup has the text of zendo");
    let shown = screen(&mut a);
    assert!(shown.contains("two versions") && shown.contains("«# A mine»") && shown.contains("keep the file"), "{shown}");
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-18, WRITE-10: a save over a file that changed outside, where the change meets the text of
// zendo, writes nothing over it: the text of zendo goes into `name~~`, and the question shows.
#[tokio::test]
async fn a_save_over_a_change_that_meets_keeps_both() {
    let root = repo("conflict-at-save", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    let path = root.join(A);
    std::fs::write(&path, "# A theirs\n\nfirst\n").unwrap();
    a.save();
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"));
    assert_eq!(read(&backup(&path)).as_deref(), Some("# A mine\n\nfirst\n"));
    assert!(screen(&mut a).contains("two versions"));
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-26: while the backup waits, a save writes nothing and the backup keeps its text; the
// question comes again; after the choice of the text of zendo, the write that waited runs.
#[tokio::test]
async fn no_write_while_a_backup_waits() {
    let root = repo("conflict-no-write", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    outside_changes_first_line(&mut a, &root);
    let path = root.join(A);
    key(&mut a, KeyCode::Esc);
    assert!(!screen(&mut a).contains("two versions"), "esc decides later");
    a.editor(zendo::core::editor::Msg::Cursor { row: 2, col: 5 });
    typ(&mut a, " word");
    a.save();
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"), "no write of the file");
    assert_eq!(read(&backup(&path)).as_deref(), Some("# A mine\n\nfirst\n"), "the backup keeps its text");
    assert!(screen(&mut a).contains("two versions"), "the write brings the question again");
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(read(&path).as_deref(), Some("# A mine\n\nfirst word\n"), "the write that waited ran on the text of zendo");
    assert!(!backup(&path).exists());
    assert!(!screen(&mut a).contains("two versions"));
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-29: the choice of the file keeps the version from outside, the backup goes, and the editor
// shows the version from outside.
#[tokio::test]
async fn the_choice_of_the_file_keeps_the_version_from_outside() {
    let root = repo("conflict-choose-file", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    outside_changes_first_line(&mut a, &root);
    let path = root.join(A);
    key(&mut a, KeyCode::Char('n'));
    a.save();
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"));
    assert!(!backup(&path).exists());
    assert_eq!(a.docs.writer().editor().text(), "# A theirs\n\nfirst");
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-29: a file that changed after the question showed changes neither file at the answer, and
// the question shows again with the file as it is.
#[tokio::test]
async fn a_choice_over_a_changed_file_shows_the_conflict_again() {
    let root = repo("conflict-changed", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    outside_changes_first_line(&mut a, &root);
    let path = root.join(A);
    std::fs::write(&path, "# A again\n\nfirst\n").unwrap();
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(read(&path).as_deref(), Some("# A again\n\nfirst\n"));
    assert_eq!(read(&backup(&path)).as_deref(), Some("# A mine\n\nfirst\n"));
    assert!(screen(&mut a).contains("two versions"), "the question again");
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-23 (ADR 0029): at the start, the backup of a write that did not end is reconciled as the
// two versions of a conflict: the question says so, and the choice of the backup puts the text
// from before the write back into the file.
#[tokio::test]
async fn the_backup_of_a_stopped_write_is_reconciled_at_the_start() {
    let root = repo("conflict-recovery", &[(A, "# A\n\nfir"), (&format!("{A}~~"), "# A\n\nfirst\nsecond\n")]);
    let mut a = app(&root);
    a.tick();
    let shown = screen(&mut a);
    assert!(shown.contains("did not end") && shown.contains("«second»"), "{shown}");
    let path = root.join(A);
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(read(&path).as_deref(), Some("# A\n\nfirst\nsecond\n"));
    assert!(!backup(&path).exists());
    assert_eq!(a.docs.files().body_of(&path), Some("# A\n\nfirst\nsecond\n"), "the library has the text that stays");
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-23 (W72-5): the backup of an open document that is a link is beside the file that the link
// names: the start finds it.
#[tokio::test]
async fn the_backup_of_a_linked_open_document_is_found_at_the_start() {
    let root = repo("conflict-link", &[("away/plan.md", "# Plan\n\nhal"), ("away/plan.md~~", "# Plan\n\nhalf and whole\n"), ("docs/notes/b.md", "# B\n")]);
    std::os::unix::fs::symlink(root.join("away/plan.md"), root.join("docs/plan.md")).unwrap();
    let mut a = app(&root);
    a.open_file(root.join("docs/plan.md"));
    a.tick();
    a.look();
    let shown = screen(&mut a);
    assert!(shown.contains("did not end") && shown.contains("plan.md~~"), "{shown}");
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-27, WRITE-28: neither file holds text: the failure names the backup and the step, nothing
// is written or deleted; when the file changes, the look reads the two files again.
#[tokio::test]
async fn no_valid_version_shows_a_failure_and_looks_again() {
    let root = repo("conflict-no-text", &[]);
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    let path = root.join(A);
    std::fs::write(&path, b"\xff\xfe").unwrap();
    std::fs::write(backup(&path), b"\xfe\xff").unwrap();
    let mut a = app(&root);
    a.tick();
    let said = a.status.flash().as_ref().map(|f| f.0.clone()).unwrap_or_default();
    assert!(said.contains("2026-11-20-a.md~~") && said.contains("delete"), "{said}");
    assert_eq!(std::fs::read(&path).unwrap(), b"\xff\xfe");
    assert_eq!(std::fs::read(backup(&path)).unwrap(), b"\xfe\xff");
    std::fs::write(&path, "# A\n\nfixed\n").unwrap();
    a.look();
    assert!(screen(&mut a).contains("two versions"), "the file has text now: the question shows");
    let _ = std::fs::remove_dir_all(&root);
}
