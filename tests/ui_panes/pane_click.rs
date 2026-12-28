//! A click in a pane moves the focus and the keys there, as `tab` does (PANES-46); a click off a
//! panel that stands over the screen closes it, as `esc` does (PANES-47).
use crate::common;
use crate::common::docs_mode;
use common::{app, draw, key, repo};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use std::fs;
use std::path::PathBuf;
use zendo::core::agent;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, input, overlays};
use zendo::core::shared::read_place;
use zendo::keys::Pane;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;
use zendo::text::select::Region;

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

fn pane(a: &App, p: Focus) -> Rect {
    a.screen()
        .pane_rects()
        .iter()
        .find(|(f, _)| *f == p)
        .map(|(_, r)| *r)
        .expect("the pane is on the screen")
}

fn region(a: &App, want: Region) -> Rect {
    a.screen()
        .regions()
        .iter()
        .find(|(r, _)| *r == want)
        .map(|(_, r)| *r)
        .expect("the region is on the screen")
}

/// The note, the chat and the tree on the screen, with the focus on the note.
fn three_panes(name: &str) -> (PathBuf, App) {
    let root = repo(
        name,
        &[
            ("docs/notes/n.md", "# N\n\nsome text\n"),
            ("docs/zendo/zendo.md", "# Zendo\n"),
        ],
    );
    let mut a = app(&root);
    a.open_file(root.join("docs/notes/n.md"));
    a.toggle_tree();
    a.agent_msg(agent::Msg::view_show());
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 30);
    (root, a)
}

// PANES-46: a click in the transcript gives it the keys of the chat pane.
#[test]
fn a_click_in_the_transcript_gives_it_the_keys() {
    let (root, mut a) = three_panes("pane-click-transcript");
    let body = region(&a, Region::Panel);
    click(&mut a, body.x + 2, body.y + 1);
    assert_eq!(query::focus(&a), Focus::Claude);
    assert_eq!(input::key_pane(&a), Pane::Transcript);
    let _ = fs::remove_dir_all(&root);
}

// PANES-46: a click in the chat input gives it the keys, also when the transcript had them.
#[test]
fn a_click_in_the_chat_input_takes_the_keys_from_the_transcript() {
    let (root, mut a) = three_panes("pane-click-input");
    let body = region(&a, Region::Panel);
    click(&mut a, body.x + 2, body.y + 1);
    assert_eq!(input::key_pane(&a), Pane::Transcript);
    let chat = pane(&a, Focus::Claude);
    // The input box is under the transcript, above the bottom of the pane.
    click(&mut a, body.x + 4, chat.bottom() - 2);
    assert_eq!(query::focus(&a), Focus::Claude);
    assert_eq!(input::key_pane(&a), Pane::Chat);
    let _ = fs::remove_dir_all(&root);
}

// PANES-46: a click in the tree, below its rows, gives the tree the keys.
#[test]
fn a_click_in_the_tree_below_its_rows_gives_it_the_keys() {
    let (root, mut a) = three_panes("pane-click-tree");
    let tree = pane(&a, Focus::Tree);
    click(&mut a, tree.x + 2, tree.bottom() - 1);
    assert_eq!(query::focus(&a), Focus::Tree);
    assert_eq!(input::key_pane(&a), Pane::Tree);
    let _ = fs::remove_dir_all(&root);
}

// PANES-46: a click in the note gives the keys back to the note, from the transcript.
#[test]
fn a_click_in_the_note_takes_the_keys_from_the_chat() {
    let (root, mut a) = three_panes("pane-click-note");
    let body = region(&a, Region::Panel);
    click(&mut a, body.x + 2, body.y + 1);
    let note = region(&a, Region::Note);
    click(&mut a, note.x + 1, note.y);
    assert_eq!(query::focus(&a), Focus::Note);
    assert_eq!(input::key_pane(&a), Pane::Read);
    // `tab` from the note comes into the chat at the input, as after a key.
    key(&mut a, KeyCode::Tab);
    draw(&mut a, 160, 30);
    assert_eq!(query::focus(&a), Focus::Claude);
    assert_eq!(input::key_pane(&a), Pane::Chat);
    let _ = fs::remove_dir_all(&root);
}

// PANES-47: a click off the float closes it as `esc` does; a click in it does not.
#[tokio::test]
async fn a_click_off_the_float_closes_it() {
    let (root, mut a) = three_panes("pane-click-float");
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));
    draw(&mut a, 160, 30);
    let r = query::docs(&a)
        .float_rect_in(read_place::Pass::Front)
        .expect("the float is open");
    click(&mut a, r.x + 5, r.y + 3);
    assert!(
        query::docs(&a).float_open(),
        "a click in the float keeps it"
    );
    click(&mut a, r.x - 1, r.y + 3);
    assert!(
        !query::docs(&a).float_open(),
        "a click off the float closes it"
    );
    assert_eq!(
        (docs_mode(query::docs(&a)), query::focus(&a)),
        (Mode::Read, Focus::Note),
        "the screen as it was before the float"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A mouse event of the left button at `x`, `y`.
fn mouse(a: &mut App, kind: MouseEventKind, x: u16, y: u16) {
    a.on_mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    });
}

