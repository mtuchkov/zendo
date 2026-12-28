//! A selection that starts in a table with box borders keeps to the columns (PANES-34): the keys of
//! read mode and the mouse.
use crate::common;
use common::{app, draw, key, repo};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use zendo::core::app::Focus;
use zendo::core::app::fit;
use zendo::core::app::query;
use zendo::core::docs;
use zendo::core::shared::read_place;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver;

const NOTE: &str = "docs/notes/2026-11-13-table.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            NOTE,
            "# Table\n\nBefore the table.\n\n| Field | What to enter |\n|---|---|\n| Name | keep it |\n| Branch | main |\n| Path | the folder |\n\nAfter.\n",
        ),
        ("docs/zendo/zendo.md", "# Zendo\n"),
    ]
}

fn mouse(a: &mut Driver, kind: MouseEventKind, x: usize, y: usize) {
    a.on_mouse(MouseEvent {
        kind,
        column: x as u16,
        row: y as u16,
        modifiers: KeyModifiers::NONE,
    });
}

// PANES-34: `v`, a move down, `y`: only the cells of the column.
#[test]
fn the_keys_of_read_mode_select_in_a_column() {
    let root = repo("table-keys", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let row = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.contains("keep it"))
        .expect("the table row");
    let col = common::shown(&a, read_place::Pass::Front).text[row]
        .chars()
        .position(|c| c == 'k')
        .unwrap();
    a.reader(docs::Msg::read_place(row, col));
    key(&mut a, KeyCode::Char('v'));
    key(&mut a, KeyCode::Char('j'));
    key(&mut a, KeyCode::Char('j'));
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('y'));
    let clip = a.clip().unwrap_or_default().to_string();
    assert_eq!(clip, "keep it\nmain\nt");
    assert!(!clip.contains("Branch") && !clip.contains('│'), "{clip:?}");
    let _ = fs::remove_dir_all(&root);
}

// PANES-34: a drag that starts in a cell copies only the cells of its column.
#[test]
fn a_drag_in_a_table_copies_the_column() {
    let root = repo("table-mouse", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let y = screen
        .iter()
        .position(|r| r.contains("keep it"))
        .expect("the table row");
    let x = screen[y].chars().take_while(|c| *c != 'k').count();
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        x + 3,
        y + 2,
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 3, y + 2);
    draw(&mut a, 120, 30);
    assert_eq!(a.clip(), Some("keep it\nmain\nthe"));
    let _ = fs::remove_dir_all(&root);
}

