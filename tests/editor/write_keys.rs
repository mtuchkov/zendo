//! Write mode saves by itself, and the alt keys that work in every terminal.

use crate::common;
use common::{app, draw, key, repo, typ};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use std::time::Duration;
use zendo::core::app::query;
use zendo::core::app::{ComposerMsg, Focus, Mode, fit, info};
use zendo::core::editor;
use zendo::core::editor::read;
use zendo::keys::Pane;
use zendo::runtime::Driver;

const NOTE: &str = "docs/notes/2026-11-12-idea.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        (NOTE, "# Idea\n\nThe first paragraph of the idea.\n"),
        ("docs/zendo/zendo.md", "# Zendo\n"),
    ]
}

fn alt(a: &mut Driver, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

// NOTE-3: write mode has no save key: a pause in the typing saves the file.
#[tokio::test]
async fn writing_saves_after_a_pause() {
    let root = repo("flow-autosave", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let at = fit::shown(&a, editor::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(read::Msg::Place { row: at, col: 0 });
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    typ(&mut a, "New ");
    assert_eq!(
        a.keys.action(
            Pane::Write,
            &KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)
        ),
        None,
        "no save key"
    );
    a.tick();
    assert!(
        !fs::read_to_string(root.join(NOTE))
            .unwrap()
            .contains("New "),
        "not while typing"
    );
    // The pause of the autosave starts at the last typed key.
    a.pass(Duration::from_secs(2));
    assert!(
        fs::read_to_string(root.join(NOTE))
            .unwrap()
            .contains("New "),
        "saved after a pause"
    );
    let _ = fs::remove_dir_all(&root);
}

// NOTE-3: the save does not come back from the disk as a change from outside: the empty lines at
// the end and the cursor stay where the user put them.
#[tokio::test]
async fn the_save_keeps_the_empty_lines_at_the_end() {
    let root = repo("flow-keep-end", &files());
    let mut a = app(&root);
    // The first look at the disk: the next look sees what changed since.
    a.look();
    draw(&mut a, 120, 30);
    let at = fit::shown(&a, editor::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(read::Msg::Place { row: at, col: 0 });
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    a.editor(editor::Msg::Cursor {
        row: usize::MAX,
        col: usize::MAX,
    });
    typ(&mut a, " New");
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Enter);
    let before = (
        query::docs(&a).writer().editor().text(),
        query::docs(&a).writer().editor().row,
        query::docs(&a).writer().editor().col,
    );
    // The pause of the autosave starts at the last typed key.
    a.pass(Duration::from_secs(2));
    assert!(
        fs::read_to_string(root.join(NOTE))
            .unwrap()
            .contains(" New"),
        "saved"
    );
    a.look();
    let after = (
        query::docs(&a).writer().editor().text(),
        query::docs(&a).writer().editor().row,
        query::docs(&a).writer().editor().col,
    );
    assert_eq!(after, before);
    let _ = fs::remove_dir_all(&root);
}

// NOTE-18, NOTE-25, PANES: alt-a adds to the chat, alt-s says it here, alt-b opens the file tree, in
// read mode and in write mode.
#[tokio::test]
async fn alt_a_s_b_work_in_read_and_write_mode() {
    let root = repo("flow-alt-keys", &files());
    for write in [false, true] {
        let mut a = app(&root);
        draw(&mut a, 120, 30);
        let at = fit::shown(&a, editor::Pass::Front)
            .text
            .iter()
            .position(|r| r.starts_with("The first"))
            .unwrap();
        a.reader(read::Msg::Place { row: at, col: 0 });
        if write {
            key(&mut a, KeyCode::Char('i'));
            draw(&mut a, 120, 30);
        }
        let mode = query::docs(&a).writer().mode();
        alt(&mut a, 'a');
        assert!(
            info::composer(&a)
                .chips()
                .last()
                .is_some_and(|c| c.label.contains("The first")),
            "alt-a, write {write}"
        );
        a.composer(ComposerMsg::ClearChips);
        a.composer(ComposerMsg::TakeText);
        a.focus_on(Focus::Note);
        alt(&mut a, 's');
        assert!(
            query::docs(&a).writer().say().is_some()
                && info::composer(&a)
                    .input()
                    .text()
                    .starts_with("⟦write here :"),
            "alt-s, write {write}"
        );
        a.editor(editor::Msg::EndSay);
        a.composer(ComposerMsg::TakeText);
        a.focus_on(Focus::Note);
        let tree = query::state(&a).tree;
        alt(&mut a, 'b');
        assert_ne!(query::state(&a).tree, tree, "alt-b, write {write}");
        assert_eq!(
            query::docs(&a).writer().mode(),
            if write { Mode::Write } else { mode }
        );
    }
    let _ = fs::remove_dir_all(&root);
}

// NOTE-32: in write mode the rows wrap as in read mode, the cursor row too: it shows the source of
// its own words, and the rows around it stay.
#[tokio::test]
async fn the_cursor_row_keeps_its_words() {
    let rel = "docs/notes/2026-11-12-wrap.md";
    let long = "# Wrap\n\nA zendo is the hall where Zen practitioners sit for zazen, seated meditation.\nDeep thinking about the **architecture** of a project feels much the same: you sit\nwith a problem until it settles. zendo is a minimal, distraction-free place for\nthat work.\n";
    let root = repo("flow-cursor-row", &[(rel, long)]);
    let mut a = app(&root);
    let read = draw(&mut a, 100, 30);
    let at = fit::shown(&a, editor::Pass::Front)
        .text
        .iter()
        .position(|r| r.contains("architecture"))
        .unwrap();
    a.reader(read::Msg::Place { row: at, col: 0 });
    key(&mut a, KeyCode::Char('i'));
    let write = draw(&mut a, 100, 30);
    let body = |s: &Vec<String>| {
        s[..s.len() - 2]
            .iter()
            .map(|l| l.trim_end().to_string())
            .collect::<Vec<_>>()
    };
    let (read, write) = (body(&read), body(&write));
    let diff: Vec<usize> = (0..read.len()).filter(|i| read[*i] != write[*i]).collect();
    assert_eq!(
        diff.len(),
        1,
        "only the cursor row differs:\n{read:#?}\n{write:#?}"
    );
    let row = diff[0];
    assert!(write[row].contains("**architecture**"), "{}", write[row]);
    assert_eq!(
        write[row].replace("**", "").trim(),
        read[row].trim(),
        "the same words on the row"
    );
    let y = query::docs(&a).writer().reader().cursor_y();
    key(&mut a, KeyCode::Down);
    draw(&mut a, 100, 30);
    assert_eq!(
        query::docs(&a).writer().reader().cursor_y(),
        y + 1,
        "down goes to the next row of the paragraph"
    );
    key(&mut a, KeyCode::Up);
    draw(&mut a, 100, 30);
    assert_eq!(query::docs(&a).writer().reader().cursor_y(), y);
    let _ = fs::remove_dir_all(&root);
}

// NOTE-17: in write mode, `select_up` selects from where the cursor was.
#[tokio::test]
async fn select_up_starts_where_the_cursor_was() {
    let root = repo(
        "flow-select-up",
        &[(
            NOTE,
            "# Idea\n\nThe first long line of it.\n\nThe second long line of it.\n",
        )],
    );
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let at = fit::shown(&a, editor::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The second"))
        .unwrap();
    a.reader(read::Msg::Place { row: at, col: 0 });
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    (0..10).for_each(|_| key(&mut a, KeyCode::Right));
    let start = (
        query::docs(&a).writer().editor().row,
        query::docs(&a).writer().editor().col,
    );
    draw(&mut a, 120, 30);
    a.on_key(KeyEvent::new(KeyCode::Up, KeyModifiers::SHIFT));
    assert_eq!(
        query::docs(&a).writer().editor().anchor,
        Some(start),
        "the selection starts where the cursor was"
    );
    assert_ne!(
        (
            query::docs(&a).writer().editor().row,
            query::docs(&a).writer().editor().col
        ),
        start,
        "the cursor moved up"
    );
    let _ = fs::remove_dir_all(&root);
}

// NOTE-32: in write mode, up and down keep the column of the cursor through a shorter row and back.
#[tokio::test]
async fn the_cursor_keeps_its_column_through_a_short_row() {
    let root = repo(
        "flow-column",
        &[(
            NOTE,
            "# Idea\n\nThe first long line of it.\n\nx\n\nThe third long line of it.\n",
        )],
    );
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let at = fit::shown(&a, editor::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(read::Msg::Place { row: at, col: 0 });
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    (0..10).for_each(|_| key(&mut a, KeyCode::Right));
    let (row, col) = (
        query::docs(&a).writer().editor().row,
        query::docs(&a).writer().editor().col,
    );
    for _ in 0..4 {
        draw(&mut a, 120, 30);
        key(&mut a, KeyCode::Down);
    }
    assert_eq!(
        (
            query::docs(&a).writer().editor().row,
            query::docs(&a).writer().editor().col
        ),
        (row + 4, col),
        "{:?}",
        query::docs(&a).writer().editor().lines
    );
    let _ = fs::remove_dir_all(&root);
}
