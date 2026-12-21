//! The view of the editor without an app (COMP-4, VIEW-1).
use super::Screen;
use crate::core::editor::{self, DocumentChange, Pass, Writer, read};
use crate::testing;
use crate::text::markdown;

/// A writer whose model has the rows of `lines` (DOC-2).
fn writer_of(lines: &[&str]) -> Writer {
    let mut w = Writer::default();
    let src = lines
        .iter()
        .map(|l| (l.to_string(), markdown::Mark::None))
        .collect();
    let change = DocumentChange {
        key: 1,
        path: "/r/a.md".into(),
        src,
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    };
    editor::update(
        &mut w,
        editor::Msg::Document(Box::new(change)),
        testing::now(),
    );
    w
}

// COMP-1, VIEW-1: the view gives the place of the cursor, the scroll and the selection of the
// editor as plain data, the selection with its start before its end, and reading it changes
// nothing.
#[test]
fn the_view_gives_the_cursor_the_scroll_and_the_selection() {
    let mut w = writer_of(&["one two", "", "three four"]);
    let at = testing::now().instant;
    read::update(
        &mut w,
        read::Msg::SetPlace {
            scroll: 1,
            row: 2,
            col: 3,
        },
        at,
    );
    let plain = Screen {
        scroll: 1,
        row: 2,
        col: 3,
        ..Screen::default()
    };
    assert_eq!(w.view(Pass::Screen), plain);
    read::update(&mut w, read::Msg::Select, at);
    read::update(&mut w, read::Msg::MoveRows { by: -2 }, at);
    let screen = w.view(Pass::Screen);
    assert_eq!(screen.anchor, Some((2, 3)));
    assert_eq!(
        screen.selection,
        Some(((0, screen.col), (2, 3))),
        "the start comes first"
    );
    assert_eq!(w.view(Pass::Screen), screen, "a read changes nothing");
}

// FLOAT-8, VIEW-1: while a float is open, the screen behind it has the view of the note pane, and
// what is in front has the view of the float.
#[test]
fn the_view_follows_the_pass() {
    let mut w = writer_of(&["one", "two"]);
    let at = testing::now();
    read::update(&mut w, read::Msg::Place { row: 1, col: 2 }, at.instant);
    editor::update(&mut w, editor::Msg::OpenFloat { error: None }, at);
    let behind = w.view(Pass::Screen);
    assert_eq!((behind.row, behind.col), (1, 2));
    let front = w.view(Pass::Front);
    assert_eq!(
        (front.scroll, front.row, front.col),
        (0, 0, 0),
        "the float starts at the top"
    );
}

// COMP-1, VIEW-1, ACTIVE-2: the view gives the mode of the editor of the pass and the state of the
// save that the status bar draws: a typed char is not saved yet, a save tells its time and the file,
// a selection in the text shows, and the float in front is in write mode while the screen behind it
// keeps its mode.
#[test]
fn the_view_gives_the_mode_and_the_save() {
    let mut w = writer_of(&["one"]);
    let at = testing::now();
    assert_eq!(w.view(Pass::Front).mode, editor::Mode::Read);
    editor::update(&mut w, editor::Msg::Mode(editor::Mode::Write), at);
    let unsaved = (
        w.view(Pass::Front).mode,
        w.view(Pass::Front).saved_at,
        w.view(Pass::Front).file,
    );
    assert_eq!(unsaved, (editor::Mode::Write, None, false));
    editor::update(
        &mut w,
        editor::Msg::Type {
            c: 'x',
            prose: true,
            width: 80,
            dates: Default::default(),
        },
        at,
    );
    assert!(w.view(Pass::Front).dirty, "a typed char is not saved yet");
    assert!(!w.view(Pass::Front).text_selected);
    editor::update(&mut w, editor::Msg::Anchor((0, 0)), at);
    assert!(
        w.view(Pass::Front).text_selected,
        "write mode selects in the text"
    );
    editor::update(
        &mut w,
        editor::Msg::Saved {
            path: "/r/a.md".into(),
        },
        at,
    );
    let saved = w.view(Pass::Front);
    assert_eq!(
        (saved.dirty, saved.saved_at, saved.file),
        (false, Some(at.local), true)
    );
    editor::update(&mut w, editor::Msg::Mode(editor::Mode::Read), at);
    editor::update(&mut w, editor::Msg::OpenFloat { error: None }, at);
    assert_eq!(
        (w.view(Pass::Front).mode, w.view(Pass::Front).file),
        (editor::Mode::Write, false)
    );
    assert_eq!(
        (w.view(Pass::Screen).mode, w.view(Pass::Screen).file),
        (editor::Mode::Read, true)
    );
}
