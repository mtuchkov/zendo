//! The plain answers of the docs group about the editor in front, with no root (COMP-4).
use super::Docs;
use crate::core::docs::Msg;
use crate::core::editor::{self, DocumentChange, Mode, read};
use crate::testing::now;
use crate::text::markdown;
use std::path::{Path, PathBuf};

fn edit(d: &mut Docs, msg: editor::Msg) {
    d.update(Msg::Editor(msg), now());
}

// COMP-2, COMP-4, ACTIVE-2, FLOAT-1: the group answers with the mode, the float and the file of the
// editor in front as its messages leave them.
#[test]
fn the_group_says_what_the_editor_in_front_writes() {
    let mut d = Docs::default();
    assert!(!d.writing() && !d.float_open() && d.edit_path().is_none());
    let start = editor::Msg::StartOn {
        text: "one\ntwo".into(),
        path: "/r/a.md".into(),
    };
    edit(&mut d, start);
    edit(&mut d, editor::Msg::Mode(Mode::Write));
    edit(&mut d, editor::Msg::Cursor { row: 1, col: 1 });
    assert!(d.writing());
    assert_eq!(d.edit_path(), Some(&PathBuf::from("/r/a.md")));
    assert_eq!(d.edit_lines(), ["one", "two"]);
    assert_eq!(d.edit_cursor(), (1, 1));
    assert!(!d.edit_dirty() && d.edit_selection().is_none());
    edit(&mut d, editor::Msg::OpenFloat { error: None });
    assert!(d.float_open() && !d.float_failed());
    assert_eq!(d.edit_path(), None, "the new note of the float has no file");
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
    let place = read::Msg::SetPlace {
        scroll: 1,
        row: 2,
        col: 3,
    };
    d.update(Msg::Reader(place), now());
    assert_eq!((d.read_scroll(), d.read_cursor()), (1, (2, 3)));
    assert!(!d.read_selects());
    d.update(Msg::Reader(read::Msg::Select), now());
    assert!(d.read_selects());
    let kept = d.read_place("a.md".into(), Some(Path::new("/r/a.md")));
    assert_eq!(
        (kept.path.as_str(), kept.scroll, kept.row, kept.col),
        ("a.md", 1, 2, 3)
    );
}
