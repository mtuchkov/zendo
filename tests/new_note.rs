//! A new note and the files that are on the disk already (NOTE-35): the model knows only the
//! notes that it loaded, so the runtime gives a new note a free file name.

mod common;

use common::*;
use ratatui::crossterm::event::KeyCode;
use zendo::core::app::{Focus, Mode};

const A: &str = "docs/notes/2026-11-20-a.md";

fn today() -> String {
    zendo::runtime::clock::now().today().format("%Y-%m-%d").to_string()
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
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "# Plan\n\nthe plan of the other program\n", "the file of the other program is as it was");
    let mine = root.join(format!("docs/notes/{}-plan-2.md", today()));
    assert!(std::fs::read_to_string(&mine).is_ok_and(|text| text.contains("mine")), "the new note has the next free name");
    assert_eq!((a.docs.writer().path(), a.docs.files().current()), (Some(&mine), Some(&mine)), "the editor and the open document follow the file");
    // The next save goes to the same file, with no merge.
    typ(&mut a, " and more");
    a.save();
    assert!(std::fs::read_to_string(&mine).unwrap().contains("mine and more"));
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "# Plan\n\nthe plan of the other program\n");
    let _ = std::fs::remove_dir_all(&root);
}

// NOTE-35, FILES-49: in a session with a worktree, a new note with the name of a note that the
// worktree has already. The model lists only the notes of the main checkout.
#[tokio::test]
async fn a_new_note_in_a_worktree_does_not_go_into_a_note_of_the_worktree() {
    let theirs = format!(".worktrees/1/docs/notes/{}-plan.md", today());
    let root = repo("new-note-worktree", &[(A, "# A\n\nfirst\n"), (".worktrees/1/.git", "gitdir: ../../.git\n"), (&theirs, "# Plan\n\nthe plan of this morning\n")]);
    let mut a = app(&root);
    a.switch_session(1);
    a.look();
    assert!(a.docs.files().worktree_of(1).is_some(), "session 1 has its worktree");
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, true));
    a.focus_on(Focus::Note);
    typ(&mut a, "Plan");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "mine");
    a.save();
    a.tick();
    assert_eq!(std::fs::read_to_string(root.join(&theirs)).unwrap(), "# Plan\n\nthe plan of this morning\n", "the note of this morning is as it was");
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
    let root = repo("new-note-keeps", &[(A, "# A\n\nfirst\n"), (".worktrees/1/.git", "gitdir: ../../.git\n"), (&wt_a, "# A\n\nof the worktree\n")]);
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
        assert!(a.docs.logs().get(&plan).is_some(), "the note of this morning has its undo history");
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
    assert!(a.docs.logs().get(&plan).is_some() && a.state.recent.iter().any(|r| r.path == plan), "the second run knows the note of this morning");
    new_note(&mut a, "Plan", "of the afternoon");
    a.save();
    a.tick();
    let second = format!(".worktrees/1/docs/notes/{}-plan-2.md", today());
    assert_eq!(std::fs::read_to_string(root.join(&plan)).unwrap(), before, "the note of this morning is as it was");
    assert_eq!(a.docs.writer().path(), Some(&root.join(&second)));
    assert!(a.docs.logs().get(&plan).is_some(), "the note of this morning keeps its undo history");
    assert!(a.state.recent.iter().any(|r| r.path == plan), "the note of this morning keeps its place in the recent files");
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
        let path = a.docs.files().current().cloned().unwrap();
        names.push(path.file_name().unwrap().to_string_lossy().into_owned());
        assert!(path.exists(), "round {round}: {path:?}");
        let rel = path.strip_prefix(&root).unwrap().to_path_buf();
        a.files(zendo::core::app::FilesMsg::Tree { act: zendo::core::app::TreeAct::File(Some(rel), 'd'), works: false });
        key(&mut a, KeyCode::Char('y'));
        a.tick();
        assert!(!path.exists(), "the note is deleted");
        a.look();
        a.tick();
    }
    let plan = format!("{}-plan.md", today());
    assert_eq!(names, [plan.clone(), plan.clone(), plan], "each new note has the free name");
    let _ = std::fs::remove_dir_all(&root);
}

// FAIL-6, FAIL-5 (S71-21): a file that is not UTF-8 text opens with no text and says why; `i`
// says it again and starts no new note over it, and its bytes stay.
#[tokio::test]
async fn a_file_that_is_not_utf8_says_why_and_takes_no_new_note() {
    let root = repo("new-note-latin1", &[(A, "# A\n\nfirst\n")]);
    let latin = root.join("docs/notes/latin.md");
    std::fs::write(&latin, b"caf\xE9\n").unwrap();
    let mut a = app(&root);
    a.open_file(latin.clone());
    a.tick();
    a.focus_on(Focus::Note);
    let flash = |a: &zendo::runtime::Driver| a.status.flash().as_ref().map(|f| f.0.clone()).unwrap_or_default();
    assert!(flash(&a).contains("latin.md: the file is not UTF-8 text"), "{}", flash(&a));
    assert_eq!(a.docs.files().current(), Some(&latin));
    key(&mut a, KeyCode::Char('i'));
    assert_ne!(a.docs.writer().mode(), Mode::Write, "no new note over the file");
    assert!(flash(&a).contains("not UTF-8"), "{}", flash(&a));
    assert_eq!(std::fs::read(&latin).unwrap(), b"caf\xE9\n");
    let _ = std::fs::remove_dir_all(&root);
}
