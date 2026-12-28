//! Undo and redo in every input, with the loglets of documents in `.zendo/db.log.json`
//! (UNDO-1 to UNDO-15).
use crate::common;
use crate::common::docs_mode;
use common::{app, ctrl, draw, key, repo, typ};
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, overlays};
use zendo::core::docs;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::keys::{Keymap, Pane};
use zendo::runtime::Driver as App;

const NOTE: &str = "docs/notes/2026-11-18-undo.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        (NOTE, "# Undo\n\nThe first paragraph.\n"),
        ("docs/zendo/zendo.md", "# Zendo\n"),
    ]
}

/// Write mode in a new paragraph at the end of the note.
fn writing(root: &Path) -> App {
    let mut a = app(root);
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    a.editor(docs::Msg::editor_cursor(usize::MAX, usize::MAX));
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Enter);
    a
}

fn text(a: &App) -> String {
    query::docs(a).edit_text()
}

fn log_file(root: &Path) -> PathBuf {
    root.join(".zendo/db.log.json")
}

fn disk(root: &Path) -> String {
    fs::read_to_string(root.join(NOTE)).unwrap()
}

// UNDO-1, UNDO-16: ctrl-z undoes the last save in write mode, ctrl-y does it again; the file
// follows.
#[tokio::test]
async fn undo_and_redo_in_write_mode() {
    let root = repo("undo-write", &files());
    let mut a = writing(&root);
    typ(&mut a, "alpha");
    a.save();
    typ(&mut a, " beta");
    ctrl(&mut a, 'z');
    assert!(text(&a).ends_with("\n\nalpha"), "{}", text(&a));
    assert!(disk(&root).ends_with("\n\nalpha\n"), "{}", disk(&root));
    ctrl(&mut a, 'y');
    assert!(text(&a).ends_with("\n\nalpha beta"), "{}", text(&a));
    assert!(disk(&root).ends_with("alpha beta\n"), "{}", disk(&root));
    ctrl(&mut a, 'z');
    ctrl(&mut a, 'z');
    assert_eq!(text(&a), "# Undo\n\nThe first paragraph.");
    let _ = fs::remove_dir_all(&root);
}

// UNDO-3: a new change after undo trims the tail: the undone save does not come back.
#[tokio::test]
async fn a_new_change_after_undo_trims_the_tail() {
    let root = repo("undo-trim", &files());
    let mut a = writing(&root);
    typ(&mut a, "alpha");
    a.save();
    typ(&mut a, " beta");
    ctrl(&mut a, 'z');
    typ(&mut a, "x");
    ctrl(&mut a, 'y');
    assert!(text(&a).ends_with("alphax"), "{}", text(&a));
    let _ = fs::remove_dir_all(&root);
}

// UNDO-4: the loglet of a note is in `.zendo/db.log.json`; undo works after a restart.
#[tokio::test]
async fn undo_works_after_a_restart() {
    let root = repo("undo-restart", &files());
    let mut a = writing(&root);
    typ(&mut a, "added");
    key(&mut a, KeyCode::Esc);
    assert!(
        fs::read_to_string(root.join(NOTE))
            .unwrap()
            .contains("added")
    );
    let log = fs::read_to_string(log_file(&root)).expect("db.log.json");
    assert!(log.contains(NOTE), "{log}");
    drop(a);
    let mut b = writing(&root);
    // writing() pressed enter twice: the save of ctrl-z takes them, the first undo takes them
    // back, the second the word.
    ctrl(&mut b, 'z');
    ctrl(&mut b, 'z');
    assert!(!text(&b).contains("added"), "{}", text(&b));
    let _ = fs::remove_dir_all(&root);
}

// UNDO-1, UNDO-5: the chat input and a text field undo their own changes, and keep no loglet on disk.
#[tokio::test]
async fn undo_in_the_chat_input_and_a_field() {
    let root = repo("undo-chat-field", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "hello world");
    ctrl(&mut a, 'z');
    assert_eq!(common::input::text(&a), "hello ");
    ctrl(&mut a, 'y');
    assert_eq!(common::input::text(&a), "hello world");
    a.focus_on(Focus::Note);
    a.on_key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::ALT));
    assert!(query::overlays(&a).has(overlays::Overlay::Find));
    typ(&mut a, "zen");
    ctrl(&mut a, 'z');
    assert_eq!(query::docs(&a).find_view().query.text(), "");
    ctrl(&mut a, 'y');
    assert_eq!(query::docs(&a).find_view().query.text(), "zen");
    assert!(!log_file(&root).exists(), "no document changed");
    let _ = fs::remove_dir_all(&root);
}

