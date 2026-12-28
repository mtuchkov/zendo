//! A selection that starts in a table with box borders keeps to the columns (PANES-34): the keys of
//! read mode and the mouse.
use crate::common;
use common::{app, draw, key, repo};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use std::fs;
use std::time::Duration;
use zendo::core::app::Focus;
use zendo::core::app::fit;
use zendo::core::app::query;
use zendo::core::docs;
use zendo::core::shared::read_place;
use zendo::keys::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver;
use zendo::text::select::Region;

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

/// The cell `text` on the screen: its column and its row.
fn cell_at(screen: &[String], text: &str) -> (usize, usize) {
    let y = screen
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text} on the screen: {screen:#?}"));
    (
        screen[y][..screen[y].find(text).unwrap()].chars().count(),
        y,
    )
}

/// One frame of 120 by 30: its rows, and its cells with their colors.
fn frame(a: &mut Driver) -> (Vec<String>, Buffer) {
    let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let rows = (0..30)
        .map(|y| (0..120).map(|x| buf[(x, y)].symbol().to_string()).collect())
        .collect();
    (rows, buf)
}

/// The way of a drag from the column and the row of its press to the column and the row of its
/// end.
type To = fn(usize, usize) -> (usize, usize);

/// The ways of a drag from a cell down past the table.
const WAYS: [(&str, To); 4] = [
    ("below", |x, y| (x, y + 3)),
    ("status bar", |x, _| (x, 29)),
    ("left of the panel", |_, y| (0, y + 4)),
    ("right of the table", |_, y| (119, y + 4)),
];

/// A drag from `b1` of `note` the way `to`, with three steps down first or with one move: during
/// the drag `b2` is lit as `b1` is and `a2` is not, and the release copies the column.
fn drag_from_b1(note: &str, way: &str, to: To, steps: bool) {
    let root = repo("table-past", &[(NOTE, note)]);
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let (x, y) = cell_at(&screen, "b1");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    let (pressed, _) = frame(&mut a);
    assert_eq!(
        cell_at(&pressed, "b1"),
        (x, y),
        "{way}: the press moves no text"
    );
    for step in (1..=3).filter(|_| steps) {
        mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x, y + step);
    }
    let (tx, ty) = to(x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), tx, ty);
    let (shown, buf) = frame(&mut a);
    let bg = |(x, y): (usize, usize)| buf[(x as u16, y as u16)].bg;
    let (b2, a2) = (cell_at(&shown, "b2"), cell_at(&shown, "a2"));
    assert_eq!(bg(b2), bg((x, y)), "{way}: b2 is lit as b1 is");
    assert_ne!(bg(a2), bg((x, y)), "{way}: a2 is not lit");
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), tx, ty);
    draw(&mut a, 120, 30);
    assert_eq!(a.clip(), Some("b1\nb2"), "{way}, steps: {steps}");
    let _ = fs::remove_dir_all(&root);
}

// PANES-34, PANES-41 (issue #91): a drag from a cell down past the table, to a row below it, onto
// the status bar, left of the panel or right of the table, selects and copies the column of the
// start to the end of the table, without the borders.
#[test]
fn a_drag_from_a_cell_down_past_the_table_takes_its_column() {
    let note = "# Small\n\n| a | b |\n|---|---|\n| a1 | b1 |\n| a2 | b2 |\n";
    for ((way, to), steps) in WAYS.into_iter().flat_map(|w| [(w, true), (w, false)]) {
        drag_from_b1(note, way, to, steps);
    }
}

// PANES-73, PANES-34, PANES-41 (issue #91): `b1` is on the row above the last row of the view, `b2`
// on the last row, and the note goes on below: the press does not scroll the view, and the drag
// takes the column. A drag in the note has no edge scroll, so `b2` has to be on the screen.
#[test]
fn a_drag_from_a_cell_on_the_last_rows_of_the_view_takes_its_column() {
    let lines = (1..=9).map(|i| format!("Line {i} of text.\n\n"));
    let after = (1..=20).map(|i| format!("After {i}.\n\n"));
    let note = format!(
        "# Bottom\n\n{}| a | b |\n|---|---|\n| a1 | b1 |\n| a2 | b2 |\n\n{}",
        lines.collect::<String>(),
        after.collect::<String>()
    );
    for ((way, to), steps) in WAYS.into_iter().flat_map(|w| [(w, true), (w, false)]) {
        drag_from_b1(&note, way, to, steps);
    }
}

