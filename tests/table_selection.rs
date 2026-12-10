//! A selection that starts in a table with box borders keeps to the columns (PANES-34): the keys of
//! read mode and the mouse.

mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind, KeyModifiers};

const NOTE: &str = "docs/notes/2026-11-13-table.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        (NOTE, "# Table\n\nBefore the table.\n\n| Field | What to enter |\n|---|---|\n| Name | keep it |\n| Branch | main |\n| Path | the folder |\n\nAfter.\n"),
        ("docs/zendo/zendo.md", "# Zendo\n"),
    ]
}

fn mouse(a: &mut zendo::runtime::Driver, kind: MouseEventKind, x: usize, y: usize) {
    a.on_mouse(MouseEvent { kind, column: x as u16, row: y as u16, modifiers: KeyModifiers::NONE });
}

// PANES-34: `v`, a move down, `y`: only the cells of the column.
#[test]
fn the_keys_of_read_mode_select_in_a_column() {
    let root = repo("table-keys", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let row = zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).text.iter().position(|r| r.contains("keep it")).expect("the table row");
    let col = zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).text[row].chars().position(|c| c == 'k').unwrap();
    a.reader(zendo::core::editor::read::Msg::Place { row, col });
    key(&mut a, KeyCode::Char('v'));
    key(&mut a, KeyCode::Char('j'));
    key(&mut a, KeyCode::Char('j'));
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('y'));
    let clip = a.clip().unwrap_or_default().to_string();
    assert_eq!(clip, "keep it\nmain\nt");
    assert!(!clip.contains("Branch") && !clip.contains('│'), "{clip:?}");
    let _ = std::fs::remove_dir_all(&root);
}

// PANES-34: a drag that starts in a cell copies only the cells of its column.
#[test]
fn a_drag_in_a_table_copies_the_column() {
    let root = repo("table-mouse", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let y = screen.iter().position(|r| r.contains("keep it")).expect("the table row");
    let x = screen[y].chars().take_while(|c| *c != 'k').count();
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 3, y + 2);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 3, y + 2);
    draw(&mut a, 120, 30);
    assert_eq!(a.clip(), Some("keep it\nmain\nthe"));
    let _ = std::fs::remove_dir_all(&root);
}

// CLAUDE-48, PANES-44 (issue #107): alt and a drag over two rows of a table make a chip whose
// window shows each row on a line of its own, with a gap between its cells.
#[tokio::test]
async fn the_chip_window_of_a_table_shows_its_rows_and_cells() {
    let root = repo("table-chip-window", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 140, 30);
    let at = |row: &str, t: &str| {
        let y = screen.iter().position(|r| r.contains(row)).expect("the table row");
        (screen[y][..screen[y].find(t).expect("the cell")].chars().count(), y)
    };
    let ((x, y), (x2, y2)) = (at("Name", "Name"), at("Branch", "main"));
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x2 + 3, y2);
    mouse_with(&mut a, MouseEventKind::Up(MouseButton::Left), x2 + 3, y2, KeyModifiers::ALT);
    draw(&mut a, 140, 30);
    let (r, _) = a.screen().chip_rects()[0].clone();
    for _ in 0..2 {
        mouse(&mut a, MouseEventKind::Down(MouseButton::Left), usize::from(r.x) + 1, usize::from(r.y));
        mouse(&mut a, MouseEventKind::Up(MouseButton::Left), usize::from(r.x) + 1, usize::from(r.y));
    }
    let screen = draw(&mut a, 140, 30);
    let v = a.screen().chip_view_rect().expect("the chip window");
    let rows: Vec<String> = screen[usize::from(v.y)..usize::from(v.bottom())].iter().map(|r| r.chars().skip(usize::from(v.x)).take(usize::from(v.width)).collect()).collect();
    assert!(rows.iter().any(|r| r.contains("Name    keep it")), "{rows:#?}");
    assert!(rows.iter().any(|r| r.contains("Branch  main")), "{rows:#?}");
    let _ = std::fs::remove_dir_all(&root);
}

