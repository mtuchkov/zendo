//! Jumps inside a document (docs/zendo/panes/jumps.md): a link to a place of the open document
//! moves the cursor there, and a back button at that line, or `alt-left`, leads back.
use crate::common;
use crate::common::session_key;
use common::{app, draw, key, repo, typ};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::agent::Msg as AgentMsg;
use zendo::core::app::jumps::landing as last_jump;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, ViewMsg, note_tabs};
use zendo::core::shared::agent;

use zendo::core::docs::editor;
use zendo::core::docs::editor::Msg as EditorMsg;
use zendo::runtime::platform::Driver as App;

/// A repository of this test in a folder of its own, without what an earlier run left.
fn scratch(name: &str) -> PathBuf {
    let filler: String = (1..=40).map(|i| format!("filler line {i}\n\n")).collect();
    let a = format!(
        "# A\n\n## Intro\n\nsee [the assignment](#assignment) here\n\n{filler}## Assignment\n\nback to [the intro](#intro) now\n\nand [nothing](#nothing)\n"
    );
    repo(
        &format!("jumps-{name}"),
        &[
            ("docs/a.md", a.as_str()),
            ("docs/b.md", "# B\n\nsee [it](a.md#assignment)\n"),
        ],
    )
}

fn on(root: &Path, doc: &str) -> App {
    let mut a = app(root);
    a.open_file(root.join(doc));
    a.focus_on(Focus::Note);
    a.tick();
    draw(&mut a, 120, 30);
    a
}

fn click_at(a: &mut App, (x, y): (u16, u16), modifiers: KeyModifiers) {
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers,
        });
    }
    a.tick();
}

/// A ctrl-click on the char `at` of `text` on the screen.
fn ctrl_click(a: &mut App, text: &str, at: usize) {
    let rows = draw(a, 120, 30);
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    click_at(a, (x as u16, y as u16), KeyModifiers::CONTROL);
}

/// The text of the row of the read cursor.
fn cursor_row(a: &mut App) -> String {
    draw(a, 120, 30);
    common::shown(a, editor::Pass::Front).text[query::docs(a).writer().reader().row()]
        .trim()
        .to_string()
}

/// The place of `↩` on the screen and the text of its row.
fn button(a: &mut App) -> Option<((u16, u16), String)> {
    let rows = draw(a, 120, 30);
    let y = rows.iter().position(|r| r.contains('↩'))?;
    let x = rows[y][..rows[y].find('↩').unwrap()].chars().count();
    Some(((x as u16, y as u16), rows[y].clone()))
}

/// Type each line and `enter` after it.
fn write_lines(a: &mut App, lines: &[&str]) {
    for l in lines {
        typ(a, l);
        key(a, KeyCode::Enter);
    }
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
    assert!(
        query::docs(&a)
            .library_view()
            .current
            .unwrap()
            .ends_with("docs/a.md")
    );
    assert_eq!(
        note_tabs::tabs(&a).map(|t| t.docs().len()),
        Some(1),
        "no new tab"
    );
    assert_eq!(cursor_row(&mut a), "Assignment");
    let (at, row) = button(&mut a).expect("the back button");
    assert!(row.contains("Assignment"), "at the line of the jump: {row}");
    click_at(&mut a, at, KeyModifiers::NONE);
    assert!(
        cursor_row(&mut a).contains("see the assignment here"),
        "{}",
        cursor_row(&mut a)
    );
    assert!(button(&mut a).is_none(), "the button goes away");
    let _ = fs::remove_dir_all(&root);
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
    assert!(
        cursor_row(&mut a).contains("see the assignment"),
        "no more jumps"
    );
    let _ = fs::remove_dir_all(&root);
}

// JUMP-3, HIST-2: a heading of another document opens in its tab at the heading, a move of the
// history whose back button stands at the heading; a heading that does not exist is said (LINK-11).
#[tokio::test]
async fn a_heading_of_another_document_opens_at_the_heading() {
    let root = scratch("other");
    let mut a = on(&root, "docs/b.md");
    ctrl_click(&mut a, "it", 0);
    assert!(
        query::docs(&a)
            .library_view()
            .current
            .unwrap()
            .ends_with("docs/a.md")
    );
    assert_eq!(cursor_row(&mut a), "Assignment");
    assert!(
        button(&mut a).is_some_and(|(_, row)| row.contains("Assignment")),
        "{:?}",
        button(&mut a)
    );
    ctrl_click(&mut a, "nothing", 2);
    assert!(
        query::status(&a)
            .view()
            .said
            .is_some_and(|f| f.contains("#nothing is not found"))
    );
    let _ = fs::remove_dir_all(&root);
}

/// The place of `↩` on a screen of `w` columns, and the column where the note pane starts.
fn button_in(a: &mut App, w: u16) -> Option<(u16, u16)> {
    let rows = draw(a, w, 30);
    let y = rows.iter().position(|r| r.contains('↩'))?;
    Some((
        rows[y][..rows[y].find('↩').unwrap()].chars().count() as u16,
        y as u16,
    ))
}

fn note_x(a: &App) -> u16 {
    a.screen()
        .pane_rects()
        .iter()
        .find(|(p, _)| *p == Focus::Note)
        .map(|(_, r)| r.x)
        .unwrap()
}