// PANES-73 (issue #91): a drag along a row of text on the last row of the view copies the text
// under the pointer: the press does not scroll the view.
#[test]
fn a_drag_on_the_last_row_of_the_view_copies_the_text_under_it() {
    let lines: String = (1..=60).map(|i| format!("Line {i} of text.\n\n")).collect();
    let root = repo("table-last-row", &[(NOTE, &format!("# Plain\n\n{lines}"))]);
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let y = screen
        .iter()
        .rposition(|r| r.contains("Line "))
        .expect("a row of text");
    let x = screen[y][..screen[y].find("Line ").unwrap()]
        .chars()
        .count();
    let under: String = screen[y].chars().skip(x).take(7).collect();
    // A frame after each event, as the terminal draws them: the copy reads the last one.
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    draw(&mut a, 120, 30);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 6, y);
    draw(&mut a, 120, 30);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 6, y);
    draw(&mut a, 120, 30);
    assert_eq!(a.clip(), Some(under.as_str()), "{screen:#?}");
    let _ = fs::remove_dir_all(&root);
}

/// The note of a table whose `b2` is on the last row of the view of 120 by 30, with more rows
/// below it.
fn table_on_the_last_rows() -> String {
    let lines = (1..=9).map(|i| format!("Line {i} of text.\n\n"));
    let after = (1..=20).map(|i| format!("After {i}.\n\n"));
    format!(
        "# Bottom\n\n{}| a | b |\n|---|---|\n| a1 | b1 |\n| a2 | b2 |\n\n{}",
        lines.collect::<String>(),
        after.collect::<String>()
    )
}

/// A drag from `from` to `to`, a frame after each event: the rows of the frame during the drag.
fn drag_with_frames(a: &mut Driver, from: (usize, usize), to: (usize, usize)) -> Vec<String> {
    mouse(a, MouseEventKind::Down(MouseButton::Left), from.0, from.1);
    draw(a, 120, 30);
    mouse(a, MouseEventKind::Drag(MouseButton::Left), to.0, to.1);
    let (during, _) = frame(a);
    mouse(a, MouseEventKind::Up(MouseButton::Left), to.0, to.1);
    draw(a, 120, 30);
    during
}

// PANES-13, PANES-41, PANES-45 (issue #91): a drag straight down past the view from a cell on its
// last row is a selection: the status bar names it, and the release copies the cell.
#[test]
fn a_drag_straight_past_the_bottom_from_a_cell_is_a_selection() {
    let root = repo("table-straight-cell", &[(NOTE, &table_on_the_last_rows())]);
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let (x, y) = cell_at(&screen, "b2");
    let during = drag_with_frames(&mut a, (x, y), (x, y + 2));
    assert!(
        during.iter().any(|r| r.contains("MOUSE SELECTION")),
        "the label: {during:#?}"
    );
    assert_eq!(a.clip(), Some("b2"));
    let _ = fs::remove_dir_all(&root);
}

// PANES-13, PANES-45 (issue #91): the same drag from plain text is no selection: no label, no copy
// and no selection after the release; a drag along the row after it still copies.
#[test]
fn a_drag_straight_past_the_bottom_from_plain_text_is_no_selection() {
    let lines: String = (1..=60).map(|i| format!("Line {i} of text.\n\n")).collect();
    let root = repo(
        "table-straight-plain",
        &[(NOTE, &format!("# Plain\n\n{lines}"))],
    );
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30);
    let y = screen
        .iter()
        .rposition(|r| r.contains("Line "))
        .expect("a row of text");
    let x = screen[y][..screen[y].find("Line ").unwrap()]
        .chars()
        .count();
    let during = drag_with_frames(&mut a, (x + 2, y), (x + 2, y + 2));
    assert!(
        !during.iter().any(|r| r.contains("MOUSE SELECTION")),
        "no label: {during:#?}"
    );
    assert_eq!(a.clip(), None, "no copy");
    assert!(query::pointer(&a).selection().is_none(), "no selection");
    drag_with_frames(&mut a, (x, y), (x + 6, y));
    assert!(
        a.clip().is_some_and(|c| c.starts_with("Line")),
        "{:?}",
        a.clip()
    );
    let _ = fs::remove_dir_all(&root);
}

