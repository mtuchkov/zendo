//! The navigation history of an agent session (docs/zendo/panes/history.md): links, code
//! navigation and opens are moves; `read.jump_back` and `read.jump_forward` walk them through
//! documents, notes and code, and each agent session has its own history.
use crate::common;
use common::lsp::{Mock, click_on, ctrl_click, current, location, mock, read_cursor, rust, shows};
use common::{after_a_pause, config, draw, key, repo, typ, until};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::core::app;
use zendo::core::app::Focus;
use zendo::core::app::query;
use zendo::core::codenav::State;
use zendo::core::docs;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime::platform::Driver as App;

const NOTE: &str = "# A\n\nfirst words\n\nsee docs/b.md here\n";
const DOC: &str = "# B\n\nsome words\n\nmore words\n\nthe code is in src/main.rs now\n";

/// The documents of the history in the repository `root`: a note `notes/a.md` with a link to
/// `docs/b.md`, which has a link to `src/main.rs`.
fn documents(root: &Path) {
    for (p, text) in [("notes/a.md", NOTE), ("docs/b.md", DOC)] {
        fs::create_dir_all(root.join(p).parent().unwrap()).unwrap();
        fs::write(root.join(p), text).unwrap();
    }
}

/// zendo with the notes in `notes`, the mock server of `p` ready.
async fn ready_with_notes(p: &Mock) -> App {
    let lsp = format!(
        "[lsp.rust]\ncommand = {}\non = [{}]\n",
        p.command(),
        json!(p.root)
    );
    let cfg = app::Config {
        notes_dir: p.root.join("notes"),
        ..p.config_with(&lsp)
    };
    let mut a = App::new(cfg).unwrap();
    until(&mut a, "the server is ready", |a| {
        rust(a, &query::cfg(a).root) == State::Ready
    })
    .await;
    a
}

fn press(a: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    a.on_key(KeyEvent::new(code, modifiers));
    a.tick();
}

/// The document of the note pane and the place of the read cursor in it, once it shows.
async fn place(a: &mut App, root: &Path, doc: &str) -> (String, (usize, usize)) {
    shows(a, root, doc).await;
    (current(a, root), read_cursor(a))
}

