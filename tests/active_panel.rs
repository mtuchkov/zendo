//! The active panel and its mode (docs/zendo/internals/active-panel-and-overlays.md).

mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use zendo::app::{Focus, Mode};

const A: &str = "docs/notes/2026-11-30-a.md";

// ACTIVE-1, ACTIVE-2: the mode is a part of the editor: the file tree gets the keys while it is
// the active panel, and the editor is in write mode with its text when it is active again. The
// float is an editor in write mode of its own.
#[tokio::test]
async fn the_mode_belongs_to_its_panel() {
    let root = repo("active-panel-mode", &[(A, "# A\n\nfirst line\n"), ("docs/notes/2026-11-30-b.md", "# B\n")]);
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.start_write(false);
    typ(&mut a, "new ");
    let text = a.writer.editor().text();
    a.on_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::ALT));
    a.focus = Focus::Tree;
    draw(&mut a, 160, 30);
    let row = a.files.tree().sel;
    key(&mut a, KeyCode::Down);
    assert_ne!(a.files.tree().sel, row, "the tree handled the key");
    assert_eq!((a.writer.mode(), a.writer.editor().text()), (Mode::Write, text.clone()), "the editor did not");
    a.focus = Focus::Note;
    assert_eq!((a.focus, a.writer.mode(), a.writer.editor().text()), (Focus::Note, Mode::Write, text));
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.writer.mode(), Mode::Read, "done: the editor reads");
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));
    assert_eq!(a.writer.mode(), Mode::Write, "the float is an editor in write mode");
    key(&mut a, KeyCode::Esc);
    assert_eq!((a.writer.float().is_none(), a.writer.mode()), (true, Mode::Read), "the note pane still reads");
    let _ = std::fs::remove_dir_all(&root);
}
