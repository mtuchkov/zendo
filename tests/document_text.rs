//! One text of the open document for read mode and write mode (DOC-1, DOC-2; plan 6.1 (b)): the
//! note pane holds the document in read mode too, and the read view shows that text.

mod common;
use common::*;
use ratatui::crossterm::event::KeyCode;
use zendo::core::app::{Focus, Msg};
use zendo::core::editor::Msg as EditorMsg;

const A: &str = "docs/notes/2026-11-20-a.md";
const B: &str = "docs/notes/2026-11-20-b.md";

fn rows(a: &zendo::runtime::Driver) -> Vec<String> {
    zendo::core::app::fit::shown(a).text.clone()
}

// DOC-1, DOC-2: read mode shows the text that the note pane holds, not a copy of the library:
// a held text that differs from the file shows.
#[tokio::test]
async fn read_mode_shows_the_held_text() {
    let root = repo("doc-text-held", &[(A, "# A\n\nthe file\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 80, height: 30 });
    a.open_file(root.join(A));
    a.editor(EditorMsg::Hold { path: root.join(A), text: "# A\n\nthe held text".into() });
    a.send(Msg::Tick);
    assert!(rows(&a).iter().any(|row| row == "the held text"), "{:#?}", rows(&a));
    let _ = std::fs::remove_dir_all(&root);
}

// DOC-1: the note pane holds the open document in read mode, with a version; write mode goes on
// from that version, with no selection of before.
#[tokio::test]
async fn write_mode_goes_on_from_the_held_version() {
    let root = repo("doc-text-version", &[(A, "# A\n\nfirst\n"), (B, "# B\n\nsecond\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 80, height: 30 });
    a.open_file(root.join(A));
    a.send(Msg::Tick);
    assert_eq!(a.docs.writer.editor().text(), "# A\n\nfirst", "read mode holds the open document");
    a.open_file(root.join(B));
    a.send(Msg::Tick);
    assert_eq!(a.docs.writer.editor().text(), "# B\n\nsecond", "another document: the pane holds it");
    let held = a.docs.writer.editor().version();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer.editor().version(), held + 1, "write mode goes on from the version of read mode");
    assert!(a.docs.writer.editor().anchor.is_none(), "no selection");
    let _ = std::fs::remove_dir_all(&root);
}

// DOC-1, UNDO-6: a change of the file in read mode is the new text of the held document, with a
// new version; the same text again changes nothing.
#[tokio::test]
async fn a_change_of_the_file_in_read_mode_is_the_new_held_text() {
    let root = repo("doc-text-change", &[(A, "# A\n\nold\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 80, height: 30 });
    a.open_file(root.join(A));
    a.send(Msg::Tick);
    let before = a.docs.writer.editor().version();
    a.editor(EditorMsg::External { path: root.join(A), text: "# A\n\nnew".into() });
    assert_eq!(a.docs.writer.editor().text(), "# A\n\nnew");
    let changed = a.docs.writer.editor().version();
    assert!(changed > before, "a new version");
    a.editor(EditorMsg::External { path: root.join(A), text: "# A\n\nnew".into() });
    assert_eq!(a.docs.writer.editor().version(), changed, "the same text: no new version");
    assert!(rows(&a).iter().any(|row| row == "new"), "{:#?}", rows(&a));
    let _ = std::fs::remove_dir_all(&root);
}

// DOC-1, FAIL-1 (D1-1 of review part 1): `esc` after an empty last line in write mode, then a
// draw: the rows of read mode and the lines of the text agree, and nothing panics.
#[tokio::test]
async fn esc_after_an_empty_last_line_draws() {
    let root = repo("doc-text-empty-last", &[(A, "# A\n\ntext\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 80, height: 30 });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    a.on_key(ratatui::crossterm::event::KeyEvent::new(KeyCode::End, ratatui::crossterm::event::KeyModifiers::CONTROL));
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Esc);
    draw(&mut a, 80, 30);
    let shown = zendo::core::app::fit::shown(&a);
    assert_eq!(shown.rows.len(), a.docs.writer.editor().lines.len(), "a row for each line of the held text");
    let _ = std::fs::remove_dir_all(&root);
}
