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

/// A paragraph of ideographs with no space, which the wrap cuts between two of them.
fn ideographs() -> String {
    "漢字かな".repeat(40)
}

/// The last paragraph of the note of the tests.
const END: &str = "The end of the note, after the code.";

/// The note of the tests: a paragraph, a list, the long path, ideographs, a code block and a last
/// paragraph.
fn note() -> String {
    format!(
        "# Wrap\n\n{PARAGRAPH}\n\n- {ITEM}\n- a second item\n\nSee {} for more.\n\n{}\n\n```rust\n{}\nlet b = 2;\n```\n\n{END}\n",
        long_path(),
        ideographs(),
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
    let cjk = read_row(&a, "漢字かな");
    assert!(read_rows(&a)[cjk].chars().count() < ideographs().chars().count());
    assert_eq!(copy_read_row(&mut a, cjk + 1), ideographs());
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
        ideographs(),
    ] {
        assert!(lines.contains(&want.as_str()), "{want:?} in {clip:?}");
    }
    let _ = fs::remove_dir_all(&root);
}

/// A drag of the mouse with `mods` in the note from the screen place `from` to `to`; the text that
/// it copied.
fn drag(a: &mut App, from: (u16, u16), to: (u16, u16), mods: KeyModifiers) -> String {
    a.take_clip();
    mouse(a, MouseEventKind::Down(MouseButton::Left), from, mods);
    mouse(a, MouseEventKind::Drag(MouseButton::Left), to, mods);
    mouse(a, MouseEventKind::Up(MouseButton::Left), to, mods);
    draw(a, SCREEN.0, SCREEN.1);
    a.clip().unwrap_or_default().to_string()
}

// PANES-70: a drag that ends below the last row of the note copies that row whole, and a drag that
// starts right of the text of a row starts on the next row.
#[test]
fn a_drag_past_the_ends_of_the_rows_copies_whole_rows() {
    let root = scratch("read-drag-ends");
    let mut a = on_note(&root);
    // The row `See ` is short: the long path starts on the next row.
    let see = spot(&mut a, "See ", 8);
    let end = spot(&mut a, "for more.", 3);
    let clip = drag(&mut a, see, end, KeyModifiers::NONE);
    assert!(clip.starts_with("docs/a-folder"), "{clip:?}");
    // The view at its end: the last paragraph shows, with empty rows below it.
    (0..200).for_each(|_| key(&mut a, KeyCode::Char('j')));
    let rows = draw(&mut a, SCREEN.0, SCREEN.1);
    let from = spot(&mut a, "let b = 2;", 0);
    let end = spot(&mut a, END, 0);
    let below = (from.0, end.1 + 2);
    assert!(
        rows[below.1 as usize].trim().is_empty(),
        "the drag ends below the last row: {rows:#?}"
    );
    let clip = drag(&mut a, from, below, KeyModifiers::NONE);
    assert!(clip.trim_end().ends_with(END), "{clip:?}");
    let _ = fs::remove_dir_all(&root);
}

// PANES-70, PANES-44: a drag with Alt in read mode puts the joined text into the chat input.
#[tokio::test]
async fn a_drag_with_alt_puts_the_joined_text_into_the_chat() {
    let root = scratch("read-drag-alt");
    let mut a = on_note(&root);
    let from = spot(&mut a, "The first paragraph", 0);
    let rows = draw(&mut a, SCREEN.0, SCREEN.1);
    let last = (from.1..SCREEN.1)
        .find(|&y| rows[y as usize].contains("one line."))
        .expect("the last row of the paragraph");
    let end = (rows[last as usize].trim_end().chars().count() as u16, last);
    drag(&mut a, from, end, KeyModifiers::ALT);
    let chips = common::input::chip_texts(&a);
    assert!(
        chips.iter().any(|c| c.contains(&format!("> {PARAGRAPH}"))),
        "{chips:#?}"
    );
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

/// The texts of the transcript of the tests: a message of the user, a message of the agent and an
/// error.
struct Said<'a> {
    user: &'a str,
    agent: &'a str,
    error: &'a str,
}