/// Write mode where the user typed `mine` and zendo saved it; then the agent writes `theirs` at
/// the start of the file, and zendo sees the change.
fn agent_wrote(name: &str) -> (PathBuf, App) {
    let root = repo(name, &files());
    let mut a = writing(&root);
    typ(&mut a, "mine");
    a.save();
    let disk = fs::read_to_string(root.join(NOTE)).unwrap();
    fs::write(root.join(NOTE), format!("theirs\n\n{disk}")).unwrap();
    a.reload();
    assert!(
        text(&a).starts_with("theirs") && text(&a).ends_with("mine"),
        "{}",
        text(&a)
    );
    (root, a)
}

// UNDO-6, UNDO-12: the change of the agent is one operation; its undo asks first, and `y` undoes it.
#[tokio::test]
async fn the_undo_of_an_external_change_asks_first() {
    let (root, mut a) = agent_wrote("undo-agent-yes");
    ctrl(&mut a, 'z');
    assert!(query::docs(&a).asks_external());
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(
        screen.contains("undo it · y") && screen.contains("keep it · n"),
        "{screen}"
    );
    assert!(
        text(&a).starts_with("theirs"),
        "nothing changes before the answer"
    );
    key(&mut a, KeyCode::Char('y'));
    assert!(!query::docs(&a).asks_external());
    assert!(
        !text(&a).contains("theirs") && text(&a).ends_with("mine"),
        "{}",
        text(&a)
    );
    assert!(!disk(&root).contains("theirs"), "the file follows the undo");
    let _ = fs::remove_dir_all(&root);
}

