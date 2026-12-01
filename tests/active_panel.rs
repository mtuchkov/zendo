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

/// What a key with no action must not change.
fn state(a: &zendo::runtime::Driver) -> String {
    format!("{:?} {:?} {:?} {:?} {:?} {:?}", a.focus, a.writer.mode(), a.writer.editor().text(), a.writer.view().cursor(), a.files.tree().sel, a.files.current())
}

// KEYMAP-2: a key goes to the active panel, for its mode, else to the global keymap: `y` confirms
// the delete question of the tree, and types a letter in the editor in write mode; a key with no
// action changes no model and gives no command.
#[tokio::test]
async fn a_key_goes_to_the_active_panel_or_to_the_global_keymap() {
    let b = "docs/notes/2026-11-30-b.md";
    let root = repo("active-panel-keys", &[(A, "# A\n\nfirst line\n"), (b, "# B\n")]);
    let mut a = app(&root);
    a.files.ask(zendo::app::FilePrompt::Delete(b.into()));
    key(&mut a, KeyCode::Char('y'));
    assert!(!root.join(b).exists(), "the tree confirmed the delete");
    a.open_file(root.join(A));
    a.start_write(false);
    key(&mut a, KeyCode::Char('y'));
    assert!(a.writer.editor().text().contains('y'), "the editor added the letter");
    key(&mut a, KeyCode::Esc);
    let before = state(&a);
    let cmds = a.update(zendo::app::Msg::Key(KeyEvent::new(KeyCode::F(12), KeyModifiers::NONE)), zendo::app::At::default());
    assert!(cmds.is_empty(), "no command: {cmds:?}");
    assert_eq!(state(&a), before, "no change of the model");
    let _ = std::fs::remove_dir_all(&root);
}

// OVERLAY-2, FLOAT-10: a paste goes to the active panel only: the help over the find panel takes
// no text, and the note under both gets none.
#[tokio::test]
async fn a_paste_goes_only_to_the_active_panel() {
    let root = repo("active-panel-paste", &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.start_write(false);
    a.open_find();
    a.open_help(zendo::keys::Pane::Global);
    a.on_paste("PASTED".to_string());
    assert!(!a.writer.editor().text().contains("PASTED") && a.files.find().query.text().is_empty(), "nothing took the paste");
    key(&mut a, KeyCode::Esc);
    a.on_paste("QUERY".to_string());
    assert_eq!(a.files.find().query.text(), "QUERY", "the find panel took it");
    a.cli.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

/// Each panel and overlay of the test, as a name and a way to make it the active panel.
type Place = (&'static str, fn(&mut zendo::runtime::Driver, &std::path::Path));

/// The panels and their modes, and the overlays, one after the other as the active panel.
fn places() -> Vec<Place> {
    vec![
        ("read mode", |a, root| a.open_file(root.join(A))),
        ("write mode", |a, root| {
            a.open_file(root.join(A));
            a.start_write(false);
        }),
        ("the chat input", |a, _| {
            a.toggle_chat();
            a.focus = Focus::Claude;
        }),
        ("the file tree", |a, _| {
            a.state.tree = true;
            a.focus = Focus::Tree;
        }),
        ("the tips", |a, _| a.tips.open = true),
        ("the music question", |a, _| a.music.asking = true),
        ("the help", |a, _| a.open_help(zendo::keys::Pane::Read)),
        ("the find panel", |a, _| a.open_find()),
        ("a file question", |a, _| a.files.ask(zendo::app::FilePrompt::Rename(A.into(), Default::default()))),
    ]
}

// KEYMAP-3: a global action whose key has `ctrl` or `alt` works in each panel, mode and overlay:
// `alt-=` makes the text column wider and `alt-b` shows the file tree, also where the panel takes
// text or an overlay waits for an answer.
#[tokio::test]
async fn a_global_action_works_everywhere() {
    let root = repo("active-panel-global", &[(A, "# A\n\nfirst line\n")]);
    for (name, enter) in places() {
        let mut a = app(&root);
        enter(&mut a, &root);
        a.state.tree = false;
        let width = a.column_width();
        a.on_key(KeyEvent::new(KeyCode::Char('='), KeyModifiers::ALT));
        assert_eq!(a.column_width(), width + 4, "alt-= in {name}");
        a.on_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::ALT));
        assert!(a.state.tree, "alt-b in {name}");
        a.on_key(KeyEvent::new(KeyCode::Char('-'), KeyModifiers::ALT));
        a.cli.stop_all();
    }
    let _ = std::fs::remove_dir_all(&root);
}
