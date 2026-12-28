//! Write mode saves by itself, and the alt keys that work in every terminal.

use crate::common;
use crate::common::docs_mode;
use crate::common::drags::{self, DRAGS};
use common::{app, draw, key, repo, typ};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use zendo::core::agent;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode};
use zendo::core::docs;
use zendo::core::shared::read_place;
use zendo::keys::Pane;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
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
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    typ(&mut a, "New ");
    assert_eq!(
        query::key_action(
            &a,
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
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    a.editor(docs::Msg::editor_cursor(usize::MAX, usize::MAX));
    typ(&mut a, " New");
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Enter);
    let before = (
        query::docs(&a).edit_text(),
        query::docs(&a).edit_cursor().0,
        query::docs(&a).edit_cursor().1,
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
        query::docs(&a).edit_text(),
        query::docs(&a).edit_cursor().0,
        query::docs(&a).edit_cursor().1,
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
        let at = common::shown(&a, read_place::Pass::Front)
            .text
            .iter()
            .position(|r| r.starts_with("The first"))
            .unwrap();
        a.reader(docs::Msg::read_place(at, 0));
        if write {
            key(&mut a, KeyCode::Char('i'));
            draw(&mut a, 120, 30);
        }
        let mode = docs_mode(query::docs(&a));
        alt(&mut a, 'a');
        assert!(
            common::input::chips(&a)
                .last()
                .is_some_and(|label| label.contains("The first")),
            "alt-a, write {write}"
        );
        a.composer(agent::Msg::input_clear_chips);
        a.composer(agent::Msg::input_take_text);
        a.focus_on(Focus::Note);
        alt(&mut a, 's');
        assert!(
            query::docs(&a).say_mark().is_some()
                && common::input::text(&a).starts_with("⟦write here :"),
            "alt-s, write {write}"
        );
        a.editor(docs::Msg::editor_end_say());
        a.composer(agent::Msg::input_take_text);
        a.focus_on(Focus::Note);
        let tree = query::state(&a).tree;
        alt(&mut a, 'b');
        assert_ne!(query::state(&a).tree, tree, "alt-b, write {write}");
        assert_eq!(
            docs_mode(query::docs(&a)),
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
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.contains("architecture"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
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
    let y = query::docs(&a).read_cursor_y();
    key(&mut a, KeyCode::Down);
    draw(&mut a, 100, 30);
    assert_eq!(
        query::docs(&a).read_cursor_y(),
        y + 1,
        "down goes to the next row of the paragraph"
    );
    key(&mut a, KeyCode::Up);
    draw(&mut a, 100, 30);
    assert_eq!(query::docs(&a).read_cursor_y(), y);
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
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The second"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    (0..10).for_each(|_| key(&mut a, KeyCode::Right));
    let start = (
        query::docs(&a).edit_cursor().0,
        query::docs(&a).edit_cursor().1,
    );
    draw(&mut a, 120, 30);
    a.on_key(KeyEvent::new(KeyCode::Up, KeyModifiers::SHIFT));
    assert_eq!(
        query::docs(&a).edit_anchor_at(),
        Some(start),
        "the selection starts where the cursor was"
    );
    assert_ne!(
        (
            query::docs(&a).edit_cursor().0,
            query::docs(&a).edit_cursor().1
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
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    (0..10).for_each(|_| key(&mut a, KeyCode::Right));
    let (row, col) = (
        query::docs(&a).edit_cursor().0,
        query::docs(&a).edit_cursor().1,
    );
    for _ in 0..4 {
        draw(&mut a, 120, 30);
        key(&mut a, KeyCode::Down);
    }
    assert_eq!(
        (
            query::docs(&a).edit_cursor().0,
            query::docs(&a).edit_cursor().1
        ),
        (row + 4, col),
        "{:?}",
        query::docs(&a).edit_lines()
    );
    let _ = fs::remove_dir_all(&root);
}

/// A note with one paragraph that wraps into many rows at the width 50, the rows where `Bravo`
/// and `Charlie` start, and the rows of the read view.
fn wrapped(name: &str) -> (PathBuf, Driver, usize) {
    wrapped_keys(name, None)
}

/// `wrapped` with the keymap file `keys`, as a start reads it.
fn wrapped_keys(name: &str, keys: Option<&str>) -> (PathBuf, Driver, usize) {
    let rel = "docs/notes/2026-11-12-rows.md";
    let root = repo(name, &[(rel, &format!("# Rows\n\n{}\n", drags::WORDS))]);
    let mut a = keys.map_or_else(|| app(&root), |k| common::app_with_keys(&root, k));
    draw(&mut a, 50, 30);
    let rows = common::shown(&a, read_place::Pass::Front).text.clone();
    let at = rows.iter().position(|r| r.starts_with("Bravo")).unwrap();
    assert!(
        rows[at + 2].contains("Delta"),
        "the paragraph wraps: {rows:#?}"
    );
    (root, a, at)
}

/// The text of the last chip of the chat input.
fn last_chip(a: &Driver) -> String {
    let label = common::input::chips(a).pop().expect("a chip");
    common::input::chip_text(a, &label).unwrap_or_default()
}

// NOTE-18: in read mode, `add_to_chat` with two rows of a paragraph selected by the keys adds
// those rows, not the whole paragraph.
#[tokio::test]
async fn add_to_chat_adds_the_rows_that_the_keys_selected() {
    let (root, mut a, at) = wrapped("flow-add-key-rows");
    a.reader(docs::Msg::read_place(at, 0));
    key(&mut a, KeyCode::Char('v'));
    key(&mut a, KeyCode::Char('j'));
    a.on_key(KeyEvent::new(KeyCode::Char('+'), KeyModifiers::SHIFT));
    let chip = last_chip(&a);
    assert!(chip.contains("> Bravo two"), "{chip}");
    assert!(
        !chip.contains("Alpha") && !chip.contains("Delta"),
        "only the rows: {chip}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A drag of the mouse from `two` of the row `Bravo two` to the end of the next row, and the
/// release; the row of `Bravo` is `at`.
fn drag_two_rows(a: &mut Driver, at: usize) {
    let screen = draw(a, 50, 30);
    let rows = common::shown(a, read_place::Pass::Front).text.clone();
    let y = screen.iter().position(|r| r.contains("Bravo two")).unwrap();
    let col = |row: &str, part: &str| row[..row.find(part).unwrap()].chars().count();
    let x = col(&screen[y], "two");
    let next = rows[at + 1].trim_end();
    assert!(next.contains("Charlie"), "{rows:#?}");
    let to = col(&screen[y + 1], next) + next.chars().count() - 1;
    let mut mouse = |kind, x: usize, y: usize| {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: y as u16,
            modifiers: KeyModifiers::NONE,
        });
    };
    mouse(MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(MouseEventKind::Drag(MouseButton::Left), to, y + 1);
    mouse(MouseEventKind::Up(MouseButton::Left), to, y + 1);
    draw(a, 50, 30);
}

/// The text holds the rows of the drag of `drag_two_rows`, from `two`, and no other row.
fn holds_the_drag(text: &str) -> bool {
    text.contains("two is here")
        && text.contains("Charlie")
        && !["Alpha", "Bravo", "Delta"].iter().any(|w| text.contains(w))
}

// NOTE-18: in read mode, `add_to_chat` right after a drag of the mouse over two rows of a
// paragraph adds the text that the drag selected, from the char of the press, not the whole
// paragraph.
#[tokio::test]
async fn add_to_chat_adds_the_rows_that_the_mouse_selected() {
    let (root, mut a, at) = wrapped("flow-add-mouse-rows");
    drag_two_rows(&mut a, at);
    a.on_key(KeyEvent::new(KeyCode::Char('+'), KeyModifiers::SHIFT));
    let chip = last_chip(&a);
    assert!(chip.contains(":\n> two is here"), "from the press: {chip}");
    assert!(holds_the_drag(&chip), "only the drag: {chip}");
    let _ = fs::remove_dir_all(&root);
}

// NOTE-6: in read mode, `copy` right after a drag of the mouse copies the text of the drag, not
// the paragraph under the cursor.
#[tokio::test]
async fn copy_after_a_drag_copies_the_drag() {
    let (root, mut a, at) = wrapped("flow-copy-mouse-rows");
    drag_two_rows(&mut a, at);
    key(&mut a, KeyCode::Char('y'));
    let clip = a.clip().unwrap_or_default().to_string();
    assert!(clip.starts_with("two is here"), "{clip}");
    assert!(holds_the_drag(&clip), "only the drag: {clip}");
    let _ = fs::remove_dir_all(&root);
}

// NOTE-26: in read mode, `say` right after a drag of the mouse rewrites the text of the drag.
#[tokio::test]
async fn say_after_a_drag_rewrites_the_drag() {
    let (root, mut a, at) = wrapped("flow-say-mouse-rows");
    drag_two_rows(&mut a, at);
    alt(&mut a, 's');
    let input = common::input::text(&a);
    assert!(input.starts_with("⟦rewrite this :"), "{input}");
    let _ = fs::remove_dir_all(&root);
}

// NOTE-18, PANES-70: in read mode, `add_to_chat` right after a drag of the mouse that ends inside
// a row adds exactly the text of the drag, the chars of the press and of the release in it, with
// the rows that the wrap broke joined as in the source.
#[tokio::test]
async fn add_to_chat_adds_the_exact_text_of_a_drag() {
    for (i, d) in DRAGS.iter().enumerate() {
        let (root, mut a, _) = wrapped(&format!("flow-add-exact-{i}"));
        drags::drag(&mut a, d);
        a.on_key(KeyEvent::new(KeyCode::Char('+'), KeyModifiers::SHIFT));
        let chip = last_chip(&a);
        let added = drags::quoted(&chip, "Selected text from");
        assert_eq!(added, d.text, "{}: {chip}", d.name);
        let _ = fs::remove_dir_all(&root);
    }
}

// NOTE-6, PANES-13, PANES-70: in read mode, `copy` right after a drag of the mouse that ends
// inside a row copies exactly the text that the release of the drag copied, the chars of the press
// and of the release in it, with the rows that the wrap broke joined as in the source.
#[tokio::test]
async fn copy_copies_the_exact_text_of_a_drag() {
    for (i, d) in DRAGS.iter().enumerate() {
        let (root, mut a, _) = wrapped(&format!("flow-copy-exact-{i}"));
        drags::drag(&mut a, d);
        let released = a.take_clip();
        assert_eq!(released.as_deref(), Some(d.text), "{}: the release", d.name);
        key(&mut a, KeyCode::Char('y'));
        assert_eq!(a.take_clip().as_deref(), Some(d.text), "{}", d.name);
        let _ = fs::remove_dir_all(&root);
    }
}

// NOTE-26: in read mode, `say` right after a drag of the mouse that ends inside a row rewrites
// exactly the text of the drag, the chars of the press and of the release in it.
#[tokio::test]
async fn say_rewrites_the_exact_text_of_a_drag() {
    for (i, d) in DRAGS.iter().enumerate() {
        let (root, mut a, _) = wrapped(&format!("flow-say-exact-{i}"));
        drags::drag(&mut a, d);
        alt(&mut a, 's');
        let chip = last_chip(&a);
        let said = drags::quoted(&chip, "The user selected this");
        assert_eq!(said, d.text, "{}: {chip}", d.name);
        let _ = fs::remove_dir_all(&root);
    }
}

// NOTE-18, NAV-19: `add_to_chat` with a sequence of two keys right after a drag of the mouse adds
// exactly the text of the drag: the first key of the sequence does not drop the drag.
#[tokio::test]
async fn a_sequence_of_add_to_chat_adds_the_exact_text_of_a_drag() {
    let (root, mut a, _) = wrapped_keys(
        "flow-add-sequence",
        Some("[read]\nadd_to_chat = [\"g a\"]\n"),
    );
    let d = &DRAGS[0];
    drags::drag(&mut a, d);
    key(&mut a, KeyCode::Char('g'));
    key(&mut a, KeyCode::Char('a'));
    let chip = last_chip(&a);
    assert_eq!(drags::quoted(&chip, "Selected text from"), d.text, "{chip}");
    let _ = fs::remove_dir_all(&root);
}
