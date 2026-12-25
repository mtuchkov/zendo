//! The answers of the docs group for the fit of the screen, with no root (COMP-4).
use super::Docs;
use crate::core::docs::Msg;
use crate::core::docs::editing;
use crate::core::docs::editing::editor::{self, DocumentChange, Pass, TextPlace, read};
use crate::core::shared::editor_io::Body as DocumentBody;
use crate::core::times::now;
use crate::text::markdown;
use std::path::Path;

fn edit(d: &mut Docs, msg: editor::Msg) {
    d.update(Msg::Editing(editing::Msg::Editor(msg)), now());
}

/// A change of the document of the key `key` at `/r/a.md` with the lines `lines`.
fn change(key: u64, lines: &[&str]) -> DocumentChange {
    DocumentChange {
        key,
        path: "/r/a.md".into(),
        src: lines
            .iter()
            .map(|l| (l.to_string(), markdown::Mark::None))
            .collect(),
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    }
}

/// The group with a document of read mode of the key 1.
fn read_on(lines: &[&str]) -> Docs {
    let mut d = Docs::default();
    edit(&mut d, editor::Msg::Document(Box::new(change(1, lines))));
    d
}

/// The group in write mode on `n` lines whose document of write mode has the key 7, with the rows
/// `0..40` current and the live block of the first line.
fn written(n: usize) -> Docs {
    let mut d = Docs::default();
    let text: Vec<String> = (0..n).map(|i| format!("line {i}")).collect();
    let start = editor::Msg::StartOn {
        text: text.join("\n\n"),
        path: "/r/w.md".into(),
    };
    edit(&mut d, start);
    let change = DocumentChange {
        path: "/r/w.md".into(),
        limit: Some(0..40),
        live: Some((0, false)),
        ..change(7, &[])
    };
    edit(&mut d, editor::Msg::Written(Box::new(change)));
    d
}

// COMP-2, COMP-4, DOC-10, DOC-25, D22-3: the group tells the key of the document of read mode,
// whether rows of a key are current and whether a change names the text of before; none with no
// document.
#[test]
fn the_group_tells_the_document_of_read_mode() {
    let d = read_on(&["one", "", "two"]);
    assert_eq!(d.read_document_key(), Some(1));
    assert_eq!(d.read_rows_current(1, (0, 3)), Some(true));
    assert_eq!(d.read_rows_current(2, (0, 3)), None, "rows of another key");
    let a = Path::new("/r/a.md");
    assert!(d.read_same_text(1, 9, a) && !d.read_same_text(2, 9, a));
    assert!(!d.read_same_text(1, 9, Path::new("/r/b.md")));
    let none = Docs::default();
    assert_eq!(
        (none.read_document_key(), none.read_rows_current(1, (0, 1))),
        (None, None)
    );
    let mut stamped = Docs::default();
    let body = Some(DocumentBody {
        stamp: 5,
        held: true,
        plain: false,
    });
    let hold = editor::Msg::Hold {
        path: a.into(),
        text: "one\n\ntwo".into(),
    };
    edit(&mut stamped, hold);
    let with_stamp = DocumentChange {
        body,
        ..change(1, &[])
    };
    edit(&mut stamped, editor::Msg::Document(Box::new(with_stamp)));
    assert!(stamped.read_same_text(2, 5, a), "the stamp of the text");
}

// COMP-2, COMP-4, DOC-7, DOC-25, D22-1: the group tells the live block of the document of write
// mode of a key, whether its rows are current, the row that a render keeps and the move after it.
#[test]
fn the_group_tells_the_document_of_write_mode() {
    let mut d = written(100);
    let front = Pass::Front;
    assert_eq!(d.written_live_in(front, 7), Some(Some((0, false))));
    assert_eq!(d.written_live_in(front, 8), None, "another key");
    assert_eq!(d.written_current_in(front, 7, (0, 5)), Some(true));
    assert_eq!(d.written_current_in(front, 7, (150, 160)), Some(false));
    assert_eq!(d.written_current_in(front, 8, (0, 5)), None);
    assert_eq!(d.written_anchor_in(front, 0, (0, 10)), Some((0, (0, 0))));
    let moved = read::Msg::RowsMoved {
        scroll: 4,
        row: 4,
        anchor: None,
    };
    d.update(Msg::Editing(editing::Msg::Reader(moved)), now());
    let top = d.written_anchor_in(front, 0, (0, 10));
    assert_eq!(top, Some((4, (4, 0))), "the top row of the screen");
    assert!(matches!(
        d.written_moved_in(front, top),
        Some(Msg::Editing(editing::Msg::Reader(read::Msg::RowsMoved {
            scroll: 4,
            ..
        })))
    ));
    assert!(d.written_moved_in(front, None).is_none());
}

// COMP-2, COMP-4, DOC-4, D22-2: the group gives the messages of the editor that keep the place of
// the read cursor in the text and after a render of other blocks; with no document, none.
#[test]
fn the_group_gives_the_messages_that_keep_the_place_of_the_cursor() {
    let lines = ["one two", "", "three four"];
    let src: Vec<String> = lines.map(String::from).to_vec();
    let mut d = read_on(&lines);
    let doc = Path::new("/r/a.md");
    d.update(
        Msg::Editing(editing::Msg::Reader(read::Msg::Place { row: 2, col: 6 })),
        now(),
    );
    let msgs = d.text_place_in(Pass::Front, doc, &src);
    assert!(
        matches!(&msgs[..], [Msg::Editing(editing::Msg::Reader(read::Msg::Remember(at)))] if *at == TextPlace::at(doc.into(), 1, (2, 6))),
        "{msgs:?}"
    );
    let places = d.read_places_in(Pass::Front, 0).expect("current rows");
    assert_eq!((places.0, places.2), (2, None));
    let msgs = d.read_places_moved_in(Pass::Front, places, 1);
    assert!(
        matches!(
            &msgs[..],
            [Msg::Editing(editing::Msg::Reader(read::Msg::RowsMoved {
                row: 3,
                ..
            }))]
        ),
        "one row of a head more: {msgs:?}"
    );
    let none = Docs::default();
    assert!(none.text_place_in(Pass::Front, doc, &src).is_empty());
    assert_eq!(none.read_places_in(Pass::Front, 0), None);
    assert!(none.read_places_moved_in(Pass::Front, places, 0).is_empty());
}
