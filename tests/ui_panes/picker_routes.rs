//! Where a key, a click and the focus go while the theme picker is open: the picker has them first
//! and answers whether it took them, and the root does not read whether it is open (COMP-3, SIDE-1).
use crate::common;
use common::{app, draw, key, repo};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::fs;
use std::path::PathBuf;
use zendo::core::app::Focus;
use zendo::core::app::query;
use zendo::keys::Pane;
use zendo::runtime::Driver as App;

fn click(a: &mut App, x: u16, y: u16) {
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        });
    }
}

/// The note with the tree beside it, the focus on the note, and the theme picker closed.
fn with_tree(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/n.md", "# N\n\nsome text\n")]);
    let mut a = app(&root);
    a.open_file(root.join("docs/notes/n.md"));
    a.toggle_tree();
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 30);
    (root, a)
}

// SIDE-1, PANES-15, PANES-48: an open picker takes each key that is not a global key with `ctrl`
// or `alt`: a key that it has no action for does nothing, and a closed picker leaves `j` to the
// note.
#[test]
fn an_open_picker_takes_each_key_and_a_closed_one_leaves_it() {
    let (root, mut a) = with_tree("picker-routes-keys");
    let first = query::picker(&a).view().theme;
    key(&mut a, KeyCode::Char('j'));
    assert_eq!(
        query::picker(&a).view().theme,
        first,
        "closed: j is no theme key"
    );
    key(&mut a, KeyCode::Char('t'));
    assert!(query::picker(&a).open());
    key(&mut a, KeyCode::Char('z'));
    key(&mut a, KeyCode::Tab);
    assert_eq!(
        (
            query::picker(&a).open(),
            query::picker(&a).view().theme,
            query::focus(&a)
        ),
        (true, first, Focus::Note),
        "a key without an action of the picker does nothing, and `tab` moves no focus"
    );
    key(&mut a, KeyCode::Char('j'));
    assert_ne!(
        query::picker(&a).view().theme,
        first,
        "j shows the next theme"
    );
    let _ = fs::remove_dir_all(&root);
}

// KEYMAP-3: a global key with `ctrl` that the picker does not take works while it is open: it
// quits.
#[test]
fn a_global_key_with_ctrl_works_over_the_open_picker() {
    let (root, mut a) = with_tree("picker-routes-global");
    key(&mut a, KeyCode::Char('t'));
    assert!(query::picker(&a).open());
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL));
    assert!(query::quit(&a), "ctrl-q quits over the open picker");
    let _ = fs::remove_dir_all(&root);
}

// PANES-15, ACTIVE-2: the help shows the global keys while the picker is open, and the keys of
// the pane in focus when it is closed.
#[test]
fn the_help_of_an_open_picker_shows_the_global_keys() {
    let (root, mut a) = with_tree("picker-routes-help");
    let mut shown = Vec::new();
    for open in [false, true] {
        if open {
            key(&mut a, KeyCode::Char('t'));
        }
        key(&mut a, KeyCode::F(1));
        shown.push(query::key_help(&a).view(false).first().copied());
        key(&mut a, KeyCode::Esc);
        if open {
            key(&mut a, KeyCode::Esc);
        }
    }
    assert_eq!(shown, [Some(Pane::Read), Some(Pane::Global)]);
    let _ = fs::remove_dir_all(&root);
}

// PANES-46, PANES-15: a click in a pane moves the focus there; while the picker is open the click
// moves no focus.
#[test]
fn a_click_in_a_pane_moves_no_focus_while_the_picker_is_open() {
    let (root, mut a) = with_tree("picker-routes-click");
    let tree = a
        .screen()
        .pane_rects()
        .iter()
        .find(|(f, _)| *f == Focus::Tree)
        .map(|(_, r)| *r)
        .expect("the tree is on the screen");
    key(&mut a, KeyCode::Char('t'));
    draw(&mut a, 160, 30);
    click(&mut a, tree.x + 1, tree.y + 1);
    assert_eq!(
        query::focus(&a),
        Focus::Note,
        "the open picker keeps the focus"
    );
    key(&mut a, KeyCode::Esc);
    draw(&mut a, 160, 30);
    click(&mut a, tree.x + 1, tree.y + 1);
    assert_eq!(
        query::focus(&a),
        Focus::Tree,
        "the closed picker leaves the click"
    );
    let _ = fs::remove_dir_all(&root);
}

const KEYS: &str = r#"
[global]
next_tab = ["ctrl-d"]
[theme]
down = ["ctrl-d"]
"#;

// KEYMAP-3, PANES-48: a global key with `ctrl` that the theme list has an action for goes to the
// list, not to the global action: the next theme shows, and the tab stays.
#[test]
fn a_ctrl_key_with_an_action_of_the_theme_list_goes_to_the_list() {
    let root = repo(
        "picker-routes-ctrl-theme",
        &[("docs/notes/n.md", "# N\n\nsome text\n")],
    );
    let mut a = common::app_with_keys(&root, KEYS);
    a.open_file(root.join("docs/notes/n.md"));
    key(&mut a, KeyCode::Char('t'));
    let first = query::picker(&a).view().theme;
    a.on_key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL));
    assert_ne!(
        query::picker(&a).view().theme,
        first,
        "the list takes ctrl-d"
    );
    assert!(query::picker(&a).open());
    let _ = fs::remove_dir_all(&root);
}

// PANES-15, TABS-4: a click on a tab of the note pane works while the picker is open: the picker
// leaves it to the tabs.
#[test]
fn a_click_on_a_tab_works_while_the_picker_is_open() {
    let root = repo(
        "picker-routes-tab",
        &[
            ("docs/notes/a.md", "# A\n\nsee docs/notes/b.md\n"),
            ("docs/notes/b.md", "# B\n"),
        ],
    );
    let mut a = app(&root);
    a.open_file(root.join("docs/notes/a.md"));
    let rows = draw(&mut a, 140, 30);
    let (y, line) = rows
        .iter()
        .enumerate()
        .find(|(_, r)| r.contains("docs/notes/b.md"))
        .expect("the link");
    let x = line[..line.find("docs/notes/b.md").unwrap()]
        .chars()
        .count() as u16
        + 2;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x,
            row: y as u16,
            modifiers: KeyModifiers::CONTROL,
        });
    }
    a.tick();
    let current = |a: &App| {
        query::docs(a)
            .library_view()
            .current
            .map(|p| p.display().to_string())
            .unwrap_or_default()
    };
    assert!(
        current(&a).ends_with("notes/b.md"),
        "the link opened a tab: {}",
        current(&a)
    );
    key(&mut a, KeyCode::Char('t'));
    assert!(query::picker(&a).open());
    let rows = draw(&mut a, 140, 30);
    let x = rows[1]
        .find(" a.md ")
        .map(|i| rows[1][..i].chars().count() + 2)
        .expect("the tab of a.md") as u16;
    click(&mut a, x, 1);
    assert!(
        current(&a).ends_with("notes/a.md"),
        "the click shows the tab: {}",
        current(&a)
    );
    let _ = fs::remove_dir_all(&root);
}