// HIST-1, HIST-3: the acceptance test of history.md: back and forward go through a note, a document
// of `docs` and code, each to the place where the user left it.
#[tokio::test]
async fn back_and_forward_go_through_documents_notes_and_code() {
    let p = mock("history-walk", |root| {
        vec![(
            "textDocument/definition",
            location(root, "src/store.rs", 6, 11),
        )]
    });
    documents(&p.root);
    let mut a = ready_with_notes(&p).await;
    a.open_file(p.root.join("notes/a.md"));
    a.tick();
    shows(&mut a, &p.root, "notes/a.md").await;
    let note = follow(&mut a, "docs/b.md");
    shows(&mut a, &p.root, "docs/b.md").await;
    let doc = follow(&mut a, "src/main.rs");
    let main = place(&mut a, &p.root, "src/main.rs").await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    let name = read_cursor(&mut a);
    assert_eq!((main.0.as_str(), name), ("src/main.rs", (4, 14)));
    key(&mut a, KeyCode::Char('g'));
    key(&mut a, KeyCode::Char('d'));
    let store = place(&mut a, &p.root, "src/store.rs").await;
    assert_eq!(
        store,
        ("src/store.rs".to_string(), (6, 11)),
        "the definition"
    );
    let ctrl_o = |a: &mut App| press(a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    let alt_right = |a: &mut App| press(a, KeyCode::Right, KeyModifiers::ALT);
    ctrl_o(&mut a);
    assert_eq!(
        place(&mut a, &p.root, "src/main.rs").await,
        ("src/main.rs".to_string(), name),
        "back at the name"
    );
    ctrl_o(&mut a);
    assert_eq!(
        place(&mut a, &p.root, "docs/b.md").await,
        ("docs/b.md".to_string(), doc),
        "back at the link to the code"
    );
    ctrl_o(&mut a);
    assert_eq!(
        place(&mut a, &p.root, "notes/a.md").await,
        ("notes/a.md".to_string(), note),
        "back at the link in the note"
    );
    alt_right(&mut a);
    assert_eq!(
        place(&mut a, &p.root, "docs/b.md").await,
        ("docs/b.md".to_string(), doc)
    );
    alt_right(&mut a);
    assert_eq!(
        place(&mut a, &p.root, "src/main.rs").await,
        ("src/main.rs".to_string(), name)
    );
}

/// The user puts the read cursor on the link `text` and follows it with a ctrl-click: the place of
/// the cursor on the link.
fn follow(a: &mut App, text: &str) -> (usize, usize) {
    click_on(a, text, 2, KeyModifiers::NONE);
    let at = read_cursor(a);
    ctrl_click(a, text, 2);
    at
}

/// The key of agent session `n`, `F6` to `F10`, after a pause, and the screen that follows it.
fn session_key(a: &mut App, n: u8) {
    after_a_pause(a, Duration::from_millis(300));
    key(a, KeyCode::F(6 + n));
    a.look();
    a.tick();
}

/// A repository of this test with the documents of the history, the notes in `notes`.
fn repository(name: &str) -> (PathBuf, App) {
    let root = repo(
        &format!("history-{name}"),
        &[
            ("notes/a.md", NOTE),
            ("docs/b.md", DOC),
            ("src/main.rs", "fn main() {}\n"),
        ],
    );
    let a = App::new(app::Config {
        notes_dir: root.join("notes"),
        ..config(&root)
    })
    .unwrap();
    (root, a)
}

// HIST-1: the acceptance test of history.md: a move in one agent session does not change the
// history of another, and a session comes back to its own history.
#[tokio::test]
async fn each_session_has_its_own_history() {
    let (root, mut a) = repository("sessions");
    session_key(&mut a, 1);
    a.open_file(root.join("notes/a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    shows(&mut a, &root, "notes/a.md").await;
    let link = follow(&mut a, "docs/b.md");
    shows(&mut a, &root, "docs/b.md").await;
    session_key(&mut a, 2);
    a.focus_on(Focus::Note);
    let before = (current(&a, &root), read_cursor(&mut a));
    press(&mut a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert_eq!(
        (current(&a, &root), read_cursor(&mut a)),
        before,
        "nothing moves in session 2"
    );
    session_key(&mut a, 1);
    a.focus_on(Focus::Note);
    shows(&mut a, &root, "docs/b.md").await;
    press(&mut a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert_eq!(
        place(&mut a, &root, "notes/a.md").await,
        ("notes/a.md".to_string(), link),
        "back to the link in session 1"
    );
    let _ = fs::remove_dir_all(&root);
}

// HIST-6: the history stays after zendo quits, in the state of the repository: back after a start
// goes to the place before the link.
#[tokio::test]
async fn the_history_stays_after_a_restart() {
    let (root, mut a) = repository("restart");
    a.open_file(root.join("notes/a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    shows(&mut a, &root, "notes/a.md").await;
    let link = follow(&mut a, "docs/b.md");
    shows(&mut a, &root, "docs/b.md").await;
    a.tick();
    drop(a);
    let mut a = App::new(app::Config {
        notes_dir: root.join("notes"),
        ..config(&root)
    })
    .unwrap();
    a.focus_on(Focus::Note);
    shows(&mut a, &root, "docs/b.md").await;
    press(&mut a, KeyCode::Left, KeyModifiers::ALT);
    assert_eq!(
        place(&mut a, &root, "notes/a.md").await,
        ("notes/a.md".to_string(), link)
    );
    let _ = fs::remove_dir_all(&root);
}

// HIST-2: an open from the file tree and from find is a move; a change of the tab and a move of
// the cursor are none.
#[tokio::test]
async fn an_open_from_the_tree_or_find_is_a_move() {
    let (root, mut a) = repository("opens");
    a.open_file(root.join("notes/a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    shows(&mut a, &root, "notes/a.md").await;
    key(&mut a, KeyCode::Char('j'));
    let left = read_cursor(&mut a);
    a.toggle_tree();
    a.focus_on(Focus::Tree);
    draw(&mut a, 120, 30);
    a.tree(docs::Msg::tree_reveal(PathBuf::from("docs/b.md")));
    key(&mut a, KeyCode::Enter);
    shows(&mut a, &root, "docs/b.md").await;
    for _ in 0..3 {
        key(&mut a, KeyCode::Char('j'));
    }
    let b = read_cursor(&mut a);
    // A second tab, and back to the tab of docs/b.md: no move.
    a.open_in_tab(root.join("src/main.rs"), None);
    shows(&mut a, &root, "src/main.rs").await;
    press(&mut a, KeyCode::Char(','), KeyModifiers::ALT);
    shows(&mut a, &root, "docs/b.md").await;
    press(&mut a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert_eq!(
        place(&mut a, &root, "notes/a.md").await,
        ("notes/a.md".to_string(), left),
        "back from the open of the tree"
    );
    press(&mut a, KeyCode::Right, KeyModifiers::ALT);
    assert_eq!(
        place(&mut a, &root, "docs/b.md").await,
        ("docs/b.md".to_string(), b),
        "forward, where the user left it"
    );
    let session = query::state(&a).session;
    let (places, at) = query::docs(&a)
        .tabs_saved()
        .get(&session)
        .map(|t| (t.history.places.len(), t.history.at))
        .unwrap();
    assert_eq!(
        (places, at),
        (2, 1),
        "the change of the tab and the cursor moves added nothing"
    );
    let _ = fs::remove_dir_all(&root);
}

/// 1 when the flash line says now that a document is gone, and did not say it at `seen`, the flash
/// line of the last look, with the end of its time; else 0. `seen` becomes the flash line of now.
fn gone_said(a: &App, seen: &mut Option<(String, Instant)>) -> usize {
    let now = query::status(a).view().said.zip(query::status(a).ends_at());
    let new = now != *seen
        && now
            .as_ref()
            .is_some_and(|(text, _)| text.contains("is gone"));
    *seen = now;
    usize::from(new)
}

// HIST-7: a place whose document is gone is skipped, and the flash line names the document once:
// each step looks at the flash line, and counts each time that it says "is gone".
#[tokio::test]
async fn a_gone_document_is_skipped() {
    let (root, mut a) = repository("gone");
    a.open_file(root.join("notes/a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    shows(&mut a, &root, "notes/a.md").await;
    let link = follow(&mut a, "docs/b.md");
    shows(&mut a, &root, "docs/b.md").await;
    follow(&mut a, "src/main.rs");
    shows(&mut a, &root, "src/main.rs").await;
    fs::remove_file(root.join("docs/b.md")).unwrap();
    a.look();
    a.tick();
    let (mut seen, mut said) = (
        query::status(&a)
            .view()
            .said
            .zip(query::status(&a).ends_at()),
        0,
    );
    press(&mut a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    said += gone_said(&a, &mut seen);
    assert!(
        seen.as_ref()
            .is_some_and(|(text, _)| text.contains("docs/b.md is gone")),
        "{seen:?}"
    );
    assert_eq!(
        place(&mut a, &root, "notes/a.md").await,
        ("notes/a.md".to_string(), link),
        "past the gone document"
    );
    said += gone_said(&a, &mut seen);
    // Once: forward and back again pass no place of the gone document, and say nothing new.
    press(&mut a, KeyCode::Right, KeyModifiers::ALT);
    said += gone_said(&a, &mut seen);
    shows(&mut a, &root, "src/main.rs").await;
    said += gone_said(&a, &mut seen);
    press(&mut a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    said += gone_said(&a, &mut seen);
    shows(&mut a, &root, "notes/a.md").await;
    said += gone_said(&a, &mut seen);
    assert_eq!(said, 1, "said once: {seen:?}");
    let _ = fs::remove_dir_all(&root);
}

// HIST-2: an open from find is a move: back goes to the place that the user left.
#[tokio::test]
async fn an_open_from_find_is_a_move() {
    let (root, mut a) = repository("find");
    a.open_file(root.join("notes/a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    shows(&mut a, &root, "notes/a.md").await;
    key(&mut a, KeyCode::Char('j'));
    let left = read_cursor(&mut a);
    a.open_find();
    typ(&mut a, "some words");
    a.settle_find();
    key(&mut a, KeyCode::Enter);
    shows(&mut a, &root, "docs/b.md").await;
    press(&mut a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert_eq!(
        place(&mut a, &root, "notes/a.md").await,
        ("notes/a.md".to_string(), left),
        "back from the open of find"
    );
    press(&mut a, KeyCode::Right, KeyModifiers::ALT);
    assert_eq!(
        place(&mut a, &root, "docs/b.md").await.0,
        "docs/b.md",
        "forward to the document of find"
    );
    let _ = fs::remove_dir_all(&root);
}

// HIST-2: an open from the notes list, the notes view of the tree, is a move.
#[tokio::test]
async fn an_open_from_the_notes_list_is_a_move() {
    let (root, mut a) = repository("notes-list");
    a.open_file(root.join("docs/b.md"));
    a.focus_on(Focus::Note);
    a.tick();
    shows(&mut a, &root, "docs/b.md").await;
    key(&mut a, KeyCode::Char('j'));
    let left = read_cursor(&mut a);
    key(&mut a, KeyCode::Char('o'));
    draw(&mut a, 120, 30);
    a.tree(docs::Msg::tree_reveal(PathBuf::from("notes/a.md")));
    key(&mut a, KeyCode::Enter);
    shows(&mut a, &root, "notes/a.md").await;
    press(&mut a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert_eq!(
        place(&mut a, &root, "docs/b.md").await,
        ("docs/b.md".to_string(), left),
        "back from the open of the notes list"
    );
    let _ = fs::remove_dir_all(&root);
}
