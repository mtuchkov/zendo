//! The keys of `[selection]`: while text is selected where the user writes, `c` copies and `x`
//! cuts (PANES-37, PANES-38, PANES-39).

use crate::common;
use common::{app, draw, key, repo, typ};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use std::path::PathBuf;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode};
use zendo::core::docs::editor;
use zendo::core::docs::editor::read;
use zendo::keys::{KeyConfig, Keymap, Pane};
use zendo::runtime::platform::Driver;

const NOTE: &str = "docs/notes/2026-11-13-sel.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        (NOTE, "# Sel\n\nThe first paragraph.\n"),
        ("docs/zendo/zendo.md", "# Zendo\n"),
    ]
}

fn shift_right(a: &mut Driver, n: usize) {
    for _ in 0..n {
        a.on_key(KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT));
    }
}

fn writing(name: &str) -> (PathBuf, Driver) {
    let root = repo(name, &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let row = common::shown(&a, editor::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    let col = 0;
    a.reader(read::Msg::Place { row, col });
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write);
    (root, a)
}

// PANES-37: in write mode with a selection, `c` copies and `x` cuts.
#[test]
fn c_copies_and_x_cuts_the_selection_in_write_mode() {
    let (root, mut a) = writing("sel-write");
    let line = query::docs(&a).writer().editor().row;
    shift_right(&mut a, 3);
    key(&mut a, KeyCode::Char('c'));
    assert_eq!(a.clip(), Some("The"));
    assert_eq!(
        query::docs(&a).writer().editor().lines[line],
        "The first paragraph.",
        "copy keeps the text"
    );
    assert!(
        query::docs(&a).writer().editor().selection().is_none(),
        "copy ends the selection"
    );
    key(&mut a, KeyCode::Right);
    shift_right(&mut a, 6);
    key(&mut a, KeyCode::Char('x'));
    assert_eq!(a.clip(), Some("first "));
    assert_eq!(
        query::docs(&a).writer().editor().lines[line],
        "The paragraph."
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-38: without a selection, `c` and `x` are text.
#[test]
fn without_a_selection_c_and_x_are_text() {
    let (root, mut a) = writing("sel-text");
    let line = query::docs(&a).writer().editor().row;
    typ(&mut a, "cx");
    assert_eq!(
        query::docs(&a).writer().editor().lines[line],
        "cxThe first paragraph."
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-37: in the chat input with a selection, `x` cuts.
#[tokio::test]
async fn x_cuts_the_selection_in_the_chat_input() {
    let root = repo("sel-chat", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "hello world");
    for _ in 0..5 {
        a.on_key(KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT));
    }
    key(&mut a, KeyCode::Char('x'));
    assert_eq!(
        (common::input::text(&a).as_str(), a.clip()),
        ("hello ", Some("world"))
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-39: the keys come from `[selection]` of the keymap, and the help shows them in a section of
// their own.
#[test]
fn the_selection_keys_are_in_the_keymap_and_the_help() {
    let k = Keymap::defaults();
    let ev = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
    assert_eq!(
        (
            k.local(Pane::Selected, &ev('c')),
            k.local(Pane::Selected, &ev('x'))
        ),
        (Some("copy"), Some("cut"))
    );
    let cfg: KeyConfig = toml::from_str("[selection]\ncopy = \"y\"\n").unwrap();
    let (k, problems) = Keymap::new(None, &cfg);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        (
            k.local(Pane::Selected, &ev('y')),
            k.local(Pane::Selected, &ev('c'))
        ),
        (Some("copy"), None)
    );
    let (root, mut a) = writing("sel-help");
    key(&mut a, KeyCode::F(1));
    let screen = draw(&mut a, 200, 70).join("\n");
    assert!(
        screen.contains("SELECTION") && screen.contains("cut the selection"),
        "{screen}"
    );
    let _ = fs::remove_dir_all(&root);
}