/// The text of the cells of `rows` whose background is `lit`, a row of the screen for each line.
fn lit_text(rows: &[String], buf: &Buffer, lit: Color) -> String {
    let lit_row = |(y, row): (usize, &String)| {
        let cells = row.chars().enumerate();
        let text: String = cells
            .filter(|&(x, _)| buf[(x as u16, y as u16)].bg == lit)
            .map(|(_, c)| c)
            .collect();
        Some(text.trim().to_string()).filter(|t| !t.is_empty())
    };
    let lines: Vec<String> = rows.iter().enumerate().filter_map(lit_row).collect();
    lines.join("\n")
}

// PANES-41 (issue #91): `b2` is on the first row of the view; a drag from `b3` up past the top of
// the view and left of the panel takes the column up to `b2`, and the copy is the text that the
// view lights.
#[test]
fn a_drag_up_past_the_top_left_of_the_panel_copies_what_is_lit() {
    let before: String = (1..=40).map(|i| format!("Line {i} of text.\n\n")).collect();
    let after: String = (1..=40).map(|i| format!("After {i}.\n\n")).collect();
    let table = "| a | b |\n|---|---|\n| a1 | b1 |\n| a2 | b2 |\n| a3 | b3 |\n| a4 | b4 |";
    let note = format!("# Top\n\n{before}{table}\n\n{after}");
    let root = repo("table-up-left", &[(NOTE, &note)]);
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    let b2 = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.contains("b2"))
        .expect("the row of b2");
    a.reader(docs::Msg::read_set_place(b2, b2, 0));
    let screen = draw(&mut a, 120, 30);
    let ((x, y), top) = (cell_at(&screen, "b3"), cell_at(&screen, "b2").1);
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    draw(&mut a, 120, 30);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), 0, top - 1);
    let (shown, buf) = frame(&mut a);
    // The rows above the status bar, whose badge has the color of a selection.
    let lit = lit_text(&shown[..28], &buf, buf[(x as u16, y as u16)].bg);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), 0, top - 1);
    draw(&mut a, 120, 30);
    assert_eq!(
        (a.clip(), lit.as_str()),
        (Some("b2\nb"), "b2\nb"),
        "{screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-41 (issue #91): in write mode the copy comes from the cells of the screen, which tell the
// core no cell of a table: a drag straight down past the view from a cell on its last row lights
// nothing and copies nothing, so the highlight agrees with the copy.
#[test]
fn a_drag_straight_past_the_bottom_in_write_mode_lights_and_copies_nothing() {
    let root = repo("table-straight-write", &[(NOTE, &table_on_the_last_rows())]);
    let mut a = app(&root);
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('i'));
    let (screen, before) = frame(&mut a);
    let (x, y) = cell_at(&screen, "b2");
    let (_, note) = a
        .screen()
        .regions()
        .into_iter()
        .find(|(r, _)| *r == Region::Note)
        .expect("the note");
    assert_eq!(
        usize::from(note.bottom()) - 1,
        y,
        "b2 on the last row: {screen:#?}"
    );
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    draw(&mut a, 120, 30);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x, y + 2);
    let (shown, buf) = frame(&mut a);
    let bg = |b: &Buffer| b[((x + 1) as u16, y as u16)].bg;
    assert_eq!(bg(&buf), bg(&before), "b2 is not lit: {shown:#?}");
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x, y + 2);
    draw(&mut a, 120, 30);
    assert_eq!(a.clip(), None, "no copy");
    let _ = fs::remove_dir_all(&root);
}
