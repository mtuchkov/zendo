//! Write conflicts and the recovery of a backup `name~~` (docs/zendo/internals/file-writes/
//! write-conflicts.md, WRITE-23 of file-writes.md): the runtime of the test on real files, each
//! test in a repository of its own.
use crate::common;
use crate::common::docs_mode;
use crate::common::file_act;
use zendo::core::shared::writes_io;

use common::{app, draw, key, repo, status_bar, typ};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use std::fs as std_fs;
use std::fs::Permissions;
use std::os::unix::fs as unix_fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use zendo::core::app::query;
use zendo::core::app::wake::SAVING_AFTER;
use zendo::core::app::{FileOp, Focus, Mode};
use zendo::core::{app as core_app, docs};
use zendo::keys;
use zendo::keys::{KeyCode, KeyEvent};
use zendo::runtime::Driver as App;
use zendo::runtime::platform::clock;

const A: &str = "docs/notes/2026-11-20-a.md";

fn read(path: &Path) -> Option<String> {
    std_fs::read_to_string(path).ok()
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
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    a.editor(docs::Msg::editor_cursor(0, 3));
    typ(&mut a, " mine");
    a
}

/// Another program changes the first line of A, and the disk tells it.
fn outside_changes_first_line(a: &mut App, root: &Path) {
    std_fs::write(root.join(A), "# A theirs\n\nfirst\n").unwrap();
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
    assert_eq!(
        read(&path).as_deref(),
        Some("# A theirs\n\nfirst\n"),
        "the file keeps the version from outside"
    );
    assert_eq!(
        read(&backup(&path)).as_deref(),
        Some("# A mine\n\nfirst\n"),
        "the backup has the text of zendo"
    );
    let shown = screen(&mut a);
    assert!(
        shown.contains("two versions")
            && shown.contains("− # A mine")
            && shown.contains("keep the file"),
        "{shown}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-18, WRITE-10: a save over a file that changed outside, where the change meets the text of
// zendo, writes nothing over it: the text of zendo goes into `name~~`, and the question shows.
#[tokio::test]
async fn a_save_over_a_change_that_meets_keeps_both() {
    let root = repo("conflict-at-save", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    let path = root.join(A);
    std_fs::write(&path, "# A theirs\n\nfirst\n").unwrap();
    a.save();
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"));
    assert_eq!(read(&backup(&path)).as_deref(), Some("# A mine\n\nfirst\n"));
    assert!(screen(&mut a).contains("two versions"));
    let _ = std_fs::remove_dir_all(&root);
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
    assert!(
        !screen(&mut a).contains("two versions"),
        "esc decides later"
    );
    a.editor(docs::Msg::editor_cursor(2, 5));
    typ(&mut a, " word");
    a.save();
    assert_eq!(
        read(&path).as_deref(),
        Some("# A theirs\n\nfirst\n"),
        "no write of the file"
    );
    assert_eq!(
        read(&backup(&path)).as_deref(),
        Some("# A mine\n\nfirst\n"),
        "the backup keeps its text"
    );
    assert!(
        screen(&mut a).contains("two versions"),
        "the write brings the question again"
    );
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(
        read(&path).as_deref(),
        Some("# A mine\n\nfirst word\n"),
        "the write that waited ran on the text of zendo"
    );
    assert!(!backup(&path).exists());
    assert!(!screen(&mut a).contains("two versions"));
    let _ = std_fs::remove_dir_all(&root);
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
    assert!(
        !query::docs(&a).edit_dirty(),
        "the version that stays is saved"
    );
    assert!(
        !flash(&a).contains("edits since the question"),
        "S74-23 (m22): no edits, no word of them: {}",
        flash(&a)
    );
    a.save();
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"));
    assert!(!backup(&path).exists());
    assert_eq!(query::docs(&a).edit_text(), "# A theirs\n\nfirst");
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-29: a file that changed after the question showed changes neither file at the answer, and
// the question shows again with the file as it is.
#[tokio::test]
async fn a_choice_over_a_changed_file_shows_the_conflict_again() {
    let root = repo("conflict-changed", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    outside_changes_first_line(&mut a, &root);
    let path = root.join(A);
    std_fs::write(&path, "# A again\n\nfirst\n").unwrap();
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(read(&path).as_deref(), Some("# A again\n\nfirst\n"));
    assert_eq!(read(&backup(&path)).as_deref(), Some("# A mine\n\nfirst\n"));
    assert!(
        screen(&mut a).contains("two versions"),
        "the question again"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-23 (ADR 0029): at the start, the backup of a write that did not end is reconciled as the
// two versions of a conflict: the question says so, and the choice of the backup puts the text
// from before the write back into the file.
#[tokio::test]
async fn the_backup_of_a_stopped_write_is_reconciled_at_the_start() {
    let root = repo(
        "conflict-recovery",
        &[
            (A, "# A\n\nfir"),
            (&format!("{A}~~"), "# A\n\nfirst\nsecond\n"),
        ],
    );
    let mut a = app(&root);
    a.tick();
    let shown = screen(&mut a);
    assert!(
        shown.contains("second") && shown.contains("− second"),
        "{shown}"
    );
    let path = root.join(A);
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(read(&path).as_deref(), Some("# A\n\nfirst\nsecond\n"));
    assert!(!backup(&path).exists());
    assert_eq!(
        query::docs(&a).body_of(&path),
        Some("# A\n\nfirst\nsecond\n"),
        "the library has the text that stays"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-23 (W72-5): the backup of an open document that is a link is beside the file that the link
// names: the start finds it.
#[tokio::test]
async fn the_backup_of_a_linked_open_document_is_found_at_the_start() {
    let root = repo(
        "conflict-link",
        &[
            ("away/plan.md", "# Plan\n\nhal"),
            ("away/plan.md~~", "# Plan\n\nhalf and whole\n"),
            ("docs/notes/b.md", "# B\n"),
        ],
    );
    unix_fs::symlink(root.join("away/plan.md"), root.join("docs/plan.md")).unwrap();
    let mut a = app(&root);
    a.open_file(root.join("docs/plan.md"));
    a.tick();
    a.look();
    let shown = screen(&mut a);
    assert!(
        shown.contains("second") && shown.contains("plan.md~~"),
        "{shown}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-27, WRITE-28: neither file holds text: the failure names the backup and the step, nothing
// is written or deleted; when the file changes, the look reads the two files again.
#[tokio::test]
async fn no_valid_version_shows_a_failure_and_looks_again() {
    let root = repo("conflict-no-text", &[]);
    std_fs::create_dir_all(root.join("docs/notes")).unwrap();
    let path = root.join(A);
    std_fs::write(&path, b"\xff\xfe").unwrap();
    std_fs::write(backup(&path), b"\xfe\xff").unwrap();
    let mut a = app(&root);
    a.tick();
    let said = query::status(&a).view().said.unwrap_or_default();
    assert!(
        said.contains("2026-11-20-a.md~~") && said.contains("delete"),
        "{said}"
    );
    assert_eq!(std_fs::read(&path).unwrap(), b"\xff\xfe");
    assert_eq!(std_fs::read(backup(&path)).unwrap(), b"\xfe\xff");
    std_fs::write(&path, "# A\n\nfixed\n").unwrap();
    a.look();
    assert!(
        screen(&mut a).contains("two versions"),
        "the file has text now: the question shows"
    );
    let _ = std_fs::remove_dir_all(&root);
}

fn flash(a: &App) -> String {
    query::status(a).view().said.unwrap_or_default()
}

/// A conflict of the first line of A: the file has the version from outside, `name~~` the text of
/// zendo, and the question shows.
fn conflict(root: &Path) -> App {
    let mut a = writes_first_line(root);
    outside_changes_first_line(&mut a, root);
    assert!(backup(&root.join(A)).exists(), "the conflict keeps both");
    a
}

// WRITE-18, FAIL-6 (S74-1): a keep that fails says that the text of zendo is only in the editor and
// keeps it not saved; the next save tries the keep again, and the question shows.
#[tokio::test]
async fn a_failed_keep_is_told_and_the_next_save_keeps_both() {
    use std::os::unix::fs::PermissionsExt;
    let root = repo("conflict-keep-fails", &[(A, "# A\n\nfirst\n")]);
    let notes = root.join("docs/notes");
    let mut a = writes_first_line(&root);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o555)).unwrap();
    outside_changes_first_line(&mut a, &root);
    let said = flash(&a);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o755)).unwrap();
    assert!(said.contains("only in the editor"), "{said}");
    assert!(
        query::docs(&a).edit_dirty(),
        "the text of zendo is not saved"
    );
    a.save();
    let path = root.join(A);
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"));
    assert_eq!(read(&backup(&path)).as_deref(), Some("# A mine\n\nfirst\n"));
    assert!(screen(&mut a).contains("two versions"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-18, WRITE-29 (S74-2): a backup that the user deleted by hand is no choice of the text of
// zendo: the file keeps the version from outside, and the text of zendo goes into a new `name~~`
// with the question again.
#[tokio::test]
async fn a_backup_deleted_by_hand_writes_nothing_over_the_file() {
    let root = repo("conflict-deleted", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    let path = root.join(A);
    a.look();
    std_fs::remove_file(backup(&path)).unwrap();
    a.look();
    assert_eq!(
        read(&path).as_deref(),
        Some("# A theirs\n\nfirst\n"),
        "the version from outside stays"
    );
    assert_eq!(
        read(&backup(&path)).as_deref(),
        Some("# A mine\n\nfirst\n"),
        "the text of zendo is kept again"
    );
    assert!(screen(&mut a).contains("two versions"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-29, WRITE-18 (S74-2, S74-3): `n` when the backup went keeps the file; the edits saved since
// the question go onto it, and the status bar says so.
#[tokio::test]
async fn keep_the_file_keeps_it_and_the_edits_since_the_question() {
    let root = repo("conflict-n-edits", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    let path = root.join(A);
    key(&mut a, KeyCode::Esc);
    a.editor(docs::Msg::editor_cursor(2, 5));
    typ(&mut a, " word");
    a.save();
    std_fs::remove_file(backup(&path)).unwrap();
    key(&mut a, KeyCode::Char('n'));
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst word\n"));
    assert!(
        flash(&a).contains("edits since the question"),
        "{}",
        flash(&a)
    );
    assert_eq!(query::docs(&a).edit_text(), "# A theirs\n\nfirst word");
    // S74-18 (m17): the merged text was the write that ended: a change from outside reaches the
    // editor again.
    std_fs::write(&path, "# A theirs\n\nfirst word\n\nmore\n").unwrap();
    a.look();
    assert_eq!(
        query::docs(&a).edit_text(),
        "# A theirs\n\nfirst word\n\nmore"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-18 (S74-3): the file made equal to `name~~` outside zendo: the backup goes with no
// question, and the text saved since the question is written on it.
#[tokio::test]
async fn equal_files_keep_the_edits_since_the_question() {
    let root = repo("conflict-equal", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    let path = root.join(A);
    key(&mut a, KeyCode::Esc);
    a.editor(docs::Msg::editor_cursor(2, 5));
    typ(&mut a, " word");
    a.save();
    std_fs::copy(backup(&path), &path).unwrap();
    a.look();
    assert_eq!(read(&path).as_deref(), Some("# A mine\n\nfirst word\n"));
    assert!(!backup(&path).exists());
    assert!(
        !flash(&a).contains("edits since the question"),
        "the edits were made on this version: {}",
        flash(&a)
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-23 (S74-3): `n` on the backup of a stopped write keeps the file, and the edits made on it
// while the question waited are written.
#[tokio::test]
async fn keep_the_file_of_a_stopped_write_writes_its_edits() {
    let root = repo(
        "conflict-recovery-edits",
        &[
            (A, "# A\n\nfir"),
            (&format!("{A}~~"), "# A\n\nfirst\nsecond\n"),
        ],
    );
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.tick();
    key(&mut a, KeyCode::Esc);
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(2, 3));
    typ(&mut a, "st");
    a.save();
    key(&mut a, KeyCode::Char('n'));
    let path = root.join(A);
    assert_eq!(read(&path).as_deref(), Some("# A\n\nfirst\n"));
    assert!(!backup(&path).exists());
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-26 (S74-7): a rename of a file whose backup of a conflict waits does not happen; the
// question shows.
#[tokio::test]
async fn a_rename_waits_for_the_choice() {
    let root = repo("conflict-rename", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    key(&mut a, KeyCode::Esc);
    let (path, target) = (root.join(A), root.join("docs/notes/z.md"));
    a.perform_now(vec![core_app::Cmd::File(FileOp::Move {
        old: path.clone(),
        target: target.clone(),
        done: Some("renamed"),
    })]);
    assert!(
        path.exists() && backup(&path).exists() && !target.exists(),
        "the runtime does not move it"
    );
    assert!(flash(&a).contains("a.md~~"), "{}", flash(&a));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-26 (S74-7): the core does not ask for a move or a delete of a file whose backup waits:
// the status bar says why, and the question shows again.
#[tokio::test]
async fn the_core_asks_for_no_move_while_a_backup_waits() {
    let root = repo("conflict-rename-core", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    key(&mut a, KeyCode::Esc);
    let path = root.join(A);
    // The delete of the file tree: its question, and `y`.
    file_act(&mut a, A, 'd');
    key(&mut a, KeyCode::Char('y'));
    assert!(path.exists(), "the delete is held");

    assert!(flash(&a).contains("choose it first"), "{}", flash(&a));
    assert!(
        screen(&mut a).contains("two versions"),
        "the question shows again"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-29, MOUSE-3 (S74-12): the answers of the question take a click: `keep name~~` puts the
// text of zendo into the file.
#[tokio::test]
async fn the_answers_take_a_click() {
    use zendo::keys::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let root = repo("conflict-click", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    draw(&mut a, 120, 40);
    let at = a
        .place_of(&core_app::Target::ConflictAnswer(true))
        .expect("the answer is on the screen");
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: at.x,
            row: at.y,
            modifiers: KeyModifiers::NONE,
        });
    }
    assert_eq!(read(&root.join(A)).as_deref(), Some("# A mine\n\nfirst\n"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-20, OVERLAY-2 (S74-9): long lost lines leave the question and its answers on a screen of
// 80 by 24.
#[tokio::test]
async fn the_question_fits_a_small_screen() {
    let long = "a long paragraph of the note ".repeat(12);
    let root = repo(
        "conflict-small",
        &[(A, &format!("# A\n\n{long}1\n\n{long}2\n\n{long}3\n"))],
    );
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(0, 3));
    typ(&mut a, " mine");
    std_fs::write(root.join(A), "# A theirs\n").unwrap();
    a.reload();
    let shown = draw(&mut a, 80, 24).join("\n");
    assert!(
        shown.contains("Which version") && shown.contains("keep the file"),
        "{shown}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// FAIL-6, WRITE-26 (S73-8): after `esc`, a refused delete and the open of the file bring the
// question back, also for a backup with no file.
#[tokio::test]
async fn a_refused_operation_and_an_open_bring_the_question_back() {
    let root = repo(
        "conflict-refused-again",
        &[(A, "# A\n\nfir"), (&format!("{A}~~"), "# A\n\nfirst\n")],
    );
    let mut a = app(&root);
    a.tick();
    assert!(screen(&mut a).contains("two versions"));
    key(&mut a, KeyCode::Esc);
    let path = root.join(A);
    a.perform_now(vec![core_app::Cmd::File(FileOp::Delete {
        path: path.clone(),
    })]);
    assert!(path.exists(), "the delete does not happen");
    assert!(
        screen(&mut a).contains("two versions"),
        "the refusal brings the question back"
    );
    key(&mut a, KeyCode::Esc);
    std_fs::remove_file(&path).unwrap();
    a.open_file(path.clone());
    a.tick();
    assert!(
        screen(&mut a).contains("two versions"),
        "the open of the file brings the question back"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-18, WRITE-19, WRITE-29 (S74-14): a conflict meets a `name~~` that was there (of a second
// zendo, or a write that stopped): it is not the text of zendo. The question says so; `y` keeps
// that version in the file, and the text of zendo goes into a new `name~~` with the question.
#[tokio::test]
async fn a_backup_that_was_there_is_not_the_text_of_zendo() {
    let root = repo("conflict-foreign", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    let path = root.join(A);
    std_fs::write(backup(&path), "# A older\n\nfirst\n").unwrap();
    outside_changes_first_line(&mut a, &root);
    let asked = query::docs(&a).conflicts_view().words;
    assert!(
        asked.contains("a second version")
            && asked.contains("keeps it apart")
            && !asked.contains("keeps the text of zendo"),
        "{asked}"
    );
    assert!(
        query::docs(&a).edit_dirty(),
        "S74-23 (n2): the text of zendo is in no file: not saved"
    );
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(
        read(&path).as_deref(),
        Some("# A older\n\nfirst\n"),
        "the version that the user chose"
    );
    assert_eq!(
        query::docs(&a).body_of(&path),
        Some("# A older\n\nfirst\n"),
        "S74-23 (n4): the library has the version that the user chose"
    );
    assert_eq!(
        read(&backup(&path)).as_deref(),
        Some("# A mine\n\nfirst\n"),
        "the text of zendo, kept apart"
    );
    let asked = query::docs(&a).conflicts_view().words;
    assert!(
        asked.contains("keeps the text of zendo"),
        "the question of the text of zendo: {asked}"
    );
    assert!(
        asked.contains("keeps the version that you chose"),
        "S74-28 (M18): {asked}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-18, WRITE-3 (S74-17): words typed and not saved yet stay at a choice that comes with no
// key: the file made equal to `name~~` outside takes them; so does the answer to a question that a
// refused delete brought back.
#[tokio::test]
async fn words_not_saved_yet_stay_at_a_choice() {
    let root = repo("conflict-unsaved", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    let path = root.join(A);
    key(&mut a, KeyCode::Esc);
    a.editor(docs::Msg::editor_cursor(2, 5));
    typ(&mut a, " word");
    std_fs::copy(backup(&path), &path).unwrap();
    a.look();
    assert_eq!(
        read(&path).as_deref(),
        Some("# A mine\n\nfirst word\n"),
        "the words go into the file"
    );

    let root = repo("conflict-unsaved-y", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    let path = root.join(A);
    key(&mut a, KeyCode::Esc);
    a.editor(docs::Msg::editor_cursor(2, 5));
    typ(&mut a, " word");
    a.perform_now(vec![core_app::Cmd::File(FileOp::Delete {
        path: path.clone(),
    })]);
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(read(&path).as_deref(), Some("# A mine\n\nfirst word\n"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-18 (S74-18, m15): `n` when the edits since the question meet the version that stays: the
// file keeps that version, and the text of zendo goes into a new `name~~` with the question.
#[tokio::test]
async fn edits_that_meet_the_version_that_stays_are_kept() {
    let root = repo("conflict-n-meets", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    let path = root.join(A);
    key(&mut a, KeyCode::Esc);
    a.editor(docs::Msg::editor_cursor(0, 8));
    typ(&mut a, " too");
    a.save();
    key(&mut a, KeyCode::Char('n'));
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"));
    assert_eq!(
        read(&backup(&path)).as_deref(),
        Some("# A mine too\n\nfirst\n"),
        "the text of zendo is kept"
    );
    assert!(
        flash(&a).contains("meet the version that stays"),
        "{}",
        flash(&a)
    );
    let asked = query::docs(&a).conflicts_view().words;
    assert!(
        asked.contains("keeps the version that you chose"),
        "S74-28 (M13): {asked}"
    );
    assert!(screen(&mut a).contains("two versions"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-18, WRITE-3 (S74-18, m16): the version that stays has no text: the text of zendo stays in
// the editor, not saved, and the status bar says so.
#[tokio::test]
async fn a_version_with_no_text_keeps_the_text_of_zendo_in_the_editor() {
    let root = repo("conflict-no-text-chosen", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    let path = root.join(A);
    key(&mut a, KeyCode::Esc);
    a.editor(docs::Msg::editor_cursor(2, 5));
    typ(&mut a, " word");
    a.save();
    std_fs::remove_file(&path).unwrap();
    a.look();
    key(&mut a, KeyCode::Char('n'));
    assert!(flash(&a).contains("only in the editor"), "{}", flash(&a));
    assert!(query::docs(&a).edit_dirty());
    let _ = std_fs::remove_dir_all(&root);
}

// FAIL-6, WRITE-26 (S73-12): a refused move onto the name of a backup with no file brings the
// question of that name back.
#[tokio::test]
async fn a_refused_move_onto_an_orphan_backup_brings_its_question() {
    let b = "docs/notes/2026-11-21-b.md";
    let root = repo(
        "conflict-move-orphan",
        &[(&format!("{A}~~"), "# A\n\nbefore\n"), (b, "# B\n")],
    );
    let mut a = app(&root);
    a.tick();
    assert!(screen(&mut a).contains("two versions"));
    key(&mut a, KeyCode::Esc);
    a.perform_now(vec![core_app::Cmd::File(FileOp::Move {
        old: root.join(b),
        target: root.join(A),
        done: Some("renamed"),
    })]);
    assert!(root.join(b).exists() && !root.join(A).exists());
    assert!(
        screen(&mut a).contains("two versions"),
        "the question of the target comes back"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-20, OVERLAY-2: the question shows each change of `name~~` that the version from outside
// loses; on a screen of 80 by 24 the list scrolls, and the answers stay on the screen.
#[tokio::test]
async fn the_question_shows_every_lost_change() {
    let paragraph = |n: usize, who: &str| format!("paragraph {n} {who}");
    let base: String = (0..12)
        .map(|n| format!("{}\n\n", paragraph(n, "base")))
        .collect();
    let root = repo("conflict-all-changes", &[(A, &format!("# A\n\n{base}"))]);
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    // The user writes the end of each paragraph again: `base` becomes `mine`.
    for n in 0..12 {
        let col = paragraph(n, "base").len();
        a.editor(docs::Msg::editor_cursor(2 + 2 * n, col));
        (0..4).for_each(|_| key(&mut a, KeyCode::Backspace));
        typ(&mut a, "mine");
    }
    let theirs: String = (0..12)
        .map(|n| format!("{}\n\n", paragraph(n, "theirs")))
        .collect();
    std_fs::write(root.join(A), format!("# A\n\n{theirs}")).unwrap();
    a.reload();
    let shown = draw(&mut a, 80, 24).join("\n");
    assert!(
        shown.contains("− paragraph 0 mine") && shown.contains("keep the file"),
        "{shown}"
    );
    assert!(
        !shown.contains("− paragraph 11 mine"),
        "the list scrolls: {shown}"
    );
    for _ in 0..40 {
        key(&mut a, KeyCode::Down);
    }
    let shown = draw(&mut a, 80, 24).join("\n");
    assert!(
        shown.contains("− paragraph 11 mine")
            && shown.contains("+ paragraph 11 theirs")
            && shown.contains("keep the file"),
        "{shown}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-34, WRITE-7, WRITE-18, FAIL-4 (S74-20, S74-6): a quit while a text of zendo is in no file (it
// waits for the choice of a version) keeps zendo open once and names the file and the question;
// the second quit leaves. A conflict whose text of zendo is all in `name~~` does not stop the
// quit.
#[tokio::test]
async fn a_quit_while_a_text_is_in_no_file_stays_once() {
    let root = repo("conflict-quit-apart", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    std_fs::write(backup(&root.join(A)), "# A older\n\nfirst\n").unwrap();
    outside_changes_first_line(&mut a, &root);
    key(&mut a, KeyCode::Esc);
    a.quit();
    assert!(!query::quit(&a), "zendo stays open");
    let said = flash(&a);
    assert!(
        said.contains("2026-11-20-a.md")
            && said.contains("waits for the choice of a version")
            && said.contains("quit again"),
        "{said}"
    );
    a.quit();
    assert!(query::quit(&a), "the second quit leaves");
    let _ = std_fs::remove_dir_all(&root);

    // FAIL-4: the warning stays after the time of a message, in the color of a warning, while the
    // text waits for the choice; the second quit still leaves.
    let root = repo("conflict-quit-warning", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    std_fs::write(backup(&root.join(A)), "# A older\n\nfirst\n").unwrap();
    outside_changes_first_line(&mut a, &root);
    key(&mut a, KeyCode::Esc);
    a.quit();
    let said = flash(&a);
    let mut at = clock::now();
    at.instant += Duration::from_secs(60);
    a.send_at(core_app::Msg::Tick, at);
    let mut term = Terminal::new(TestBackend::new(220, 40)).unwrap();
    term.draw(|f| a.draw_at(f, at)).unwrap();
    let buf = term.backend().buffer().clone();
    let bar = (0..buf.area.width)
        .map(|x| buf[(x, 39)].symbol().to_string())
        .collect::<String>();
    let start = bar
        .find("2026-11-20-a.md")
        .map(|i| bar[..i].chars().count() as u16);
    assert!(
        bar.contains(&said),
        "a minute after the quit, the warning stays: {bar}"
    );
    assert_eq!(
        start.map(|x| buf[(x, 39)].fg),
        Some(core_app::info::theme(&a).danger),
        "the color of a warning"
    );
    a.quit();
    assert!(query::quit(&a), "the second quit leaves");
    let _ = std_fs::remove_dir_all(&root);

    let root = repo("conflict-quit-edits", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    key(&mut a, KeyCode::Esc);
    a.quit();
    assert!(
        query::quit(&a),
        "the text of zendo is in name~~: the quit goes"
    );
    let _ = std_fs::remove_dir_all(&root);

    let root = repo("conflict-quit-typed", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    key(&mut a, KeyCode::Esc);
    a.editor(docs::Msg::editor_cursor(2, 5));
    typ(&mut a, " word");
    a.quit();
    assert!(
        !query::quit(&a),
        "the words typed after the question are in no file"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-18, WRITE-19 (S74-23, n10): a backup that was there and that differs from the file in
// another line than the text of zendo: `y` keeps it in the file whole, and the text of zendo goes
// into a new `name~~` with its question, with no merge.
#[tokio::test]
async fn the_choice_of_a_foreign_backup_keeps_the_text_of_zendo_apart() {
    let root = repo("conflict-foreign-merges", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    let path = root.join(A);
    std_fs::write(backup(&path), "# A theirs\n\nfirst older\n").unwrap();
    outside_changes_first_line(&mut a, &root);
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst older\n"));
    assert_eq!(read(&backup(&path)).as_deref(), Some("# A mine\n\nfirst\n"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-23, WRITE-3 (S74-23, n6): words typed and not saved on a recovered file stay at the choice
// of the backup: in the file or in a new `name~~`.
#[tokio::test]
async fn words_typed_on_a_recovered_file_stay_at_a_choice() {
    let root = repo(
        "conflict-recovery-typed",
        &[
            (A, "# A\n\nfir"),
            (&format!("{A}~~"), "# A\n\nfirst\nsecond\n"),
        ],
    );
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.tick();
    key(&mut a, KeyCode::Esc);
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(0, 3));
    typ(&mut a, " typed");
    a.perform_now(vec![core_app::Cmd::File(FileOp::Delete {
        path: root.join(A),
    })]);
    key(&mut a, KeyCode::Char('y'));
    let path = root.join(A);
    let kept = [read(&path), read(&backup(&path))]
        .into_iter()
        .flatten()
        .any(|text| text.contains("typed"));
    assert!(
        kept,
        "the typed words are in a file: {:?} {:?}",
        read(&path),
        read(&backup(&path))
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-3 (S74-23, n2): a save meets a change from outside and a `name~~` that was there: the
// text of zendo is in no file, and the editor marks it not saved.
#[tokio::test]
async fn a_save_that_meets_a_foreign_backup_marks_the_text_not_saved() {
    let root = repo("conflict-foreign-save", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    let path = root.join(A);
    std_fs::write(backup(&path), "# A older\n\nfirst\n").unwrap();
    std_fs::write(&path, "# A theirs\n\nfirst\n").unwrap();
    a.save();
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"));
    assert!(
        query::docs(&a).edit_dirty(),
        "the text of zendo is not saved"
    );
    let _ = std_fs::remove_dir_all(&root);
}

/// A file and a backup that differ in each of 12 paragraphs: 36 rows in the list of the changes.
fn twelve_changes(name: &str) -> (PathBuf, App) {
    let text = |who: &str| {
        format!(
            "# A\n\n{}",
            (0..12)
                .map(|n| format!("paragraph {n} {who}\n\n"))
                .collect::<String>()
        )
    };
    let root = repo(
        name,
        &[(A, &text("theirs")), (&format!("{A}~~"), &text("mine"))],
    );
    let mut a = app(&root);
    a.tick();
    (root, a)
}

/// The rows of the question on a screen of `w` x `h`, inside its border: from its title to its
/// answers.
fn question_rows(a: &mut App, w: u16, h: u16) -> Vec<String> {
    let rows = draw(a, w, h);
    let top = rows
        .iter()
        .position(|row| row.contains("two versions"))
        .expect("the question");
    let bottom = rows
        .iter()
        .position(|row| row.contains("keep the file"))
        .expect("the answers");
    let inner = |row: &String| row.split('│').nth(1).unwrap_or_default().trim().to_string();
    rows[top + 1..bottom].iter().map(inner).collect()
}

/// The rows of the list that show, and the counts of the rows of more above and below.
fn list_of(rows: &[String]) -> (Vec<String>, usize, usize) {
    let count = |mark: &str| {
        rows.iter()
            .find_map(|row| row.strip_prefix(mark)?.split(' ').next()?.parse().ok())
            .unwrap_or(0)
    };
    let shown = rows
        .iter()
        .filter(|row| row.starts_with("line ") || row.starts_with("− ") || row.starts_with("+ "))
        .cloned()
        .collect();
    (shown, count("↑ "), count("↓ "))
}

// WRITE-20 (S77-1, S77-2, S77-3, S77-8): the rows of more count each row that does not show; the
// page, top and bottom keys and the wheel move the list; one `up` at the end moves it.
#[tokio::test]
async fn the_list_of_the_changes_moves_by_pages_and_counts_the_rest() {
    let (root, mut a) = twelve_changes("conflict-pages");
    let (shown, above, below) = list_of(&question_rows(&mut a, 80, 24));
    assert_eq!((above, shown.len() + below), (0, 36), "{shown:?}");
    assert_eq!(shown[0], "line 3");
    key(&mut a, KeyCode::End);
    let (end, above, below) = list_of(&question_rows(&mut a, 80, 24));
    assert_eq!((above + end.len(), below), (36, 0), "{end:?}");
    assert_eq!(
        end.last().map(String::as_str),
        Some("+ paragraph 11 theirs")
    );
    key(&mut a, KeyCode::Up);
    let (up, above_up, _) = list_of(&question_rows(&mut a, 80, 24));
    assert_eq!(
        above_up,
        above - 1,
        "one up at the end moves the list: {up:?}"
    );
    // S77-9: a page up from the end ends right above the first row that showed.
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::PageUp);
    let (paged, paged_above, paged_below) = list_of(&question_rows(&mut a, 80, 24));
    assert_eq!(
        paged_above + paged.len(),
        above,
        "the page up ends at row {above} - 1: {paged:?}"
    );
    assert_eq!(paged_below, 36 - above, "{paged:?}");
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::PageDown);
    let (page, above, _) = list_of(&question_rows(&mut a, 80, 24));
    assert_eq!(
        above,
        shown.len(),
        "a page is the rows that showed: {page:?}"
    );
    use zendo::keys::{KeyModifiers, MouseEvent, MouseEventKind};
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::ScrollDown,
        column: 40,
        row: 12,
        modifiers: KeyModifiers::NONE,
    });
    let (_, wheeled, _) = list_of(&question_rows(&mut a, 80, 24));
    assert_eq!(wheeled, above + 1, "the wheel moves the list");
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-20 (S77-4, S77-8): a long row and a row of wide chars end in "…" inside the question.
#[tokio::test]
async fn a_long_row_of_the_list_is_cut() {
    let wide = "漢".repeat(40);
    let long = "word ".repeat(30);
    let root = repo(
        "conflict-cut",
        &[
            (A, "# A\n"),
            (&format!("{A}~~"), &format!("# A\n\n{wide}\n\n{long}\n")),
        ],
    );
    let mut a = app(&root);
    a.tick();
    let rows = question_rows(&mut a, 80, 24);
    let cut: Vec<&String> = rows.iter().filter(|row| row.starts_with("− ")).collect();
    assert_eq!(cut.len(), 2, "{rows:?}");
    // A cell of the screen is one char of a row: a wide char and the blank of its second cell.
    assert!(
        cut.iter()
            .all(|row| row.ends_with('…') && row.chars().count() <= 68),
        "{cut:?}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-20, OVERLAY-2 (S77-5, S77-8): on a small screen the words of the question keep their
// rows, the list gets the rows that are left, and the answers show.
#[tokio::test]
async fn the_words_of_the_question_stay_on_a_small_screen() {
    let (root, mut a) = twelve_changes("conflict-small-words");
    let shown = question_rows(&mut a, 80, 12).join(" ");
    assert!(
        shown.contains("Which version stays?") && shown.contains("12 changes of"),
        "{shown}"
    );
    let (list, _, below) = list_of(&question_rows(&mut a, 80, 12));
    assert!(
        !list.is_empty() && list.len() + below == 36,
        "{list:?} {below}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-7, FAIL-6 (S74-26): a keep that failed fails again at the save of the quit: zendo stays
// open, and the message still says that a second quit leaves without the text.
#[tokio::test]
async fn a_failed_keep_at_the_quit_keeps_the_words_of_the_quit() {
    use std::os::unix::fs::PermissionsExt;
    let root = repo("conflict-keep-fails-quit", &[(A, "# A\n\nfirst\n")]);
    let notes = root.join("docs/notes");
    let mut a = writes_first_line(&root);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o555)).unwrap();
    outside_changes_first_line(&mut a, &root);
    a.quit();
    let said = flash(&a);
    let stays = !query::quit(&a);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o755)).unwrap();
    assert!(stays, "zendo stays open");
    assert!(said.contains("quit again"), "{said}");
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-18 (S74-28, m22a): edits since the question that make the text of zendo the version that
// stays go onto nothing: `n` keeps the file and says no word of edits.
#[tokio::test]
async fn edits_that_make_the_version_that_stays_say_nothing() {
    let root = repo("conflict-n-same", &[(A, "# A\n\nfirst\n")]);
    let mut a = conflict(&root);
    let path = root.join(A);
    key(&mut a, KeyCode::Esc);
    // The user writes `theirs` over `mine` in the first line: the text is the version that stays.
    a.editor(docs::Msg::editor_cursor(0, 8));
    (0..4).for_each(|_| key(&mut a, KeyCode::Backspace));
    typ(&mut a, "theirs");
    assert_eq!(
        query::docs(&a).edit_text().trim_end(),
        "# A theirs\n\nfirst"
    );
    a.save();
    key(&mut a, KeyCode::Char('n'));
    assert_eq!(read(&path).as_deref(), Some("# A theirs\n\nfirst\n"));
    assert!(
        !flash(&a).contains("edits since the question"),
        "{}",
        flash(&a)
    );
    let _ = std_fs::remove_dir_all(&root);
}

/// A note A with " mine" written into its first line in write mode, and a save that fails: the
/// notes folder takes no file while it saves. The folder takes files again after it.
fn failed_save(root: &Path, leave: bool) -> App {
    use std::os::unix::fs::PermissionsExt;
    let notes = root.join("docs/notes");
    let mut a = writes_first_line(root);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o555)).unwrap();
    if leave {
        key(&mut a, KeyCode::Esc);
    } else {
        a.save();
    }
    let said = flash(&a);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o755)).unwrap();
    assert!(said.contains("not saved"), "{said}");
    assert_eq!(
        read(&root.join(A)).as_deref(),
        Some("# A\n\nfirst\n"),
        "the write failed"
    );
    a
}

// WRITE-3, WRITE-4: a write of a note in write mode that fails keeps the typed word in the editor,
// marked as not saved, and the status bar says so; the file keeps its text.
#[tokio::test]
async fn a_failed_write_keeps_the_text_as_not_saved() {
    let root = repo("failed-not-saved", &[(A, "# A\n\nfirst\n")]);
    let a = failed_save(&root, false);
    assert_eq!(
        query::docs(&a).edit_text(),
        "# A mine\n\nfirst",
        "the editor has the word"
    );
    assert!(query::docs(&a).edit_dirty(), "the word is not saved");
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-7, WRITE-3 (S76-15): a write that failed in read mode is written at the quit, on the file
// that the failed write did not change.
#[tokio::test]
async fn a_failed_write_is_written_at_the_quit() {
    let root = repo("failed-quit", &[(A, "# A\n\nfirst\n")]);
    let mut a = failed_save(&root, true);
    a.quit();
    assert_eq!(read(&root.join(A)).as_deref(), Some("# A mine\n\nfirst\n"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-3 (S76-15): in write mode, the save after a failed save writes the text.
#[tokio::test]
async fn the_save_after_a_failed_save_writes_the_text() {
    let root = repo("failed-save-again", &[(A, "# A\n\nfirst\n")]);
    let mut a = failed_save(&root, false);
    a.save();
    assert_eq!(read(&root.join(A)).as_deref(), Some("# A mine\n\nfirst\n"));
    assert_eq!(query::docs(&a).edit_text(), "# A mine\n\nfirst");
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-12, WRITE-7 (S76-14): a change from outside after a failed write: the quit writes the
// failed text merged with it; nothing of either version is lost.
#[tokio::test]
async fn a_change_from_outside_after_a_failed_write_merges_at_the_quit() {
    let root = repo("failed-outside", &[(A, "# A\n\nfirst\n")]);
    let mut a = failed_save(&root, true);
    std_fs::write(root.join(A), "# A\n\nfirst\ntheirs\n").unwrap();
    a.reload();
    // S76-20 (M2): the load keeps the failed text, which waits for its write, as the model's.
    assert_eq!(
        query::docs(&a).body_of(&root.join(A)),
        Some("# A mine\n\nfirst\n")
    );
    a.quit();
    let (file, kept) = (
        read(&root.join(A)).unwrap_or_default(),
        read(&backup(&root.join(A))).unwrap_or_default(),
    );
    assert!(
        file.contains("theirs"),
        "the version from outside stays: {file:?}"
    );
    assert!(
        file.contains("# A mine") || kept.contains("# A mine"),
        "the failed text stays: {file:?} {kept:?}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-7 (S76-16, Q3): a document deleted after its write failed is not written again at the
// quit, also when a file of its name comes back from outside.
#[tokio::test]
async fn a_deleted_document_is_not_written_at_the_quit() {
    let root = repo("failed-deleted", &[(A, "# A\n\nfirst\n")]);
    let mut a = failed_save(&root, true);
    let path = root.join(A);
    a.perform_now(vec![core_app::Cmd::File(FileOp::Delete {
        path: path.clone(),
    })]);
    assert!(!path.exists(), "the delete");
    a.quit();
    assert!(!path.exists(), "the deleted document comes back");
    std_fs::write(&path, "# A other\n").unwrap();
    a.reload();
    a.quit();
    assert_eq!(
        read(&path).as_deref(),
        Some("# A other\n"),
        "the file from outside stays"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-7, FILES-13 (S76-16, Q4): a document renamed after its write failed gets the text at the
// quit under its new name.
#[tokio::test]
async fn a_renamed_document_gets_its_failed_text_at_the_quit() {
    let root = repo("failed-renamed", &[(A, "# A\n\nfirst\n")]);
    let mut a = failed_save(&root, true);
    let (path, target) = (root.join(A), root.join("docs/notes/2026-11-20-b.md"));
    a.perform_now(vec![core_app::Cmd::File(FileOp::Move {
        old: path.clone(),
        target: target.clone(),
        done: Some("renamed"),
    })]);
    a.quit();
    assert_eq!(read(&target).as_deref(), Some("# A mine\n\nfirst\n"));
    assert!(!path.exists());
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-7 (S76-17): another program deletes a document after its write failed: the quit writes
// the text to its path again, as a write that runs would, and says so.
#[tokio::test]
async fn a_document_deleted_outside_after_a_failed_write_is_written_again_and_told() {
    let root = repo("failed-deleted-outside", &[(A, "# A\n\nfirst\n")]);
    let mut a = failed_save(&root, true);
    let path = root.join(A);
    std_fs::remove_file(&path).unwrap();
    a.reload();
    a.quit();
    assert_eq!(
        read(&path).as_deref(),
        Some("# A mine\n\nfirst\n"),
        "the text goes to its path again"
    );
    // S76-22: the words go to the terminal after the exit, which clears the screen.
    let said = query::exit_words(&a).unwrap_or_default().to_string();
    assert!(
        said.contains("written again")
            && said.contains("2026-11-20-a.md")
            && said.contains("deleted outside"),
        "{said}"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-7 (S76-22): a file that the load cannot read after a failed write is no file that another
// program deleted: the quit writes the text, and says nothing of a delete.
#[tokio::test]
async fn an_unreadable_file_after_a_failed_write_is_not_deleted() {
    use std::os::unix::fs::PermissionsExt;
    let root = repo("failed-unreadable", &[(A, "# A\n\nfirst\n")]);
    let mut a = failed_save(&root, true);
    let path = root.join(A);
    std_fs::set_permissions(&path, Permissions::from_mode(0o000)).unwrap();
    a.reload();
    std_fs::set_permissions(&path, Permissions::from_mode(0o644)).unwrap();
    a.quit();
    assert_eq!(read(&path).as_deref(), Some("# A mine\n\nfirst\n"));
    assert_eq!(query::exit_words(&a), None);
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-7, FAIL-6 (S76-24): the write of a file deleted outside fails again at the quit, and the
// second quit leaves: no words say that it was written again.
#[tokio::test]
async fn a_deleted_file_whose_write_fails_again_is_not_written_again() {
    use std::os::unix::fs::PermissionsExt;
    let root = repo("failed-deleted-again", &[(A, "# A\n\nfirst\n")]);
    let notes = root.join("docs/notes");
    let mut a = failed_save(&root, true);
    std_fs::remove_file(root.join(A)).unwrap();
    a.reload();
    std_fs::set_permissions(&notes, Permissions::from_mode(0o555)).unwrap();
    a.quit();
    let stays = !query::quit(&a);
    a.quit();
    let leaves = query::quit(&a);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o755)).unwrap();
    assert!(
        stays && leaves,
        "the first quit stays for the failed write, the second leaves"
    );
    assert_eq!(query::exit_words(&a), None);
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-4 (S76-50): while a write of a note runs or waits, the status bar shows it, also with no
// quit, once it has run a moment: a write that ends at once covers nothing. When the write ends,
// it shows no more. The test holds the command of the write, then lets it go.
#[tokio::test]
async fn a_write_that_runs_shows_in_the_status_bar() {
    let root = repo("write-shows", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    let save = KeyEvent::new(KeyCode::Esc, keys::KeyModifiers::NONE);
    let commands = a.commands_of(core_app::Msg::Key(save), a.now());
    assert!(
        commands.iter().any(|c| matches!(
            c,
            core_app::Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { .. }))
        )),
        "the save asks for the write: {commands:?}"
    );
    let bar = |a: &mut App| status_bar(&draw(a, 120, 30));
    assert!(
        !bar(&mut a).contains("saving…"),
        "a write that has just started covers nothing: {}",
        bar(&mut a)
    );
    a.pass(SAVING_AFTER);
    assert!(
        bar(&mut a).contains("saving…"),
        "the write waits: {}",
        bar(&mut a)
    );
    a.perform_now(commands);
    assert!(
        !bar(&mut a).contains("saving…"),
        "the write ended: {}",
        bar(&mut a)
    );
    assert_eq!(read(&root.join(A)).as_deref(), Some("# A mine\n\nfirst\n"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-4 (S76-50): a save whose write ends at once never shows "saving…": the status bar keeps
// what it says.
#[tokio::test]
async fn a_fast_write_does_not_cover_the_status_bar() {
    let root = repo("write-fast", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    key(&mut a, KeyCode::Esc);
    a.pass(SAVING_AFTER);
    assert!(!status_bar(&draw(&mut a, 120, 30)).contains("saving…"));
    assert_eq!(read(&root.join(A)).as_deref(), Some("# A mine\n\nfirst\n"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-7 (S76-9), seam 7 step 1: the quit saves the text of write mode first, and zendo leaves
// once no text is in no file.
#[tokio::test]
async fn the_quit_in_write_mode_writes_the_typed_text_and_leaves() {
    let root = repo("quit-write-mode", &[(A, "# A\n\nfirst\n")]);
    let mut a = writes_first_line(&root);
    a.quit();
    assert!(query::quit(&a), "zendo leaves");
    assert_eq!(read(&root.join(A)).as_deref(), Some("# A mine\n\nfirst\n"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-7, FAIL-6 (S74-26), seam 7: a keep that fails before any quit keeps no words of the quit:
// only a text that stopped a quit keeps them.
#[tokio::test]
async fn a_failed_keep_before_a_quit_says_no_words_of_the_quit() {
    use std::os::unix::fs::PermissionsExt;
    let root = repo("conflict-keep-fails-no-quit", &[(A, "# A\n\nfirst\n")]);
    let notes = root.join("docs/notes");
    let mut a = writes_first_line(&root);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o555)).unwrap();
    outside_changes_first_line(&mut a, &root);
    let said = flash(&a);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o755)).unwrap();
    assert!(said.contains("only in the editor"), "{said}");
    assert!(!said.contains("quit again"), "{said}");
    assert!(!query::quit(&a), "no quit was asked");
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-3, NOTE-53: a write that failed after the leave of write mode is no save: write mode again
// and its leave with no edit write the text.
#[tokio::test]
async fn a_failed_write_is_written_at_the_next_leave_with_no_edit() {
    let root = repo("failed-leave-again", &[(A, "# A\n\nfirst\n")]);
    let mut a = failed_save(&root, true);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write, "write mode");
    key(&mut a, KeyCode::Esc);
    a.tick();
    assert_eq!(read(&root.join(A)).as_deref(), Some("# A mine\n\nfirst\n"));
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-3, WRITE-18, NOTE-53 (S74-1): a keep of `name~~` that fails after the leave of write mode
// is no save: write mode again and its leave with no edit keep the text of zendo.
#[tokio::test]
async fn a_failed_keep_after_the_leave_is_kept_at_the_next_leave_with_no_edit() {
    use std::os::unix::fs::PermissionsExt;
    let root = repo("conflict-keep-fails-leave", &[(A, "# A\n\nfirst\n")]);
    let notes = root.join("docs/notes");
    let path = root.join(A);
    let mut a = writes_first_line(&root);
    std_fs::write(&path, "# A theirs\n\nfirst\n").unwrap();
    std_fs::set_permissions(&notes, Permissions::from_mode(0o555)).unwrap();
    key(&mut a, KeyCode::Esc);
    a.tick();
    let said = flash(&a);
    std_fs::set_permissions(&notes, Permissions::from_mode(0o755)).unwrap();
    assert!(said.contains("only in the editor"), "{said}");
    assert!(!backup(&path).exists(), "the keep failed");
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write, "write mode");
    key(&mut a, KeyCode::Esc);
    a.tick();
    assert_eq!(read(&backup(&path)).as_deref(), Some("# A mine\n\nfirst\n"));
    let _ = std_fs::remove_dir_all(&root);
}
