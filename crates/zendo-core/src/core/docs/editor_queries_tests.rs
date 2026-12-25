//! The plain answers of the docs group about the editor in front, with no root (COMP-4).
use super::Docs;
use crate::core::docs::Msg;
use crate::core::docs::editing;
use crate::core::docs::editing::editor::{self, DocumentChange, Mode, Say, read};
use crate::core::times::now;
use crate::text::markdown;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn edit(d: &mut Docs, msg: editor::Msg) {
    d.update(Msg::Editing(editing::Msg::Editor(msg)), now());
}

// COMP-2, COMP-4, ACTIVE-2, FLOAT-1: the group answers with the mode, the float and the file of the
// editor in front as its messages leave them.
#[test]
fn the_group_says_what_the_editor_in_front_writes() {
    let mut d = Docs::default();
    assert!(!d.writing() && !d.float_open() && d.edit_path().is_none());
    assert_eq!((d.float_opened(), d.read_last_row()), (None, None));
    let start = editor::Msg::StartOn {
        text: "one\ntwo".into(),
        path: "/r/a.md".into(),
    };
    edit(&mut d, start);
    edit(&mut d, editor::Msg::Mode(Mode::Write));
    edit(&mut d, editor::Msg::Cursor { row: 1, col: 1 });
    assert!(d.writing() && !d.float_open() && !d.float_failed() && !d.asks_external());
    assert_eq!(d.edit_path(), Some(&PathBuf::from("/r/a.md")));
    assert_eq!(d.edit_lines(), ["one", "two"]);
    assert_eq!(d.edit_cursor(), (1, 1));
    assert!(!d.edit_dirty() && d.edit_selection().is_none());
    let at = now();
    d.update(
        Msg::Editing(editing::Msg::Editor(editor::Msg::OpenFloat { error: None })),
        at,
    );
    assert!(d.float_open() && !d.float_failed());
    assert_eq!(d.float_opened(), Some(at.local));
    assert_eq!(d.edit_path(), None, "the new note of the float has no file");
    edit(&mut d, editor::Msg::CloseFloat);
    let error = Some("no notes".to_string());
    edit(&mut d, editor::Msg::OpenFloat { error });
    assert!(d.float_failed() && d.float_open());
}

// COMP-2, COMP-4, DOC-4: the group answers with the read cursor, its selection and its place as
// the reader leaves them, in the rows of the document of the editor.
#[test]
fn the_group_says_where_the_read_cursor_is() {
    let mut d = Docs::default();
    let src = ["one two", "", "three four"]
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
    edit(&mut d, editor::Msg::Document(Box::new(change)));
    assert_eq!(d.read_last_row(), Some(2), "three rows, no head");
    let place = read::Msg::SetPlace {
        scroll: 1,
        row: 2,
        col: 3,
    };
    d.update(Msg::Editing(editing::Msg::Reader(place)), now());
    assert_eq!((d.read_scroll(), d.read_cursor()), (1, (2, 3)));
    assert!(!d.read_selects());
    d.update(Msg::Editing(editing::Msg::Reader(read::Msg::Select)), now());
    d.update(
        Msg::Editing(editing::Msg::Reader(read::Msg::MoveRows { by: -2 })),
        now(),
    );
    assert!(d.read_selects());
    assert_eq!(d.read_selection(), Some(((0, 3), (2, 3))));
    let place = read::Msg::SetPlace {
        scroll: 1,
        row: 2,
        col: 3,
    };
    d.update(Msg::Editing(editing::Msg::Reader(place)), now());
    let kept = d.read_place("a.md".into(), Some(Path::new("/r/a.md")));
    assert_eq!(
        (kept.path.as_str(), kept.scroll, kept.row, kept.col),
        ("a.md", 1, 2, 3)
    );
}

