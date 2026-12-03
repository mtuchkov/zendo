//! Jumps inside a document (docs/zendo/panes/jumps.md): a link to a place of the open document
//! moves the cursor there, and a back button at that line, or `alt-left`, leads back.
mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::{Path, PathBuf};
use zendo::app::{App, Focus};

/// A repository of this test in the folder of the tests, without what an earlier run left.
fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("jumps-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    make_repo(&d);
    let filler: String = (1..=40).map(|i| format!("filler line {i}\n\n")).collect();
    let a = format!("# A\n\n## Intro\n\nsee [the assignment](#assignment) here\n\n{filler}## Assignment\n\nback to [the intro](#intro) now\n\nand [nothing](#nothing)\n");
    for (p, text) in [("docs/a.md", a.as_str()), ("docs/b.md", "# B\n\nsee [it](a.md#assignment)\n")] {
        std::fs::create_dir_all(d.join(p).parent().unwrap()).unwrap();
        std::fs::write(d.join(p), text).unwrap();
    }
    d
}

fn on(root: &Path, doc: &str) -> App {
    let mut a = app(root);
    a.open_file(root.join(doc));
    a.focus = Focus::Note;
    a.tick();
    draw(&mut a, 120, 30);
    a
}

fn click_at(a: &mut App, (x, y): (u16, u16), modifiers: KeyModifiers) {
    for kind in [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left)] {
        a.on_mouse(MouseEvent { kind, column: x, row: y, modifiers });
    }
    a.tick();
}

/// A ctrl-click on the char `at` of `text` on the screen.
fn ctrl_click(a: &mut App, text: &str, at: usize) {
    let rows = draw(a, 120, 30);
    let y = rows.iter().position(|r| r.contains(text)).unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    click_at(a, (x as u16, y as u16), KeyModifiers::CONTROL);
}

/// The text of the row of the read cursor.
fn cursor_row(a: &mut App) -> String {
    draw(a, 120, 30);
    a.frame.read_text()[a.reader.row()].trim().to_string()
}

/// The place of `↩` on the screen and the text of its row.
fn button(a: &mut App) -> Option<((u16, u16), String)> {
    let rows = draw(a, 120, 30);
    let y = rows.iter().position(|r| r.contains('↩'))?;
    let x = rows[y][..rows[y].find('↩').unwrap()].chars().count();
    Some(((x as u16, y as u16), rows[y].clone()))
}

fn alt_left(a: &mut App) {
    a.on_key(KeyEvent::new(KeyCode::Left, KeyModifiers::ALT));
    a.tick();
}

// JUMP-1, JUMP-2: a link to a heading of the open document moves the cursor there in the same tab;
// the back button at that line leads back and goes away.
#[tokio::test]
async fn a_link_inside_the_document_jumps_and_the_button_leads_back() {
    let root = scratch("button");
    let mut a = on(&root, "docs/a.md");
    ctrl_click(&mut a, "the assignment", 3);
    assert!(a.files.current().unwrap().ends_with("docs/a.md"));
    assert_eq!(a.tabs().map(|t| t.docs.len()), Some(1), "no new tab");
    assert_eq!(cursor_row(&mut a), "Assignment");
    let (at, row) = button(&mut a).expect("the back button");
    assert!(row.contains("Assignment"), "at the line of the jump: {row}");
    click_at(&mut a, at, KeyModifiers::NONE);
    assert!(cursor_row(&mut a).contains("see the assignment here"), "{}", cursor_row(&mut a));
    assert!(button(&mut a).is_none(), "the button goes away");
    let _ = std::fs::remove_dir_all(&root);
}

// JUMP-4: jumps go back one at a time with `alt-left`.
#[tokio::test]
async fn jumps_go_back_one_at_a_time() {
    let root = scratch("stack");
    let mut a = on(&root, "docs/a.md");
    ctrl_click(&mut a, "the assignment", 3);
    ctrl_click(&mut a, "the intro", 3);
    assert_eq!(cursor_row(&mut a), "Intro");
    alt_left(&mut a);
    assert!(cursor_row(&mut a).contains("back to the intro"));
    alt_left(&mut a);
    assert!(cursor_row(&mut a).contains("see the assignment"));
    alt_left(&mut a);
    assert!(cursor_row(&mut a).contains("see the assignment"), "no more jumps");
    let _ = std::fs::remove_dir_all(&root);
}

// JUMP-3: a heading of another document opens in its tab at the heading, without a back button;
// a heading that does not exist is said (LINK-11).
#[tokio::test]
async fn a_heading_of_another_document_opens_at_the_heading() {
    let root = scratch("other");
    let mut a = on(&root, "docs/b.md");
    ctrl_click(&mut a, "it", 0);
    assert!(a.files.current().unwrap().ends_with("docs/a.md"));
    assert_eq!(cursor_row(&mut a), "Assignment");
    assert!(button(&mut a).is_none());
    ctrl_click(&mut a, "nothing", 2);
    assert!(a.flash.as_ref().is_some_and(|f| f.0.contains("#nothing is not found")));
    let _ = std::fs::remove_dir_all(&root);
}