// PANES-34: a drag that starts before the table goes line by line, the borders too.
#[test]
fn a_drag_from_before_a_table_goes_line_by_line() {
    let root = repo("table-before", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let y = screen.iter().position(|r| r.contains("Before the table")).expect("the text");
    let x = screen[y].chars().take_while(|c| *c != 'B').count();
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 6, y + 3);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 6, y + 3);
    draw(&mut a, 120, 30);
    let clip = a.clip().unwrap_or_default().to_string();
    assert!(clip.starts_with("Before the table.") && clip.contains('┌') && clip.contains("│ Field"), "{clip:?}");
    let _ = std::fs::remove_dir_all(&root);
}

// PANES-42: the selection keys stop at the edge of the cell; a held key stays there, and two quick
// presses go on to the next cell.
#[test]
fn the_keys_stop_at_the_edge_of_a_cell_and_two_quick_presses_go_on() {
    let root = repo("table-soft", &files());
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let row = zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).text.iter().position(|r| r.contains("keep it")).expect("the table row");
    let col = zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).text[row].chars().position(|c| c == 'N').unwrap();
    a.reader(zendo::core::editor::read::Msg::Place { row, col });
    key(&mut a, KeyCode::Char('v'));
    for _ in 0..12 {
        key(&mut a, KeyCode::Char('l'));
    }
    let one = a.docs.writer().view().table(&zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).text).expect("a selection in the table").cols;
    let row = zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).text[a.docs.writer().view().row()].clone();
    assert_eq!(row.chars().nth(a.docs.writer().view().col() + 1), Some('│'), "the cursor stops before the line: {row}");
    std::thread::sleep(std::time::Duration::from_millis(150));
    key(&mut a, KeyCode::Char('l'));
    let two = a.docs.writer().view().table(&zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).text).expect("a selection in the table").cols;
    assert!(two.unwrap().1 > one.unwrap().1, "the next column: {one:?} {two:?}");
    let _ = std::fs::remove_dir_all(&root);
}

fn mouse_with(a: &mut zendo::runtime::Driver, kind: MouseEventKind, x: usize, y: usize, modifiers: KeyModifiers) {
    a.on_mouse(MouseEvent { kind, column: x as u16, row: y as u16, modifiers });
}

// PANES-45: while the mouse selects, the status bar says MOUSE SELECTION and names the release keys.
// PANES-44: alt at the release puts the selection into the chat input as a chip, not on the clipboard.
#[tokio::test]
async fn alt_and_a_drag_put_the_selection_into_the_chat() {
    let root = repo("table-alt", &files());
    let mut a = app(&root);
    let screen = draw(&mut a, 140, 30);
    let y = screen.iter().position(|r| r.contains("Before the table")).expect("the text");
    let x = screen[y].chars().take_while(|c| *c != 'B').count();
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 9, y);
    let screen = draw(&mut a, 140, 30);
    let bar = screen.iter().rev().find(|r| r.contains("MOUSE SELECTION")).unwrap_or_else(|| panic!("{screen:#?}"));
    assert!(bar.contains("alt-release to chat") && bar.contains("ctrl whole lines"), "{bar}");
    mouse_with(&mut a, MouseEventKind::Up(MouseButton::Left), x + 9, y, KeyModifiers::ALT);
    draw(&mut a, 140, 30);
    assert_eq!(a.clip(), None, "not on the clipboard");
    let chip = zendo::core::app::info::composer(&a).chips().last().expect("a chip");
    assert!(chip.label.contains("Before the"), "{}", chip.label);
    let ctx = chip.context.clone().unwrap_or_default();
    assert!(ctx.contains(NOTE) && ctx.contains("> Before the"), "{ctx}");
    assert!(a.agent.view().shown() && a.focus == zendo::core::app::Focus::Claude, "the focus goes to the input");
    let _ = std::fs::remove_dir_all(&root);
}
