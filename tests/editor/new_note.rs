//! A new note and the files that are on the disk already (NOTE-35): the model knows only the
//! notes that it loaded, so the runtime gives a new note a free file name.

use crate::common;

use common::{app, draw, key, repo, typ};
use ratatui::crossterm::event::KeyCode;
use zendo::core::app::{Focus, Mode};

const A: &str = "docs/notes/2026-11-20-a.md";

fn today() -> String {
    zendo::runtime::clock::now()
        .today()
        .format("%Y-%m-%d")
        .to_string()
}

// NOTE-35, WRITE-10: a new note whose name a file on the disk has, which the model does not
// list: the file stays as it was, and the note gets the next free name.
#[tokio::test]
async fn a_new_note_does_not_go_into_a_file_that_is_there() {
    let root = repo("new-note-name", &[(A, "# A\n\nfirst\n")]);
    let mut a = app(&root);
    let theirs = root.join(format!("docs/notes/{}-plan.md", today()));
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, true));
    assert_eq!(a.docs.writer().mode(), Mode::Write);
    a.focus_on(Focus::Note);
    typ(&mut a, "# Plan");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "mine");
    // Another program made a note a moment ago: no look at the disk told the model yet.
    std::fs::write(&theirs, "# Plan\n\nthe plan of the other program\n").unwrap();
    a.save();
    assert_eq!(
        std::fs::read_to_string(&theirs).unwrap(),
        "# Plan\n\nthe plan of the other program\n",
        "the file of the other program is as it was"
    );
    let mine = root.join(format!("docs/notes/{}-plan-2.md", today()));
    assert!(
        std::fs::read_to_string(&mine).is_ok_and(|text| text.contains("mine")),
        "the new note has the next free name"
    );
    assert_eq!(
        (a.docs.writer().path(), a.docs.library_view().current),
        (Some(&mine), Some(&mine)),
        "the editor and the open document follow the file"
    );
    // The next save goes to the same file, with no merge.
    typ(&mut a, " and more");
    a.save();
    assert!(
        std::fs::read_to_string(&mine)
            .unwrap()
            .contains("mine and more")
    );
    assert_eq!(
        std::fs::read_to_string(&theirs).unwrap(),
        "# Plan\n\nthe plan of the other program\n"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// NOTE-35, FILES-49: in a session with a worktree, a new note with the name of a note that the
// worktree has already. The model lists only the notes of the main checkout.
#[tokio::test]
async fn a_new_note_in_a_worktree_does_not_go_into_a_note_of_the_worktree() {
    let theirs = format!(".worktrees/1/docs/notes/{}-plan.md", today());
    let root = repo(
        "new-note-worktree",
        &[
            (A, "# A\n\nfirst\n"),
            (".worktrees/1/.git", "gitdir: ../../.git\n"),
            (&theirs, "# Plan\n\nthe plan of this morning\n"),
        ],
    );
    let mut a = app(&root);
    a.switch_session(1);
    a.look();
    assert!(
        a.docs.worktree_of(1).is_some(),
        "session 1 has its worktree"
    );
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, true));
    a.focus_on(Focus::Note);
    typ(&mut a, "Plan");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "mine");
    a.save();
    a.tick();
    assert_eq!(
        std::fs::read_to_string(root.join(&theirs)).unwrap(),
        "# Plan\n\nthe plan of this morning\n",
        "the note of this morning is as it was"
    );
    let _ = std::fs::remove_dir_all(&root);
}

fn new_note(a: &mut zendo::runtime::Driver, title: &str, text: &str) {
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, true));
    a.focus_on(Focus::Note);
    typ(a, title);
    key(a, KeyCode::Enter);
    typ(a, text);
}