/// The app with the texts `said` in the transcript of session 0, drawn, with the keys in the
/// transcript.
fn in_transcript(root: &Path, said: &Said) -> App {
    let mut a = on_note(root);
    a.open_panel();
    let key = session_key(0);
    a.on_agent(Event::UserText {
        key: key.clone(),
        text: said.user.into(),
    });
    a.on_agent(Event::Text {
        key: key.clone(),
        text: said.agent.into(),
    });
    a.on_agent(Event::TurnEnd {
        key: key.clone(),
        stop: "end_turn".into(),
    });
    a.on_agent(Event::Error {
        key: Some(key),
        text: said.error.into(),
    });
    a.tick();
    follow_out(&mut a);
    draw(&mut a, SCREEN.0, SCREEN.1);
    key_in(&mut a);
    a
}

/// `tab` moves the keys from the chat input to the transcript.
fn key_in(a: &mut App) {
    key(a, KeyCode::Tab);
    assert!(query::agent(a).transcript_on(), "tab: the transcript");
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

/// The rows of the long path in the transcript after the first row that holds `from`.
fn transcript_path(a: &App, from: &str) -> Vec<usize> {
    let start = transcript_row(a, from, 0);
    path_rows(&transcript_rows(a), start, transcript_row(a, "now", start))
}

/// The cursor of the transcript on the row `row`, then `key`.
fn on_transcript_row(a: &mut App, row: usize, key: KeyEvent) {
    a.agent_msg(agent::Msg::view_place(row, 3));
    a.on_key(key);
}

// PANES-70: in the transcript, `y` copies the paragraph of a message of the agent as one line, a
// list as one line for each item, and a message of the user and an error with a long path whole.
#[tokio::test]
async fn a_copy_in_the_transcript_joins_the_rows_that_the_wrap_broke() {
    let root = scratch("transcript-copy");
    let path = long_path();
    let agent = format!("{PARAGRAPH}\n\n- {ITEM}\n- a second item");
    let (user, error) = (
        format!("please read {path} now"),
        format!("cannot read {path} now"),
    );
    let said = Said {
        user: &user,
        agent: &agent,
        error: &error,
    };
    let mut a = in_transcript(&root, &said);
    let y = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE);
    let copy = |a: &mut App, row: usize| {
        a.take_clip();
        on_transcript_row(a, row, y);
        a.clip().unwrap_or_default().to_string()
    };
    let rows = transcript_path(&a, "please read");
    assert!(rows.len() >= 3, "the path takes three rows or more");
    assert_eq!(copy(&mut a, rows[1]), user, "the message of the user");
    let first = transcript_row(&a, "The first paragraph", 0);
    assert_eq!(copy(&mut a, first + 1), PARAGRAPH);
    let item = transcript_row(&a, "an item of a list", first);
    assert_eq!(copy(&mut a, item), format!("• {ITEM}\n• a second item"));
    let rows = transcript_path(&a, "cannot read");
    assert!(rows.len() >= 3, "the path takes three rows or more");
    assert_eq!(copy(&mut a, rows[rows.len() - 1]), error);
    let _ = fs::remove_dir_all(&root);
}

// PANES-71: in the transcript, `enter` on each row of a path that the wrap broke over three rows or
// more opens the whole path: in a message of the agent, and in a message of the user and an error,
// which have no source line.
#[tokio::test]
async fn a_path_over_three_rows_opens_from_each_row_in_the_transcript() {
    let root = scratch("transcript-open");
    let path = long_path();
    let (user, agent) = (
        format!("please read {path} now"),
        format!("Open {path} now."),
    );
    let error = format!("cannot read {path} now");
    let said = Said {
        user: &user,
        agent: &agent,
        error: &error,
    };
    let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let a = in_transcript(&root, &said);
    let all: Vec<usize> = ["please read", "Open ", "cannot read"]
        .iter()
        .flat_map(|from| transcript_path(&a, from))
        .collect();
    assert!(all.len() >= 9, "each path takes three rows or more");
    for row in all {
        let mut a = in_transcript(&root, &said);
        on_transcript_row(&mut a, row, enter);
        assert!(current(&a).ends_with(&path), "row {row}: {}", current(&a));
    }
    let _ = fs::remove_dir_all(&root);
}