// PANES-34: a drag that starts before the table goes line by line, the borders too.
#[test]
fn a_drag_from_before_a_table_goes_line_by_line() {
    let root = repo("table-before", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let y = screen
        .iter()
        .position(|r| r.contains("Before the table"))
        .expect("the text");
    let x = screen[y].chars().take_while(|c| *c != 'B').count();
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        x + 6,
        y + 3,
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 6, y + 3);
    draw(&mut a, 120, 30);
    let clip = a.clip().unwrap_or_default().to_string();
    assert!(
        clip.starts_with("Before the table.") && clip.contains('┌') && clip.contains("│ Field"),
        "{clip:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-42: the selection keys stop at the edge of the cell; a held key stays there, and two quick
// presses go on to the next cell.
#[test]
fn the_keys_stop_at_the_edge_of_a_cell_and_two_quick_presses_go_on() {
    let root = repo("table-soft", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let row = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.contains("keep it"))
        .expect("the table row");
    let col = common::shown(&a, read_place::Pass::Front).text[row]
        .chars()
        .position(|c| c == 'N')
        .unwrap();
    a.reader(docs::Msg::read_place(row, col));
    key(&mut a, KeyCode::Char('v'));
    // The presses of a held key come at one time on the clock of the driver: each one stops again.
    let held = a.now().instant;
    for _ in 0..12 {
        a.input_at(held);
        key(&mut a, KeyCode::Char('l'));
    }
    let one = query::docs(&a)
        .read_table_cols(fit::shown_key(&a, read_place::Pass::Front))
        .expect("a selection in the table");
    let row =
        common::shown(&a, read_place::Pass::Front).text[query::docs(&a).read_cursor().0].clone();
    assert_eq!(
        row.chars().nth(query::docs(&a).read_cursor().1 + 1),
        Some('│'),
        "the cursor stops before the line: {row}"
    );
    // A second press 150 ms after the stop, between the repeat of a held key and the end of a
    // quick press.
    a.input_at(held + Duration::from_millis(150));
    key(&mut a, KeyCode::Char('l'));
    let two = query::docs(&a)
        .read_table_cols(fit::shown_key(&a, read_place::Pass::Front))
        .expect("a selection in the table");
    assert!(
        two.unwrap().1 > one.unwrap().1,
        "the next column: {one:?} {two:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

fn mouse_with(a: &mut Driver, kind: MouseEventKind, x: usize, y: usize, modifiers: KeyModifiers) {
    a.on_mouse(MouseEvent {
        kind,
        column: x as u16,
        row: y as u16,
        modifiers,
    });
}

// PANES-45: while the mouse selects, the status bar says MOUSE SELECTION and names the release keys.
// PANES-44: alt at the release puts the selection into the chat input as a chip, not on the clipboard.
#[tokio::test]
async fn alt_and_a_drag_put_the_selection_into_the_chat() {
    let root = repo("table-alt", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 140, 30);
    let y = screen
        .iter()
        .position(|r| r.contains("Before the table"))
        .expect("the text");
    let x = screen[y].chars().take_while(|c| *c != 'B').count();
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 9, y);
    let screen = draw(&mut a, 140, 30);
    let bar = screen
        .iter()
        .rev()
        .find(|r| r.contains("MOUSE SELECTION"))
        .unwrap_or_else(|| panic!("{screen:#?}"));
    assert!(
        bar.contains("alt-release to chat") && bar.contains("ctrl whole lines"),
        "{bar}"
    );
    mouse_with(
        &mut a,
        MouseEventKind::Up(MouseButton::Left),
        x + 9,
        y,
        KeyModifiers::ALT,
    );
    draw(&mut a, 140, 30);
    assert_eq!(a.clip(), None, "not on the clipboard");
    let label = common::input::chips(&a).pop().expect("a chip");
    assert!(label.contains("Before the"), "{label}");
    let ctx = common::input::chip_text(&a, &label).unwrap_or_default();
    assert!(ctx.contains(NOTE) && ctx.contains("> Before the"), "{ctx}");
    assert!(
        query::agent(&a).chat_shown() && query::focus(&a) == Focus::Claude,
        "the focus goes to the input"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-48, PANES-44 (issue #107): alt and a drag over two rows of a table make a chip whose
// window shows each row on a line of its own, with a gap between its cells.
#[tokio::test]
async fn the_chip_window_of_a_table_shows_its_rows_and_cells() {
    let root = repo("table-chip-window", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 140, 30);
    let at = |row: &str, t: &str| {
        let y = screen
            .iter()
            .position(|r| r.contains(row))
            .expect("the table row");
        let x = screen[y][..screen[y].find(t).expect("the cell")]
            .chars()
            .count();
        (x, y)
    };
    let ((x, y), (x2, y2)) = (at("Name", "Name"), at("Branch", "main"));
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x2 + 3, y2);
    mouse_with(
        &mut a,
        MouseEventKind::Up(MouseButton::Left),
        x2 + 3,
        y2,
        KeyModifiers::ALT,
    );
    draw(&mut a, 140, 30);
    let (r, _) = a.screen().chip_rects()[0].clone();
    let (cx, cy) = (usize::from(r.x) + 1, usize::from(r.y));
    // The two clicks are a double-click on a stopped clock, also on a busy machine.
    a.freeze();
    for _ in 0..2 {
        mouse(&mut a, MouseEventKind::Down(MouseButton::Left), cx, cy);
        mouse(&mut a, MouseEventKind::Up(MouseButton::Left), cx, cy);
    }
    let screen = draw(&mut a, 140, 30);
    let v = a.screen().chip_view_rect().expect("the chip window");
    let rows: Vec<String> = screen[usize::from(v.y)..usize::from(v.bottom())]
        .iter()
        .map(|r| {
            r.chars()
                .skip(usize::from(v.x))
                .take(usize::from(v.width))
                .collect()
        })
        .collect();
    assert!(
        rows.iter().any(|r| r.contains("Name    keep it")),
        "{rows:#?}"
    );
    assert!(rows.iter().any(|r| r.contains("Branch  main")), "{rows:#?}");
    let _ = fs::remove_dir_all(&root);
}

// PANES-43, NOTE-6: `copy` right after a drag with ctrl in a table copies the whole lines that the
// release copied, not the cells of a column.
#[test]
fn copy_after_a_drag_with_ctrl_in_a_table_copies_what_the_release_copied() {
    let root = repo("table-ctrl-copy", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let y = screen
        .iter()
        .position(|r| r.contains("keep it"))
        .expect("the table row");
    let x = screen[y].chars().take_while(|c| *c != 'k').count();
    let mut ctrl = |kind, x: usize, y: usize| {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: y as u16,
            modifiers: KeyModifiers::CONTROL,
        });
    };
    ctrl(MouseEventKind::Down(MouseButton::Left), x, y);
    ctrl(MouseEventKind::Drag(MouseButton::Left), x + 3, y + 2);
    ctrl(MouseEventKind::Up(MouseButton::Left), x + 3, y + 2);
    draw(&mut a, 120, 30);
    let released = a.take_clip().expect("the release copies");
    assert!(released.contains("Branch"), "whole lines: {released:?}");
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(a.take_clip(), Some(released));
    let _ = fs::remove_dir_all(&root);
}

// PANES-34, NOTE-6: a drag upward from a cell of the second column to right of the text of a row
// above copies only the cells of that column, and `copy` right after it copies the same.
#[test]
fn a_drag_up_to_right_of_a_row_in_a_table_keeps_to_the_column() {
    let root = repo("table-up-padding", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let y = screen
        .iter()
        .position(|r| r.contains("Branch"))
        .expect("the table row");
    let x = screen[y]
        .find("main")
        .map(|i| screen[y][..i].chars().count())
        .unwrap();
    let past = screen[y - 1].trim_end().chars().count() + 2;
    assert!(screen[y - 1].contains("keep it"), "{screen:#?}");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), past, y - 1);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), past, y - 1);
    draw(&mut a, 120, 30);
    let released = a.take_clip().expect("the release copies");
    assert!(
        !released.contains("Branch") && !released.contains("Name"),
        "{released:?}"
    );
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(a.take_clip(), Some(released));
    let _ = fs::remove_dir_all(&root);
}

/// A drag from the `k` of `keep it` in the table to the row `y + by` of the screen, outside the
/// table, and the release.
fn drag_out_of_the_table(name: &str, by: isize) -> (PathBuf, Driver) {
    let root = repo(name, &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let y = screen
        .iter()
        .position(|r| r.contains("keep it"))
        .expect("the table row");
    let x = screen[y].chars().take_while(|c| *c != 'k').count();
    let to = y.checked_add_signed(by).unwrap();
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), 2, to);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), 2, to);
    draw(&mut a, 120, 30);
    (root, a)
}