// NOTE-35: a note of an earlier run has an undo history and a place in the recent files, and the
// model does not list it (it is a note of a worktree). A new note with its name gets the next
// name, and what the first note had stays with the first note.
#[tokio::test]
async fn the_note_that_is_there_keeps_its_undo_history_and_its_recent_place() {
    let wt_a = format!(".worktrees/1/{A}");
    let root = repo(
        "new-note-keeps",
        &[
            (A, "# A\n\nfirst\n"),
            (".worktrees/1/.git", "gitdir: ../../.git\n"),
            (&wt_a, "# A\n\nof the worktree\n"),
        ],
    );
    let plan = format!(".worktrees/1/docs/notes/{}-plan.md", today());
    {
        let mut a = app(&root);
        a.switch_session(1);
        a.look();
        new_note(&mut a, "Plan", "of this morning");
        a.save();
        typ(&mut a, " and more");
        a.step(zendo::core::app::files::finish_write);
        a.tick();
        draw(&mut a, 120, 30);
        assert!(
            a.docs.logs().get(&plan).is_some(),
            "the note of this morning has its undo history"
        );
        // The user goes on with another document, and quits.
        a.open_file(root.join(A));
        a.tick();
        draw(&mut a, 120, 30);
        a.tick();
        a.quit();
        assert!(a.settle_quit());
    }
    let before = std::fs::read_to_string(root.join(&plan)).unwrap();
    let mut a = app(&root);
    for _ in 0..2 {
        a.look();
        a.tick();
    }
    assert!(
        a.docs.logs().get(&plan).is_some() && a.state.recent.iter().any(|r| r.path == plan),
        "the second run knows the note of this morning"
    );
    new_note(&mut a, "Plan", "of the afternoon");
    a.save();
    a.tick();
    let second = format!(".worktrees/1/docs/notes/{}-plan-2.md", today());
    assert_eq!(
        std::fs::read_to_string(root.join(&plan)).unwrap(),
        before,
        "the note of this morning is as it was"
    );
    assert_eq!(a.docs.writer().path(), Some(&root.join(&second)));
    assert!(
        a.docs.logs().get(&plan).is_some(),
        "the note of this morning keeps its undo history"
    );
    assert!(
        a.state.recent.iter().any(|r| r.path == plan),
        "the note of this morning keeps its place in the recent files"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// NOTE-7, NOTE-35: a note that the user deleted in zendo leaves no history that holds its
// name: a new note with its title takes the name, which is free.
#[tokio::test]
async fn a_new_note_after_a_delete_takes_the_name_that_is_free() {
    let root = repo("new-note-delete", &[(A, "# A\n\nfirst\n")]);
    let mut a = app(&root);
    let mut names = Vec::new();
    for round in 0..3 {
        new_note(&mut a, "# Plan", "mine");
        a.step(zendo::core::app::files::finish_write);
        a.tick();
        let path = a.docs.library_view().current.cloned().unwrap();
        names.push(path.file_name().unwrap().to_string_lossy().into_owned());
        assert!(path.exists(), "round {round}: {path:?}");
        let rel = path.strip_prefix(&root).unwrap().to_path_buf();
        a.files(zendo::core::library::Msg::FileAct {
            rel: Some(rel),
            what: 'd',
            works: false,
            at: String::new(),
        });
        key(&mut a, KeyCode::Char('y'));
        a.tick();
        assert!(!path.exists(), "the note is deleted");
        a.look();
        a.tick();
    }
    let plan = format!("{}-plan.md", today());
    assert_eq!(
        names,
        [plan.clone(), plan.clone(), plan],
        "each new note has the free name"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// WRITE-33, FAIL-6, FAIL-5 (S71-21): a file that is not UTF-8 text opens with no text and says
// why; `i` says it again and starts no new note over it, and its bytes stay.
#[tokio::test]
async fn a_file_that_is_not_utf8_says_why_and_takes_no_new_note() {
    let root = repo("new-note-latin1", &[(A, "# A\n\nfirst\n")]);
    let latin = root.join("docs/notes/latin.md");
    std::fs::write(&latin, b"caf\xE9\n").unwrap();
    let mut a = app(&root);
    a.open_file(latin.clone());
    a.tick();
    a.focus_on(Focus::Note);
    let flash = |a: &zendo::runtime::Driver| a.status.view().said.unwrap_or_default();
    assert!(
        flash(&a).contains("latin.md: the file is not UTF-8 text"),
        "{}",
        flash(&a)
    );
    assert_eq!(a.docs.library_view().current, Some(&latin));
    key(&mut a, KeyCode::Char('i'));
    assert_ne!(
        a.docs.writer().mode(),
        Mode::Write,
        "no new note over the file"
    );
    assert!(flash(&a).contains("not UTF-8"), "{}", flash(&a));
    assert_eq!(std::fs::read(&latin).unwrap(), b"caf\xE9\n");
    let _ = std::fs::remove_dir_all(&root);
}

const B: &str = "docs/notes/2026-11-19-b.md";

/// The app on the notes A and B with A open; a second zendo holds the lock of A, with `A~~` beside
/// it, while `during` runs.
fn busy_a(
    root: &std::path::Path,
    during: impl FnOnce(&mut zendo::runtime::Driver),
) -> zendo::runtime::Driver {
    let mut a = app(root);
    a.open_file(root.join(A));
    a.tick();
    let held = zendo::atomic::lock(&root.join(".zendo/locks"), &root.join(A)).unwrap();
    let backup = root.join(format!("{A}~~"));
    std::fs::write(&backup, "# A\n\nfirst\n").unwrap();
    during(&mut a);
    std::fs::remove_file(&backup).unwrap();
    drop(held);
    a
}

// FAIL-3, WRITE-17 (S71-23): a load while a second zendo writes the open note keeps the note that
// zendo knows: the open note stays in read mode, and a save in write mode is built on its text,
// with no merge that doubles it.
#[tokio::test]
async fn a_load_during_a_write_of_another_zendo_keeps_the_open_note() {
    let root = repo("new-note-busy-read", &[(A, "# A\n\nfirst\n"), (B, "# B\n")]);
    let a = busy_a(&root, |a| a.reload());
    assert_eq!(
        a.docs.library_view().current,
        Some(&root.join(A)),
        "the open note stays"
    );
    let _ = std::fs::remove_dir_all(&root);

    let root = repo(
        "new-note-busy-write",
        &[(A, "# A\n\nfirst\n"), (B, "# B\n")],
    );
    let mut a = busy_a(&root, |a| {
        a.focus_on(Focus::Note);
        key(a, KeyCode::Char('i'));
        a.editor(zendo::core::editor::Msg::Cursor { row: 0, col: 0 });
        typ(a, "XYZ");
        a.reload();
    });
    a.save();
    assert_eq!(
        std::fs::read_to_string(root.join(A)).unwrap(),
        "XYZ# A\n\nfirst\n"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// The line of the status bar.
fn said(a: &zendo::runtime::Driver) -> String {
    a.status.view().said.unwrap_or_default()
}

// WRITE-33, FAIL-4, FAIL-6 (S71-24): a refused open ends: the pane says why while it shows; the
// open of the file again reads it, and a load that brings its text ends the reason too, so `i`
// writes it.
#[tokio::test]
async fn a_refused_open_ends_when_the_file_reads() {
    let root = repo("new-note-refused-ends", &[(A, "# A\n\nfirst\n")]);
    let latin = root.join("docs/notes/latin.md");
    std::fs::write(&latin, b"caf\xE9\n").unwrap();
    let mut a = app(&root);
    a.open_file(latin.clone());
    a.tick();
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(
        screen.contains("not UTF-8") && !screen.contains("No notes yet"),
        "{screen}"
    );
    std::fs::write(&latin, "café\n").unwrap();
    a.open_file(latin.clone());
    a.tick();
    assert!(
        a.docs.library_view().refused.is_none(),
        "the open again read the file"
    );
    let other = root.join("docs/notes/other.md");
    std::fs::write(&other, b"caf\xE9\n").unwrap();
    a.open_file(other.clone());
    a.tick();
    assert!(a.docs.library_view().refused.is_some());
    std::fs::write(&other, "café\n").unwrap();
    a.reload();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(
        a.docs.writer().mode(),
        Mode::Write,
        "a load with the text of the file ends the reason: {}",
        said(&a)
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FAIL-4 (S71-26, f9): the reason of a refused file goes with an open of another file: after the
// file is fixed, its open shows its text and `i` writes it.
#[tokio::test]
async fn an_open_of_a_fixed_file_has_no_old_reason() {
    let root = repo("new-note-refused-fixed", &[(A, "# A\n\nfirst\n")]);
    let latin = root.join("docs/notes/latin.md");
    std::fs::write(&latin, b"caf\xE9\n").unwrap();
    let mut a = app(&root);
    a.open_file(latin.clone());
    a.tick();
    a.open_file(root.join(A));
    a.tick();
    std::fs::write(&latin, "café\n").unwrap();
    a.open_file(latin.clone());
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer().mode(), Mode::Write, "{}", said(&a));
    let _ = std::fs::remove_dir_all(&root);
}

// FAIL-6 (S71-24): the message of a busy open names the file once.
#[tokio::test]
async fn a_busy_open_names_its_file_once() {
    let root = repo(
        "new-note-busy-open",
        &[(A, "# A\n\nfirst\n"), ("docs/plan.md", "# Plan\n")],
    );
    let mut a = app(&root);
    let held = zendo::atomic::lock(&root.join(".zendo/locks"), &root.join("docs/plan.md")).unwrap();
    std::fs::write(root.join("docs/plan.md~~"), "# Plan\n").unwrap();
    a.open_file(root.join("docs/plan.md"));
    let name = "plan.md";
    assert_eq!(said(&a).matches(name).count(), 1, "{}", said(&a));
    drop(held);
    let _ = std::fs::remove_dir_all(&root);
}

// FAIL-4 (S71-26, f9): the reason of a refused file goes with an open of another file: when the
// file is gone and opens again, `i` starts its note.
#[tokio::test]
async fn an_open_of_a_refused_file_that_went_has_no_old_reason() {
    let root = repo("new-note-refused-gone", &[(A, "# A\n\nfirst\n")]);
    let latin = root.join("docs/notes/latin.md");
    std::fs::write(&latin, b"caf\xE9\n").unwrap();
    let mut a = app(&root);
    a.open_file(latin.clone());
    a.tick();
    a.open_file(root.join(A));
    a.tick();
    std::fs::remove_file(&latin).unwrap();
    a.open_file(latin.clone());
    a.tick();
    assert!(a.docs.library_view().refused.is_none());
    let _ = std::fs::remove_dir_all(&root);
}

// FAIL-4, WRITE-17 (S71-27): a note whose read was busy is read again when the write of the second
// zendo ends: the look of the disk sees its backup go.
#[tokio::test]
async fn a_busy_note_is_read_again_after_the_write() {
    let root = repo(
        "new-note-busy-again",
        &[(A, "# A\n\nfirst\n"), (B, "# B\n")],
    );
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.tick();
    let held = zendo::atomic::lock(&root.join(".zendo/locks"), &root.join(A)).unwrap();
    let backup = root.join(format!("{A}~~"));
    std::fs::write(&backup, "# A\n\nfirst\n").unwrap();
    std::fs::write(root.join(A), "# A\n\nsecond\n").unwrap();
    a.look();
    assert_eq!(
        a.docs.body_of(&root.join(A)),
        Some("# A\n\nfirst\n"),
        "the busy read keeps the text"
    );
    std::fs::remove_file(&backup).unwrap();
    drop(held);
    a.look();
    assert_eq!(
        a.docs.body_of(&root.join(A)),
        Some("# A\n\nsecond\n"),
        "read again after the write"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FAIL-4, WRITE-17 (S71-30): the open document outside the notes folder whose read was busy is read
// again when the write of the second zendo ends, with looks only: the look counts its backup.
#[tokio::test]
async fn a_busy_open_file_outside_the_notes_is_read_again_after_the_write() {
    let root = repo(
        "new-note-busy-open-again",
        &[(A, "# A\n\nfirst\n"), ("docs/plan.md", "# Plan\n\nfirst\n")],
    );
    let plan = root.join("docs/plan.md");
    let mut a = app(&root);
    a.open_file(plan.clone());
    a.tick();
    let held = zendo::atomic::lock(&root.join(".zendo/locks"), &plan).unwrap();
    std::fs::write(root.join("docs/plan.md~~"), "# Plan\n\nfirst\n").unwrap();
    std::fs::write(&plan, "# Plan\n\nsecond\n").unwrap();
    a.look();
    assert_eq!(
        a.docs.body_of(&plan),
        Some("# Plan\n\nfirst\n"),
        "the busy read keeps the text"
    );
    // While the write runs, a look sees the backup of the open file: no load again (W72-4 for a
    // file whose backup the look does not count).
    let look = zendo::core::app::sub::subscriptions(&a)
        .into_iter()
        .find_map(|sub| {
            if let zendo::core::app::Sub::Disk(look) = sub {
                Some(look)
            } else {
                None
            }
        })
        .unwrap();
    let asked = a.commands_of(
        zendo::core::app::Msg::Docs(zendo::core::docs::News::Library(
            zendo::core::library::News::Seen(Box::new(zendo::runtime::disk_look::look(&look))),
        )),
        zendo::runtime::clock::now(),
    );
    assert!(
        !asked.iter().any(|c| matches!(
            c,
            zendo::core::app::Cmd::Docs(zendo::core::docs::Cmd::Library(
                zendo::core::library::Cmd::LoadNotes { .. }
            ))
        )),
        "{asked:?}"
    );
    std::fs::remove_file(root.join("docs/plan.md~~")).unwrap();
    drop(held);
    a.look();
    assert_eq!(
        a.docs.body_of(&plan),
        Some("# Plan\n\nsecond\n"),
        "read again after the write"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FAIL-3, WRITE-17 (S71-29): a file outside the notes folder whose read is busy during a load keeps
// its text: a save in write mode is built on it, with no merge that doubles it.
#[tokio::test]
async fn a_busy_file_outside_the_notes_keeps_its_text() {
    let root = repo(
        "new-note-busy-outside",
        &[(A, "# A\n\nfirst\n"), ("docs/plan.md", "# Plan\n\nfirst\n")],
    );
    let plan = root.join("docs/plan.md");
    let mut a = app(&root);
    a.open_file(plan.clone());
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    a.editor(zendo::core::editor::Msg::Cursor { row: 0, col: 0 });
    typ(&mut a, "XYZ");
    let held = zendo::atomic::lock(&root.join(".zendo/locks"), &plan).unwrap();
    std::fs::write(root.join("docs/plan.md~~"), "# Plan\n\nfirst\n").unwrap();
    a.reload();
    std::fs::remove_file(root.join("docs/plan.md~~")).unwrap();
    drop(held);
    a.save();
    assert_eq!(
        std::fs::read_to_string(&plan).unwrap(),
        "XYZ# Plan\n\nfirst\n"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// FAIL-6 (S71-28): the message of a refused open names the file also when its name is a word of
// the reason.
#[tokio::test]
async fn a_refused_file_is_named_whatever_its_name() {
    let root = repo("new-note-refused-name", &[(A, "# A\n\nfirst\n")]);
    std::fs::write(root.join("docs/text"), b"\x7fELF\xff\xfe").unwrap();
    let mut a = app(&root);
    a.open_file(root.join("docs/text"));
    a.tick();
    assert!(
        said(&a).starts_with("text: the file is not UTF-8 text"),
        "{}",
        said(&a)
    );
    let _ = std::fs::remove_dir_all(&root);
}

// NOTE-35, WRITE-7 (S76-18): the first write of a new note fails; a file of its name comes from
// outside before the quit: the write of the quit gives the note the next free name, as the
// first write would, and leaves the other file as it is.
#[tokio::test]
async fn a_new_note_written_again_takes_a_free_name() {
    use std::os::unix::fs::PermissionsExt;
    let root = repo("new-note-again", &[(A, "# A\n\nfirst\n")]);
    let notes = root.join("docs/notes");
    let mut a = app(&root);
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, true));
    a.focus_on(Focus::Note);
    typ(&mut a, "# Fresh");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "mine");
    std::fs::set_permissions(&notes, std::fs::Permissions::from_mode(0o555)).unwrap();
    a.save();
    std::fs::set_permissions(&notes, std::fs::Permissions::from_mode(0o755)).unwrap();
    let theirs = notes.join(format!("{}-fresh.md", today()));
    assert!(!theirs.exists(), "the first write failed");
    a.reload();
    std::fs::write(&theirs, "# Other\n").unwrap();
    a.quit();
    assert_eq!(
        std::fs::read_to_string(&theirs).unwrap(),
        "# Other\n",
        "the other file is as it was"
    );
    let mine = notes.join(format!("{}-fresh-2.md", today()));
    assert!(
        std::fs::read_to_string(&mine).is_ok_and(|text| text.contains("mine")),
        "the note has the next free name"
    );
    assert!(
        !notes.join(format!("{}-fresh.md~~", today())).exists(),
        "no backup"
    );
    assert_eq!(
        zendo::core::app::conflict::exit_words(&a),
        None,
        "S76-22: a new note had no file that another program deleted"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// The texts of the notes of `root`, by the name of their file.
fn notes(root: &std::path::Path) -> std::collections::BTreeMap<String, String> {
    let dir = root.join("docs/notes");
    std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read_to_string(e.path()).unwrap(),
            )
        })
        .collect()
}

// NOTE-35, WRITE-10, FLOAT-20 (S76-27): the core asked for the move of a note, and before the
// answer a new note gets the old name of that note and is saved: the moved note keeps its text,
// and the new note goes into a file of its own; nothing is lost.
#[tokio::test]
async fn a_new_note_at_the_name_of_a_waiting_move_loses_nothing() {
    let name = format!("docs/notes/{}-plan.md", today());
    let root = repo("new-note-moving", &[(&name, "# Plan\n\nthe first plan\n")]);
    let mut a = app(&root);
    let moved = root.join(format!("docs/notes/{}-the-first-plan.md", today()));
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, true));
    a.focus_on(Focus::Note);
    typ(&mut a, "# Plan");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "mine");
    // The move waits while the new note is saved; the runtime does the move first, then the
    // write, in the order of its lane.
    a.move_asked(&root.join(&name), &moved);
    a.save();
    let texts = notes(&root);
    assert_eq!(
        std::fs::read_to_string(&moved).ok().as_deref(),
        Some("# Plan\n\nthe first plan\n"),
        "the moved note keeps its text: {texts:?}"
    );
    let mine: Vec<&String> = texts
        .iter()
        .filter(|(_, text)| text.contains("mine"))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        mine.len(),
        1,
        "the new note is in a file of its own: {texts:?}"
    );
    assert_ne!(root.join("docs/notes").join(mine[0]), moved);
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-13, NOTE-35 (S76-35): two moves of a note in one step, and the first is refused, as another
// program made a file under the second name after the last load: that file is not moved, and the
// note keeps its file.
#[tokio::test]
async fn a_refused_move_takes_its_second_move_back_with_it() {
    let root = repo("moves-refused", &[("docs/notes/a.md", "# A\n")]);
    let mut a = app(&root);
    let folder = root.join("docs/notes");
    std::fs::write(folder.join("b.md"), "# Foreign\n").unwrap();
    a.move_asked(&folder.join("a.md"), &folder.join("b.md"));
    a.move_asked(&folder.join("b.md"), &folder.join("c.md"));
    a.reload();
    let texts = notes(&root);
    assert_eq!(
        texts.get("a.md").map(String::as_str),
        Some("# A\n"),
        "{texts:?}"
    );
    assert_eq!(
        texts.get("b.md").map(String::as_str),
        Some("# Foreign\n"),
        "the file of the other program stays: {texts:?}"
    );
    assert!(!texts.contains_key("c.md"), "{texts:?}");
    let _ = std::fs::remove_dir_all(&root);
}