// PANES-3, PANES-13, PANES-47 (issue #91): a drag that starts on the text of the float and goes
// onto the pane beside it selects to the edge of the float, and its release there copies the text,
// keeps the float open and gives the pane nothing.
#[tokio::test]
async fn a_drag_out_of_the_float_selects_to_its_edge_and_copies() {
    let (root, mut a) = three_panes("pane-click-float-drag");
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));
    "hello float"
        .chars()
        .for_each(|c| key(&mut a, KeyCode::Char(c)));
    let rows = draw(&mut a, 160, 30);
    let r = query::docs(&a)
        .float_rect_in(read_place::Pass::Front)
        .expect("the float is open");
    let y = rows
        .iter()
        .position(|row| row.contains("hello float"))
        .unwrap_or_else(|| panic!("the text in the float: {rows:#?}"));
    let x = rows[y][..rows[y].find("hello float").unwrap()]
        .chars()
        .count();
    let (x, y) = (x as u16, y as u16);
    // Over the chat pane beside the float: a terminal reports only cells of the screen.
    let off = (r.right() + 3, y + 2);
    assert!(off.0 < 160 && off.1 < 30, "{off:?} is on the screen");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    draw(&mut a, 160, 30);
    mouse(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        off.0,
        off.1,
    );
    let mut term = Terminal::new(TestBackend::new(160, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer();
    assert_eq!(
        buf[(x + 10, y)].bg,
        buf[(x, y)].bg,
        "the drag off the float lights the text to its end"
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), off.0, off.1);
    draw(&mut a, 160, 30);
    assert_eq!(
        a.clip(),
        Some("hello float"),
        "the release off the float copies"
    );
    assert!(query::docs(&a).float_open(), "the float stays open");
    assert_eq!(
        query::focus(&a),
        Focus::Note,
        "the pane under the drag gets nothing"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-47: a click off the help closes it.
#[test]
fn a_click_off_the_help_closes_it() {
    let (root, mut a) = three_panes("pane-click-help");
    key(&mut a, KeyCode::F(1));

    draw(&mut a, 160, 30);
    // The status bar is under the help.
    click(&mut a, 0, 29);
    assert_eq!(docs_mode(query::docs(&a)), Mode::Read);
    let _ = fs::remove_dir_all(&root);
}

// PANES-47: a click off the find panel closes it, and the screen is as it was under it.
#[test]
fn a_click_off_the_find_panel_closes_it() {
    let (root, mut a) = three_panes("pane-click-find");
    a.open_find();
    draw(&mut a, 160, 30);
    click(&mut a, 40, 10);
    assert!(
        query::overlays(&a).has(overlays::Overlay::Find),
        "a click in the panel keeps it"
    );
    click(&mut a, 0, 10);
    assert_eq!(
        (docs_mode(query::docs(&a)), query::focus(&a)),
        (Mode::Read, Focus::Note)
    );
    let _ = fs::remove_dir_all(&root);
}

/// What a click must not change while an overlay covers the screen.
fn behind(a: &App) -> String {
    format!(
        "focus {:?} mode {:?} sel {} current {:?} float {} session {:?} widths {:?} pane {:?}",
        query::focus(a),
        docs_mode(query::docs(a)),
        query::docs(a).tree_view().sel,
        query::docs(a).library_view().current.cloned(),
        query::docs(a).float_open(),
        query::agent(a).chat_shown(),
        query::state(a).widths,
        query::agent(a).pane_slot()
    )
}

/// The cells of `area`, a few apart, that a click tries.
fn cells(area: Rect) -> impl Iterator<Item = (u16, u16)> {
    (area.y..area.bottom())
        .step_by(2)
        .flat_map(move |y| (area.x..area.right()).step_by(3).map(move |x| (x, y)))
}

/// Notes, the tree and the chat open, at 100 × 30 or 120 × 30.
fn covered_screen(name: &str, width: u16) -> (PathBuf, App) {
    use zendo::core::app::Msg;
    let files = [
        ("docs/notes/2026-11-20-a.md", "# A\n\nfirst\n"),
        ("docs/notes/2026-11-21-b.md", "# B\n\nsecond\n"),
        ("docs/c.md", "# C\n"),
        ("docs/d.md", "# D\n"),
    ];
    let root = repo(name, &files);
    let mut a = app(&root);
    a.send(Msg::Resize { width, height: 30 });
    a.open_file(root.join(files[0].0));
    a.toggle_tree();
    a.open_panel();
    a.focus_on(Focus::Note);
    a.send(Msg::Tick);
    draw(&mut a, width, 30);
    (root, a)
}

// MOUSE-1, MOUSE-4, FLOAT-2: a click in the float gives only what the float shows there: the tree
// rows, the panes and the buttons of the screen behind it get no click.
#[tokio::test]
async fn a_click_in_the_float_does_not_reach_the_screen_behind() {
    let (root, mut a) = covered_screen("click-float", 100);
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));
    draw(&mut a, 100, 30);
    let area = query::docs(&a)
        .float_rect_in(read_place::Pass::Front)
        .expect("the float is open");
    let before = behind(&a);
    for (x, y) in cells(Rect {
        y: area.y + 4,
        height: area.height.saturating_sub(5),
        x: area.x + 1,
        width: area.width - 2,
    }) {
        click(&mut a, x, y);
        assert_eq!(behind(&a), before, "a click at ({x}, {y}) in the float");
        draw(&mut a, 100, 30);
    }
    let _ = fs::remove_dir_all(&root);
}

// MOUSE-1, MOUSE-4, PANES-47: a click on the help gives only what the help shows there: the
// session buttons and the tree rows under it get no click.
#[tokio::test]
async fn a_click_in_the_help_does_not_reach_the_screen_behind() {
    let (root, mut a) = covered_screen("click-help", 120);
    key(&mut a, KeyCode::F(1));

    draw(&mut a, 120, 30);
    let before = behind(&a);
    for (x, y) in cells(Rect::new(0, 1, 120, 26)) {
        click(&mut a, x, y);
        assert_eq!(behind(&a), before, "a click at ({x}, {y}) on the help");
        draw(&mut a, 120, 30);
    }
    let _ = fs::remove_dir_all(&root);
}
