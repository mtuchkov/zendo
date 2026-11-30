//! A new note and the files that are on the disk already (NOTE-35): the model knows only the
//! notes that it loaded, so the runtime gives a new note a free file name.

mod common;

use common::*;
use ratatui::crossterm::event::KeyCode;
use zendo::app::{Focus, Mode};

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
    a.start_write(true);
    assert_eq!(a.mode, Mode::Write);
    a.focus = Focus::Note;
    typ(&mut a, "# Plan");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "mine");
    // Another program made a note a moment ago: no look at the disk told the model yet.
    std::fs::write(&theirs, "# Plan\n\nthe plan of the other program\n").unwrap();
    a.save();
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "# Plan\n\nthe plan of the other program\n", "the file of the other program is as it was");
    let mine = root.join(format!("docs/notes/{}-plan-2.md", today()));
    assert!(std::fs::read_to_string(&mine).is_ok_and(|text| text.contains("mine")), "the new note has the next free name");
    assert_eq!((a.writer.path(), a.files.current()), (Some(&mine), Some(&mine)), "the editor and the open document follow the file");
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
    let root = repo("new-note-worktree", &[(A, "# A\n\nfirst\n"), (".worktrees/1/.git", "gitdir: x\n"), (&theirs, "# Plan\n\nthe plan of this morning\n")]);
    let mut a = app(&root);
    a.switch_session(1);
    a.look();
    assert!(a.files.worktree_of(1).is_some(), "session 1 has its worktree");
    a.start_write(true);
    a.focus = Focus::Note;
    typ(&mut a, "Plan");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "mine");
    a.save();
    a.tick();
    assert_eq!(std::fs::read_to_string(root.join(&theirs)).unwrap(), "# Plan\n\nthe plan of this morning\n", "the note of this morning is as it was");
    let _ = std::fs::remove_dir_all(&root);
}
