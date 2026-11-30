//! A rename of a document that is open: what the document has follows it to the new name.

mod common;

use common::*;
use ratatui::crossterm::event::KeyCode;
use zendo::app::{Focus, Mode};
use zendo::runtime::Driver as App;

const A: &str = "docs/notes/2026-11-20-a.md";
const Z: &str = "docs/notes/2026-11-20-z.md";

/// The rename of the file tree: the question, the new name, `enter`.
fn rename(a: &mut App, rel: &str, name: &str) {
    a.files.ask_file(Some(rel.into()), 'r');
    for _ in 0..60 {
        key(a, KeyCode::Backspace);
    }
    typ(a, name);
    key(a, KeyCode::Enter);
    a.tick();
}

fn notes(root: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root.join("docs/notes")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

// FILES-13: a rename while the editor holds the document: the editor follows the
// file, and the next save goes to the file under its new name. No second file comes.
#[tokio::test]
async fn a_rename_while_the_editor_holds_the_document() {
    let root = repo("rename-open", &[(A, "# A\n\nfirst\n")]);
    let mut a = app(&root);
    a.focus = Focus::Note;
    a.start_write(false);
    typ(&mut a, "one ");
    a.save();
    assert_eq!(a.mode, Mode::Write);
    rename(&mut a, A, "2026-11-20-z.md");
    a.focus = Focus::Note;
    typ(&mut a, "two ");
    a.save();
    a.tick();
    assert_eq!(notes(&root), ["2026-11-20-z.md"], "one file, under the new name");
    assert!(std::fs::read_to_string(root.join(Z)).unwrap().contains("two"));
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-7, NOTE-35: the visit of a document that is renamed while it is open counts for the
// document under its new name; the old name has no facts.
#[tokio::test]
async fn the_visit_of_a_renamed_document_goes_with_it() {
    let root = repo("rename-visit", &[(A, "# A\n\nfirst\n")]);
    let mut a = app(&root);
    a.focus = Focus::Note;
    a.start_write(false);
    typ(&mut a, "edit ");
    a.finish_write();
    a.tick();
    rename(&mut a, A, "2026-11-20-z.md");
    a.look();
    a.tick();
    // The user goes on with another document: the visit ends.
    a.open_file(root.join("no-such-file.md"));
    a.tick();
    assert!(!a.state.files.contains_key(A), "no facts under the name that is free");
    let facts = a.state.files.get(Z).expect("the facts of the visit under the new name");
    assert!(facts.edits >= 1 && facts.seen.as_ref().is_some_and(|seen| seen.text.contains("edit")), "the edit and the text of the visit");
    let _ = std::fs::remove_dir_all(&root);
}
