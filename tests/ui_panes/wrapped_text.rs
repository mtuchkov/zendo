//! Text that the word wrap broke over rows, copied and opened as the source holds it
//! (docs/zendo/panes/wrapped-text.md, PANES-70, PANES-71): in read mode
//! and in the transcript, a copy joins the rows of a line, and a path over several rows opens
//! from any of its rows.
use crate::common;
use common::{app, draw, follow_out, key, repo, session_key};
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::agent;
use zendo::core::app::Focus;
use zendo::core::app::query;
use zendo::core::docs;
use zendo::core::shared::agent::Event;
use zendo::core::shared::read_place;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;

/// The width and the height of the screen of the tests.
const SCREEN: (u16, u16) = (120, 40);

/// The paragraph of the tests: long enough that the wrap breaks it over several rows.
const PARAGRAPH: &str = "The first paragraph has enough words that the word wrap of the view breaks it over several rows of the screen, and a copy of it gives one line.";

/// The list item of the tests, over two rows or more.
const ITEM: &str = "an item of a list with enough words that the word wrap breaks it over two rows or more of the view";

/// A path of an existing file that is longer than three rows of each view.
fn long_path() -> String {
    let folder = "a-folder-with-a-long-name-for-the-test-of-the-wrap";
    format!("docs/{}/target.md", [folder; 8].join("/"))
}

/// A long line of code, which the read view cuts over rows at any char.
fn long_code() -> String {
    format!("let words = \"{}\";", "word  ".repeat(30))
}

/// The note of the tests: a paragraph, a list, the long path and a code block.
fn note() -> String {
    format!(
        "# Wrap\n\n{PARAGRAPH}\n\n- {ITEM}\n- a second item\n\nSee {} for more.\n\n```rust\n{}\nlet b = 2;\n```\n",
        long_path(),
        long_code()
    )
}

/// A repository of this test in a folder of its own, without what an earlier run left: the note
/// and the file of the long path.
fn scratch(name: &str) -> PathBuf {
    let note = note();
    repo(
        &format!("wrapped-{name}"),
        &[
            ("docs/notes/n.md", note.as_str()),
            (long_path().as_str(), "# Target\n"),
        ],
    )
}

/// The app on the note `n.md` in read mode, drawn.
fn on_note(root: &Path) -> App {
    let mut a = app(root);
    a.open_file(root.join("docs/notes/n.md"));
    a.focus_on(Focus::Note);
    a.tick();
    draw(&mut a, SCREEN.0, SCREEN.1);
    a
}

/// The rows of the read view of the open document.
fn read_rows(a: &App) -> Vec<String> {
    common::shown(a, read_place::Pass::Front)
        .text
        .iter()
        .cloned()
        .collect()
}

/// The first read row that holds `text`.
fn read_row(a: &App, text: &str) -> usize {
    read_rows(a)
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text} in the read rows: {:#?}", read_rows(a)))
}

/// The rows of `rows` from `from` to `to` that start with chars of the long path: a click on their
/// fourth char is on the path.
fn path_rows(rows: &[String], from: usize, to: usize) -> Vec<usize> {
    let path = long_path();
    (from..=to)
        .filter(|&r| {
            let head: String = rows[r].trim_start().chars().take(4).collect();
            head.chars().count() == 4 && path.contains(&head)
        })
        .collect()
}

/// The screen place of the char `at` of the first screen row that holds `text`.
fn spot(a: &mut App, text: &str, at: usize) -> (u16, u16) {
    let rows = draw(a, SCREEN.0, SCREEN.1);
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text} is on the screen: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    (x as u16, y as u16)
}

fn mouse(a: &mut App, kind: MouseEventKind, (x, y): (u16, u16), modifiers: KeyModifiers) {
    a.on_mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers,
    });
}

