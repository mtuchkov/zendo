//! The answers of the editor to the fit of the screen, without an app (COMP-2, COMP-4, DOC-10,
//! DOC-25, D22-1).
use crate::core::docs::editing::editor::read::tests::writer_of;
use crate::core::docs::editing::editor::read::{self, Msg as ReadMsg};
use crate::core::docs::editing::editor::{self, DocumentChange, Pass, Writer};
use crate::core::shared::editor_io::Body as DocumentBody;
use crate::core::times;
use std::ops::Range;
use std::path::Path;

/// A writer in write mode on `n` lines whose document of write mode has the key 7, with the rows
/// `limit` current and the live block of the line `live`.
fn written(n: usize, limit: Range<usize>, live: usize) -> Writer {
    let text: Vec<String> = (0..n).map(|i| format!("line {i}")).collect();
    let mut w = Writer::default();
    w.start_on(&text.join("\n\n"), "/r/w.md".into());
    let change = DocumentChange {
        key: 7,
        path: "/r/w.md".into(),
        src: Vec::new(),
        body: None,
        width: 40,
        head: vec![],
        limit: Some(limit),
        live: Some((live, false)),
    };
    editor::update(&mut w, editor::Msg::Written(Box::new(change)), times::now());
    w
}

// COMP-2, DOC-10, DOC-25: the key of the document of read mode, whether rows of a key are current,
// and whether a change names the text of before: answers of the document, none without one.
#[test]
fn the_editor_tells_the_document_of_its_read_view() {
    let w = writer_of(&["one", "", "two"]);
    assert_eq!(w.read_document_key(), Some(1));
    assert_eq!(w.read_rows_current(1, (0, 3)), Some(true));
    assert_eq!(w.read_rows_current(2, (0, 3)), None, "rows of another key");
    let a = Path::new("/r/a.md");
    assert!(w.read_same_text(1, 9, a), "the same key");
    assert!(!w.read_same_text(2, 9, a), "another key and no stamp");
    assert!(
        !w.read_same_text(1, 9, Path::new("/r/b.md")),
        "another file"
    );
    let none = Writer::default();
    assert_eq!(
        (none.read_document_key(), none.read_rows_current(1, (0, 1))),
        (None, None)
    );
}

// COMP-2, DOC-1, BUDGET-1: a change with the stamp of the text of the document names that text,
// also under another key.
#[test]
fn a_stamp_names_the_text_of_before() {
    let mut w = Writer::default();
    w.hold("one\n\ntwo", "/r/a.md".into());
    let change = DocumentChange {
        key: 1,
        path: "/r/a.md".into(),
        src: Vec::new(),
        body: Some(DocumentBody {
            stamp: 5,
            held: true,
            plain: false,
        }),
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    };
    editor::update(
        &mut w,
        editor::Msg::Document(Box::new(change)),
        times::now(),
    );
    assert!(w.read_same_text(2, 5, Path::new("/r/a.md")));
    assert!(!w.read_same_text(2, 6, Path::new("/r/a.md")));
}

// COMP-2, DOC-7, DOC-25, MODEL-7: write mode tells the live block of its document of a key, and
// whether rows of that key are current.
#[test]
fn the_editor_tells_the_document_of_write_mode() {
    let w = written(100, 0..10, 2);
    assert_eq!(w.written_live_in(Pass::Front, 7), Some(Some((2, false))));
    assert_eq!(w.written_live_in(Pass::Front, 8), None, "another key");
    assert_eq!(w.written_current_in(Pass::Front, 7, (0, 5)), Some(true));
    assert_eq!(
        w.written_current_in(Pass::Front, 7, (150, 160)),
        Some(false)
    );
    assert_eq!(w.written_current_in(Pass::Front, 8, (0, 5)), None);
}

// COMP-2, D22-1: the row that a render of write mode keeps is the line of the cursor while it is
// on the screen, else the top row of the screen; after the render the scroll moves by the rows
// that the blocks above gained or lost.
#[test]
fn write_mode_keeps_the_row_of_its_cursor_through_a_render() {
    let mut w = written(100, 0..40, 0);
    let (row, place) = w
        .written_anchor_in(Pass::Front, 0, (0, 10))
        .expect("the cursor on the screen");
    assert_eq!((row, place), (0, (0, 0)), "the line of the cursor");
    read::update(
        &mut w,
        ReadMsg::RowsMoved {
            scroll: 4,
            row: 4,
            anchor: None,
        },
        times::now().instant,
    );
    let top = w.written_anchor_in(Pass::Front, 0, (0, 10));
    assert_eq!(
        top,
        Some((4, (4, 0))),
        "the top row of the screen: its source line"
    );
    assert_eq!(
        w.written_anchor_in(Pass::Front, 6, (0, 10)),
        None,
        "in the head"
    );
    let moved = w.written_moved_in(Pass::Front, top);
    assert!(
        matches!(
            moved,
            Some(ReadMsg::RowsMoved {
                scroll: 4,
                row: 4,
                anchor: None
            })
        ),
        "the same rows: the scroll stays"
    );
    assert!(w.written_moved_in(Pass::Front, None).is_none());
}

// D22-1: after a render that gave the blocks above the top row of the screen more rows, the scroll
// moves down by those rows, so that the text stays where it was on the screen.
#[test]
fn write_mode_keeps_the_text_on_the_screen_after_rows_above_it_grew() {
    let mut w = written(100, 0..40, 0);
    let moved = ReadMsg::RowsMoved {
        scroll: 10,
        row: 10,
        anchor: None,
    };
    read::update(&mut w, moved, times::now().instant);
    let top = w.written_anchor_in(Pass::Front, 0, (0, 10));
    let (row, _) = top.expect("the top row of the screen");
    editor::update(
        &mut w,
        editor::Msg::TypeStr("word ".repeat(40)),
        times::now(),
    );
    let change = DocumentChange {
        key: 8,
        path: "/r/w.md".into(),
        src: Vec::new(),
        body: None,
        width: 40,
        head: vec![],
        limit: Some(0..40),
        live: Some((0, false)),
    };
    editor::update(&mut w, editor::Msg::Written(Box::new(change)), times::now());
    let Some(ReadMsg::RowsMoved { scroll, .. }) = w.written_moved_in(Pass::Front, top) else {
        panic!("a move of the view");
    };
    assert!(
        scroll > 10,
        "the rows of the long first line above row {row}: {scroll}"
    );
}