// UNDO-18: `write.undo` again while the question is open, as when the user presses `ctrl-z` again
// and again, keeps the question and changes nothing; `y` still undoes the change of the agent.
#[tokio::test]
async fn the_undo_key_again_keeps_the_question() {
    let (root, mut a) = agent_wrote("undo-agent-again");
    ctrl(&mut a, 'z');
    assert!(query::docs(&a).asks_external(), "the first undo asks");
    for _ in 0..3 {
        ctrl(&mut a, 'z');
        assert!(
            query::docs(&a).asks_external(),
            "the undo key again keeps the question"
        );
    }
    assert!(
        text(&a).starts_with("theirs") && text(&a).ends_with("mine"),
        "nothing changes before the answer: {}",
        text(&a)
    );
    key(&mut a, KeyCode::Char('y'));
    assert!(
        !text(&a).contains("theirs") && text(&a).ends_with("mine"),
        "{}",
        text(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// UNDO-14: `n` keeps the change of the agent and undoes the change of the user before it; `esc`
// does nothing.
#[tokio::test]
async fn undo_keeps_the_change_of_the_agent() {
    let (root, mut a) = agent_wrote("undo-agent-no");
    ctrl(&mut a, 'z');
    key(&mut a, KeyCode::Esc);
    assert!(
        !query::docs(&a).asks_external() && text(&a).ends_with("mine"),
        "esc does nothing"
    );
    ctrl(&mut a, 'z');
    key(&mut a, KeyCode::Char('n'));
    assert!(
        text(&a).starts_with("theirs") && !text(&a).contains("mine"),
        "{}",
        text(&a)
    );
    ctrl(&mut a, 'z');
    assert!(
        !query::docs(&a).asks_external(),
        "the change of the agent is no question any more"
    );
    let _ = fs::remove_dir_all(&root);
}

// UNDO-13: the text that is not saved yet moves over a change of the agent; the save keeps both.
#[tokio::test]
async fn an_external_change_merges_with_unsaved_text() {
    let root = repo("undo-merge", &files());
    let mut a = writing(&root);
    typ(&mut a, "unsaved");
    let disk = fs::read_to_string(root.join(NOTE)).unwrap();
    fs::write(root.join(NOTE), format!("theirs\n\n{disk}")).unwrap();
    a.reload();
    a.save();
    let saved = fs::read_to_string(root.join(NOTE)).unwrap();
    assert!(
        saved.starts_with("theirs") && saved.trim_end().ends_with("unsaved"),
        "{saved}"
    );
    let _ = fs::remove_dir_all(&root);
}

// UNDO-15: a change while the note was closed is one external operation when the note opens again.
#[tokio::test]
async fn a_change_while_the_note_was_closed() {
    let root = repo("undo-closed", &files());
    let mut a = writing(&root);
    typ(&mut a, "mine");
    key(&mut a, KeyCode::Esc);
    let disk = fs::read_to_string(root.join(NOTE)).unwrap();
    fs::write(root.join(NOTE), format!("theirs\n\n{disk}")).unwrap();
    a.reload();
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    ctrl(&mut a, 'z');
    assert!(query::docs(&a).asks_external());
    key(&mut a, KeyCode::Char('y'));
    assert!(
        !text(&a).contains("theirs") && text(&a).contains("mine"),
        "{}",
        text(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// UNDO-8: undo and redo put the cursor at the end of the change.
#[tokio::test]
async fn undo_moves_the_cursor_to_the_change() {
    let root = repo("undo-cursor", &files());
    let mut a = writing(&root);
    typ(&mut a, "alpha");
    a.save();
    typ(&mut a, " beta");
    key(&mut a, KeyCode::Home);
    ctrl(&mut a, 'z');
    let ((row, col), lines) = (query::docs(&a).edit_cursor(), query::docs(&a).edit_lines());
    assert_eq!((col, lines[row].as_str()), (5, "alpha"));
    let _ = fs::remove_dir_all(&root);
}

// UNDO-10: the keys of undo and redo are in the keymap of every input and in the help.
#[test]
fn undo_keys_are_in_the_keymap() {
    let k = Keymap::defaults();
    let ev = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
    for pane in [Pane::Write, Pane::Chat, Pane::Field] {
        assert_eq!(k.local(pane, &ev('z')), Some("undo"), "{pane:?}");
        assert_eq!(k.local(pane, &ev('y')), Some("redo"), "{pane:?}");
    }
    let root = repo("undo-help", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('e'));
    key(&mut a, KeyCode::F(1));
    let screen = draw(&mut a, 200, 70).join("\n");
    assert!(screen.contains("undo the last change"), "{screen}");
    let _ = fs::remove_dir_all(&root);
}

// UNDO-15, WRITE-25: back in the terminal, write mode looks at the file at once; the watch of the
// folder does not take the place of this look.
#[tokio::test]
async fn the_focus_brings_the_external_change() {
    let root = repo("undo-focus", &files());
    let mut a = writing(&root);
    typ(&mut a, "mine");
    a.save();
    let disk = fs::read_to_string(root.join(NOTE)).unwrap();
    fs::write(root.join(NOTE), format!("theirs\n\n{disk}")).unwrap();
    a.on_focus(false);
    a.on_focus(true);
    assert!(
        text(&a).starts_with("theirs") && query::docs(&a).edit_external_next(),
        "{}",
        text(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// UNDO-4, UNDO-6, NOTE-53: a change from outside in write mode, with no edit and no stored history,
// is one external operation, which the leave keeps though it writes nothing: write mode again
// undoes it after its question.
#[tokio::test]
async fn an_external_change_with_no_edit_stays_undoable_after_the_leave() {
    let root = repo("undo-external-no-edit", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    let disk = fs::read_to_string(root.join(NOTE)).unwrap();
    fs::write(root.join(NOTE), format!("theirs\n\n{disk}")).unwrap();
    a.reload();
    assert!(text(&a).starts_with("theirs"), "{}", text(&a));
    key(&mut a, KeyCode::Esc);
    a.tick();
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    ctrl(&mut a, 'z');
    assert!(query::docs(&a).asks_external(), "the undo asks first");
    key(&mut a, KeyCode::Char('y'));
    assert!(!text(&a).contains("theirs"), "{}", text(&a));
    let _ = fs::remove_dir_all(&root);
}

// UNDO-12, UNDO-15, NOTE-53: an undo with nothing to write looks at the file first: a change from
// outside that the disk did not tell yet is one external operation, and the undo asks about it.
#[tokio::test]
async fn an_undo_with_nothing_to_write_looks_at_the_file_first() {
    let root = repo("undo-look-first", &files());
    let mut a = writing(&root);
    typ(&mut a, "mine");
    a.save();
    let disk = fs::read_to_string(root.join(NOTE)).unwrap();
    fs::write(root.join(NOTE), format!("theirs\n\n{disk}")).unwrap();
    ctrl(&mut a, 'z');
    a.tick();
    assert!(query::docs(&a).asks_external(), "{}", text(&a));
    assert!(
        text(&a).starts_with("theirs") && text(&a).ends_with("mine"),
        "nothing is undone before the answer: {}",
        text(&a)
    );
    let _ = fs::remove_dir_all(&root);
}