// COMP-2, COMP-4, UNDO-12, DOC-1: each answer of the group is the answer of the editor that it names:
// the values differ from query to query, so that two answers that crossed fail.
#[test]
fn the_group_gives_each_answer_of_the_editor() {
    let mut d = Docs::default();
    let path = Path::new("/r/a.md");
    let start = editor::Msg::StartOn {
        text: "one\ntwo three".into(),
        path: path.into(),
    };
    edit(&mut d, start);
    edit(&mut d, editor::Msg::Mode(Mode::Write));
    let place = editor::Msg::Place {
        row: 1,
        col: 3,
        want_x: 9,
    };
    edit(&mut d, place);
    edit(&mut d, editor::Msg::Anchor((0, 1)));
    assert_eq!((d.edit_cursor(), d.edit_anchor()), ((1, 3), (0, 1)));
    assert_eq!(d.edit_selection(), Some(((0, 1), (1, 3))));
    assert_eq!(d.edit_selected_text().as_deref(), Some("ne\ntwo"));
    assert_eq!(d.edit_want_x(), Some(9));
    assert_eq!((d.edit_line(1), d.edit_line(2)), (Some("two three"), None));
    assert_eq!(d.edit_text(), "one\ntwo three");
    let say = Say {
        path: path.into(),
        line: 1,
        col: 2,
        key: "s1".into(),
        rewrite: false,
    };
    edit(&mut d, editor::Msg::StartSay(say));
    assert_eq!(d.say_key(), Some("s1"));
    edit(&mut d, editor::Msg::AsksExternal(true));
    let version = d.edit_version();
    assert_eq!(d.held_version(), Some((path, version)));
    assert_eq!(d.held_text().as_deref(), Some("one\ntwo three"));
    assert!(d.asks_external() && !d.edit_dirty());
    let outside = editor::Msg::External {
        path: path.into(),
        text: "one\ntwo four".into(),
    };
    edit(&mut d, outside);
    assert_ne!(d.edit_version(), version);
    let at = now();
    d.update(Msg::Editing(editing::Msg::Editor(editor::Msg::Touch)), at);
    assert_eq!(d.last_edit(), Some(at.instant));
    let later = at.instant + Duration::from_secs(5);
    assert_eq!(d.idle(later), Duration::from_secs(5));
    edit(&mut d, editor::Msg::OpenFloat { error: None });
    edit(&mut d, editor::Msg::TypeStr("x".into()));
    assert!(d.edit_dirty() && d.edit_text() != d.held_text().unwrap_or_default());
    assert_eq!(
        d.held_version().map(|(p, _)| p),
        Some(path),
        "the note pane holds it"
    );
}

/// The group with a document of read mode of the key 1 at `path` with the lines `lines`.
fn read_on(path: &str, lines: &[&str]) -> Docs {
    let mut d = Docs::default();
    let src = lines
        .iter()
        .map(|l| (l.to_string(), markdown::Mark::None))
        .collect();
    let change = DocumentChange {
        key: 1,
        path: path.into(),
        src,
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    };
    edit(&mut d, editor::Msg::Document(Box::new(change)));
    d
}

// COMP-2, COMP-4, NOTE-19, PANES-34, FIND-19, DOC-19: the group answers with the rows of read mode
// of the key and with the selection in them as the editor does; rows of another key are no rows.
#[test]
fn the_group_gives_the_rows_of_read_mode_of_a_key() {
    let lines = ["one two", "", "three"];
    let mut d = read_on("/r/a.md", &lines);
    d.update(
        Msg::Editing(editing::Msg::Reader(read::Msg::Place { row: 0, col: 0 })),
        now(),
    );
    d.update(Msg::Editing(editing::Msg::Reader(read::Msg::Select)), now());
    d.update(
        Msg::Editing(editing::Msg::Reader(read::Msg::MoveRows { by: 2 })),
        now(),
    );
    let src: Vec<String> = lines.map(String::from).to_vec();
    let key = Some(1);
    assert_eq!(d.read_row_text(key, 2), Some("three"));
    assert_eq!(d.read_row_of_line(key, 2), Some(2));
    assert!(!d.read_row_is_note(key, 0));
    assert_eq!(d.read_head_rows(key), 0);
    assert_eq!(d.read_selection_rows(key), (0, 2));
    assert_eq!(d.read_selection_text(key), "one two\n\nt");
    let seed = d.read_seed(key);
    assert!(seed.starts_with("one two\n"), "{seed:?}");
    assert!(!d.read_selects_in_table(key));
    assert_eq!(d.read_source_lines(key, &src, (2, 2)), (2, 2));
    let other = Some(2);
    assert_eq!(
        (d.read_row_text(other, 2), d.read_row_of_line(other, 2)),
        (None, None)
    );
    assert_eq!(
        (d.read_selection_text(other), d.read_seed(other)),
        (String::new(), String::new())
    );
    assert_eq!(d.read_source_lines(other, &src, (2, 2)), (0, 0));
}

// FLOAT-8, ACTIVE-2: a message of the editor for the screen goes to the note pane in write mode
// behind an open float, and the float in front keeps its cursor; the same message for the editor
// in front goes to the float.
#[test]
fn a_message_for_the_screen_goes_to_the_note_pane_behind_the_float() {
    use crate::core::shared::read_place::Pass;
    let mut d = Docs::default();
    let start = editor::Msg::StartOn {
        text: "one\ntwo".into(),
        path: "/r/a.md".into(),
    };
    edit(&mut d, start);
    edit(&mut d, editor::Msg::Mode(Mode::Write));
    edit(&mut d, editor::Msg::OpenFloat { error: None });
    d.update(Msg::editor_line(0, "float".into()), now());
    let float = d.cursor_in(Pass::Front);
    let screen = Msg::editor_cursor(1, 2).in_pass(Pass::Screen);
    d.update(screen, now());
    assert_eq!(d.cursor_in(Pass::Screen), (1, 2), "the note pane behind");
    assert_eq!(
        d.cursor_in(Pass::Front),
        float,
        "the float keeps its cursor"
    );
    d.update(Msg::editor_cursor(0, 3).in_pass(Pass::Front), now());
    assert_eq!(d.cursor_in(Pass::Front), (0, 3), "the float in front");
    assert_eq!(d.cursor_in(Pass::Screen), (1, 2));
}