/// The file of the tab of the note pane.
fn current(a: &App) -> String {
    query::docs(a)
        .library_view()
        .current
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

/// The read cursor on the row `row`, then `y`: the paragraph under the cursor goes to the
/// clipboard.
fn copy_read_row(a: &mut App, row: usize) -> String {
    a.take_clip();
    a.reader(docs::Msg::read_place(row, 2));
    key(a, KeyCode::Char('y'));
    a.clip().unwrap_or_default().to_string()
}

// PANES-70: in read mode, `y` with no selection copies the paragraph under the cursor as one line,
// a list as one line for each item, and the long path whole, also from its last row.
#[test]
fn a_copy_in_read_mode_joins_the_rows_that_the_wrap_broke() {
    let root = scratch("read-keys");
    let mut a = on_note(&root);
    let first = read_row(&a, "The first paragraph");
    assert!(
        !read_rows(&a)[first].contains("one line"),
        "the paragraph takes several rows: {:#?}",
        read_rows(&a)
    );
    assert_eq!(copy_read_row(&mut a, first + 1), PARAGRAPH);
    let item = read_row(&a, "an item of a list");
    assert_eq!(
        copy_read_row(&mut a, item + 1),
        format!("• {ITEM}\n• a second item")
    );
    let path = long_path();
    let (see, last) = (read_row(&a, "See "), read_row(&a, "for more."));
    assert!(
        path_rows(&read_rows(&a), see, last).len() >= 3,
        "the path takes three rows or more"
    );
    assert_eq!(copy_read_row(&mut a, last), format!("See {path} for more."));
    let _ = fs::remove_dir_all(&root);
}

// PANES-70: a drag of the mouse in read mode copies the rows as the source holds them: one line for
// the paragraph, for each list item and for the long path; the long line of code whole, with its
// spaces, and each line of code on a line of its own.
#[test]
fn a_drag_in_read_mode_joins_the_rows_that_the_wrap_broke() {
    let root = scratch("read-drag");
    let mut a = on_note(&root);
    let from = spot(&mut a, "The first paragraph", 0);
    let to = spot(&mut a, "let b = 2;", 9);
    mouse(
        &mut a,
        MouseEventKind::Down(MouseButton::Left),
        from,
        KeyModifiers::NONE,
    );
    mouse(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        to,
        KeyModifiers::NONE,
    );
    mouse(
        &mut a,
        MouseEventKind::Up(MouseButton::Left),
        to,
        KeyModifiers::NONE,
    );
    draw(&mut a, SCREEN.0, SCREEN.1);
    let clip = a.clip().unwrap_or_default().to_string();
    let lines: Vec<&str> = clip.lines().map(str::trim_end).collect();
    let (code, path) = (long_code(), long_path());
    for want in [
        PARAGRAPH.to_string(),
        format!("• {ITEM}"),
        "• a second item".to_string(),
        format!("See {path} for more."),
        format!("  {code}"),
        "  let b = 2;".to_string(),
    ] {
        assert!(lines.contains(&want.as_str()), "{want:?} in {clip:?}");
    }
    let _ = fs::remove_dir_all(&root);
}

// PANES-71: in read mode, `enter` on each row of a path that the wrap broke over three rows or more
// opens the whole path, and so does a ctrl-click on its last row.
#[test]
fn a_path_over_three_rows_opens_from_each_row_in_read_mode() {
    let root = scratch("read-open");
    let a = on_note(&root);
    let (see, last) = (read_row(&a, "See "), read_row(&a, "for more."));
    let rows = path_rows(&read_rows(&a), see, last);
    assert!(rows.len() >= 3, "the path takes three rows or more");
    for row in rows {
        let mut a = on_note(&root);
        a.reader(docs::Msg::read_place(row, 3));
        key(&mut a, KeyCode::Enter);
        assert!(
            current(&a).ends_with(&long_path()),
            "row {row}: {}",
            current(&a)
        );
    }
    let mut a = on_note(&root);
    let at = spot(&mut a, "target.md", 2);
    mouse(
        &mut a,
        MouseEventKind::Down(MouseButton::Left),
        at,
        KeyModifiers::CONTROL,
    );
    mouse(
        &mut a,
        MouseEventKind::Up(MouseButton::Left),
        at,
        KeyModifiers::CONTROL,
    );
    assert!(
        current(&a).ends_with(&long_path()),
        "a ctrl-click: {}",
        current(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

/// The app with the message `text` of the agent and the error `error` in the transcript of
/// session 0, drawn, with the keys in the transcript.
fn in_transcript(root: &Path, text: &str, error: &str) -> App {
    let mut a = on_note(root);
    a.open_panel();
    a.on_agent(Event::Text {
        key: session_key(0),
        text: text.into(),
    });
    a.on_agent(Event::TurnEnd {
        key: session_key(0),
        stop: "end_turn".into(),
    });
    a.on_agent(Event::Error {
        key: Some(session_key(0)),
        text: error.into(),
    });
    a.tick();
    follow_out(&mut a);
    draw(&mut a, SCREEN.0, SCREEN.1);
    key(&mut a, KeyCode::Tab);
    assert!(query::agent(&a).transcript_on(), "tab: the transcript");
    a
}

/// The rows of the transcript.
fn transcript_rows(a: &App) -> Vec<String> {
    let agent = query::agent(a);
    (0..agent.transcript_rows())
        .map(|r| agent.transcript_row(r))
        .collect()
}

/// The first row of the transcript that holds `text`, from the row `from`.
fn transcript_row(a: &App, text: &str, from: usize) -> usize {
    let rows = transcript_rows(a);
    (from..rows.len())
        .find(|&r| rows[r].contains(text))
        .unwrap_or_else(|| panic!("{text} in the transcript: {rows:#?}"))
}

/// The cursor of the transcript on the row `row`, then `key`.
fn on_transcript_row(a: &mut App, row: usize, key: KeyEvent) {
    a.agent_msg(agent::Msg::view_place(row, 3));
    a.on_key(key);
}

// PANES-70: in the transcript, `y` copies the paragraph of a message of the agent as one line, a
// list as one line for each item, and an error with a long path whole.
#[tokio::test]
async fn a_copy_in_the_transcript_joins_the_rows_that_the_wrap_broke() {
    let root = scratch("transcript-copy");
    let path = long_path();
    let message = format!("{PARAGRAPH}\n\n- {ITEM}\n- a second item");
    let error = format!("cannot read {path} now");
    let mut a = in_transcript(&root, &message, &error);
    let y = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE);
    let copy = |a: &mut App, row: usize| {
        a.take_clip();
        on_transcript_row(a, row, y);
        a.clip().unwrap_or_default().to_string()
    };
    let first = transcript_row(&a, "The first paragraph", 0);
    assert_eq!(copy(&mut a, first + 1), PARAGRAPH);
    let item = transcript_row(&a, "an item of a list", first);
    assert_eq!(copy(&mut a, item), format!("• {ITEM}\n• a second item"));
    let start = transcript_row(&a, "cannot read", item);
    let last = transcript_row(&a, "now", start);
    let rows = path_rows(&transcript_rows(&a), start, last);
    assert!(rows.len() >= 3, "the path takes three rows or more");
    assert_eq!(copy(&mut a, rows[rows.len() - 1]), error);
    let _ = fs::remove_dir_all(&root);
}

// PANES-71: in the transcript, `enter` on each row of a path that the wrap broke over three rows or
// more opens the whole path: in a message of the agent and in an error, which has no source line.
#[tokio::test]
async fn a_path_over_three_rows_opens_from_each_row_in_the_transcript() {
    let root = scratch("transcript-open");
    let path = long_path();
    let message = format!("Open {path} now.");
    let error = format!("cannot read {path} now");
    let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let a = in_transcript(&root, &message, &error);
    let rows = |a: &App, from: &str| {
        let start = transcript_row(a, from, 0);
        path_rows(&transcript_rows(a), start, transcript_row(a, "now", start))
    };
    let all: Vec<usize> = [rows(&a, "Open "), rows(&a, "cannot read")].concat();
    assert!(all.len() >= 6, "each path takes three rows or more");
    for row in all {
        let mut a = in_transcript(&root, &message, &error);
        on_transcript_row(&mut a, row, enter);
        assert!(current(&a).ends_with(&path), "row {row}: {}", current(&a));
    }
    let _ = fs::remove_dir_all(&root);
}