// PANES-41, NOTE-18: `add_to_chat` right after a drag from a cell of a table to below it adds the
// cells of the column, and names the source lines of those rows only, not of the text below.
#[tokio::test]
async fn add_to_chat_after_a_drag_out_of_a_table_names_the_rows_of_the_table() {
    let (root, mut a) = drag_out_of_the_table("table-out-add", 5);
    a.on_key(KeyEvent::new(KeyCode::Char('+'), KeyModifiers::SHIFT));
    let label = common::input::chips(&a).pop().expect("a chip");
    let chip = common::input::chip_text(&a, &label).unwrap_or_default();
    assert!(
        chip.contains("> keep it") && !chip.contains("After"),
        "{chip}"
    );
    assert!(chip.contains("(about lines 7–9)"), "{chip}");
    let _ = fs::remove_dir_all(&root);
}

// PANES-41, NOTE-26: `say` right after a drag from a cell of a table to above it puts its mark in
// the table, not in the paragraph above the table.
#[tokio::test]
async fn say_after_a_drag_out_of_a_table_marks_the_table() {
    let (root, mut a) = drag_out_of_the_table("table-out-say", -5);
    a.on_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::ALT));
    let label = common::input::chips(&a).pop().expect("a chip");
    let line: usize = label
        .rsplit(':')
        .next()
        .and_then(|n| n.trim_matches(|c: char| !c.is_ascii_digit()).parse().ok())
        .expect("the line of the mark");
    assert!(label.contains("rewrite this"), "{label}");
    assert!((5..=9).contains(&line), "the mark in the table: {label}");
    let _ = fs::remove_dir_all(&root);
}