// JUMP-1: the back button stands in the note pane also beside the chat and the tree, and a click
// on the tree does not go back.
#[tokio::test]
async fn the_button_stays_in_the_note_pane() {
    let root = scratch("narrow");
    let mut a = on(&root, "docs/a.md");
    a.open_panel();
    a.focus_on(Focus::Note);
    ctrl_click(&mut a, "the assignment", 3);
    let (x, _) = button_in(&mut a, 120).expect("the button beside the chat");
    assert!(x >= note_x(&a), "{x}");
    a.toggle_tree();
    draw(&mut a, 120, 30);
    let (x, y) = button_in(&mut a, 120).expect("the button beside the tree");
    assert!(
        x > note_x(&a),
        "not over the tree nor on the edge of the pane: {x}, {}",
        note_x(&a)
    );
    let tree_x = note_x(&a).saturating_sub(3);
    click_at(&mut a, (tree_x, y), KeyModifiers::NONE);
    assert!(
        last_jump(&a).is_some(),
        "a click on the tree does not go back"
    );
    let _ = fs::remove_dir_all(&root);
}

// JUMP-1, JUMP-3: `ctrl-enter` in write mode jumps to the heading in the text as it is now, also
// with new lines above it.
#[tokio::test]
async fn a_jump_from_write_mode_finds_the_heading_of_the_new_text() {
    let root = scratch("write");
    let mut a = on(&root, "docs/a.md");
    key(&mut a, KeyCode::Char('i'));
    a.editor(EditorMsg::Cursor { row: 1, col: 0 });
    write_lines(&mut a, &["new", "", "more", ""]);
    // The link is on line 9 now: `see [the assignment](#assignment) here`.
    a.editor(EditorMsg::Cursor { row: 8, col: 8 });
    a.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL));
    a.tick();
    assert_eq!(cursor_row(&mut a), "Assignment");
    let _ = fs::remove_dir_all(&root);
}

// JUMP-1: a line past the end jumps to the last line, and the button stands there.
#[tokio::test]
async fn a_jump_past_the_end_has_its_button_at_the_last_line() {
    let root = scratch("past-end");
    fs::write(
        root.join("docs/c.md"),
        "# C\n\nsee docs/c.md:999 here\n\nlast words\n",
    )
    .unwrap();
    let mut a = on(&root, "docs/c.md");
    ctrl_click(&mut a, "docs/c.md:999", 3);
    assert_eq!(cursor_row(&mut a), "last words");
    let (_, row) = button(&mut a).expect("the button");
    assert!(row.contains("last words"), "{row}");
    let _ = fs::remove_dir_all(&root);
}

// JUMP-1: the float of a new note has no jumps.
#[tokio::test]
async fn the_float_has_no_jumps() {
    let root = scratch("float");
    let mut a = on(&root, "docs/a.md");
    // `alt-n`: a new note in a float.
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));
    write_lines(&mut a, &["# F", "", "## Part", "", "see [part](#part)"]);
    let row = query::docs(&a).writer().editor().row;
    a.editor(EditorMsg::Cursor { row, col: 6 });
    a.save();
    a.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL));
    assert!(
        query::docs(&a).writer().float().is_some(),
        "the float stays"
    );
    assert!(last_jump(&a).is_none());
    assert!(
        query::status(&a)
            .view()
            .said
            .is_some_and(|f| f.contains("not from the float")),
        "LINK-13: it says so"
    );
    let _ = fs::remove_dir_all(&root);
}

// JUMP-2, JUMP-7: beside the tree and the chat, a click on the button goes back.
#[tokio::test]
async fn the_button_works_beside_the_tree_and_the_chat() {
    let root = scratch("tree-chat");
    let mut a = on(&root, "docs/a.md");
    a.open_panel();
    a.toggle_tree();
    a.focus_on(Focus::Note);
    ctrl_click(&mut a, "the assignment", 3);
    let (x, y) = button_in(&mut a, 120).expect("the button");
    assert!(x > note_x(&a), "{x}, {}", note_x(&a));
    click_at(&mut a, (x, y), KeyModifiers::NONE);
    assert!(last_jump(&a).is_none(), "the click went back");
    let _ = fs::remove_dir_all(&root);
}

// LINK-2: a link to the open document without a line keeps write mode and the cursor.
#[tokio::test]
async fn a_link_to_the_open_document_keeps_write_mode() {
    let root = scratch("self");
    fs::write(root.join("docs/c.md"), "# C\n\nsee docs/c.md here\n").unwrap();
    let mut a = on(&root, "docs/c.md");
    key(&mut a, KeyCode::Char('i'));
    a.editor(EditorMsg::Cursor { row: 2, col: 6 });
    a.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL));
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write);
    let _ = fs::remove_dir_all(&root);
}

// LINK-2: `enter` in the transcript on a link to the open document gives the note the keys.
#[tokio::test]
async fn a_link_to_the_open_document_from_the_transcript_focuses_the_note() {
    let root = scratch("self-transcript");
    let mut a = on(&root, "docs/a.md");
    a.open_panel();
    a.on_agent(agent::Event::Text {
        key: session_key(0),
        text: "see docs/a.md please".into(),
    });
    a.tick();
    draw(&mut a, 120, 30);
    a.focus_on(Focus::Claude);
    let rows = query::agent(&a)
        .view()
        .rows(query::agent(&a).threads())
        .texts();
    let row = rows
        .iter()
        .position(|r| r.contains("docs/a.md please"))
        .unwrap();
    let col = rows[row].find("docs/a.md").unwrap() + 2;
    a.agent_msg(AgentMsg::View(ViewMsg::Focus(true)));
    a.agent_msg(AgentMsg::View(ViewMsg::Place { row, col }));
    key(&mut a, KeyCode::Enter);
    assert_eq!(query::focus(&a), Focus::Note);
    let _ = fs::remove_dir_all(&root);
}
