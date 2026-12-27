//! The writer without an app (ADR 0008).
use super::{Duration, Float, NEW_NOTE, Path, PathBuf, Say, Writer};
use crate::core::docs::editing::editor;
use crate::core::times;
use crate::text::ink::Ink;
use crate::text::{ink, markdown};
use std::iter;
use std::ops::Range;
use zendo_test_support::testing;

// ADR 0008, FLOAT-17: a new note starts with an empty title line, the cursor on the first line of
// the body, and has no file; the save gives it one.
#[test]
fn a_new_note_has_no_file_until_the_save() {
    let mut w = Writer::default();
    assert!(w.editor().is_empty() && w.path().is_none());
    w.start_new();
    assert_eq!(
        (w.editor().text().as_str(), w.editor().row, w.editor().col),
        ("# \n\n", 2, 0)
    );
    w.editor_mut().type_str("Plan");
    assert!(w.editor().dirty && w.saved_at().is_none());
    w.saved("/r/docs/plan.md".into(), testing::clock().1);
    assert!(!w.editor().dirty && w.saved_at().is_some());
    assert_eq!(w.file(), Some(Path::new("/r/docs/plan.md")));
    w.not_saved();
    assert!(w.saved_at().is_none() && w.path().is_some());
}

// ADR 0008: write mode on a file takes its text and its path.
#[test]
fn write_mode_on_a_file_takes_its_text() {
    let mut w = Writer::default();
    w.start_on("# A\n\ntext", "/r/a.md".into());
    assert_eq!(w.editor().lines.len(), 3);
    assert_eq!(w.path(), Some(&PathBuf::from("/r/a.md")));
    w.start_new();
    assert!(w.path().is_none(), "a new note leaves the file");
}

// ADR 0008: the pause after the last edit is the time for the save.
#[test]
fn the_time_since_the_last_edit_counts_from_the_touch() {
    let mut w = Writer::default();
    let now = testing::now();
    w.touch(now - Duration::from_secs(5));
    assert!(w.idle(now) >= Duration::from_secs(5));
    w.touch(now);
    assert!(w.idle(now) < Duration::from_secs(1));
}

// ADR 0008, FLOAT-1, FLOAT-17: the float is a second editor: while it is open, the writer edits
// its new note; when it closes, the draft of the note pane is as it was.
#[test]
fn the_float_is_the_active_editor_while_it_is_open() {
    let mut w = Writer::default();
    w.start_on("behind", "/r/a.md".into());
    w.reader_mut().place(0, 3);
    w.open_float(Float::new(testing::clock().1, None));
    assert_eq!(
        (w.editor().text().as_str(), w.path(), w.reader().cursor()),
        (NEW_NOTE, None, (0, 0))
    );
    w.editor_mut().type_str("New");
    assert!(
        w.take_float()
            .is_some_and(|float| float.draft.editor.text().contains("New"))
    );
    assert_eq!(
        (w.editor().text().as_str(), w.file(), w.reader().cursor()),
        ("behind", Some(Path::new("/r/a.md")), (0, 3))
    );
    assert!(w.float().is_none() && w.take_float().is_none());
}

// ADR 0008, NOTE-25: the mark of "say it here" stays until its end.
#[test]
fn the_mark_stays_until_its_end() {
    let mut w = Writer::default();
    w.start_say(Say {
        path: "/r/a.md".into(),
        line: 3,
        col: 1,
        key: "(chat)".into(),
        rewrite: false,
    });
    assert_eq!(w.say().map(|s| (s.line, s.col)), Some((3, 1)));
    w.end_say();
    assert!(w.say().is_none());
}

/// The change of the document of the read view to the file `path` with the lines `lines`.
fn document_msg(path: &str, lines: &[&str]) -> editor::Msg {
    let src = lines
        .iter()
        .map(|l| (l.to_string(), markdown::Mark::None))
        .collect();
    let change = editor::DocumentChange {
        key: 1,
        path: path.into(),
        src,
        body: None,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    };
    editor::Msg::Document(Box::new(change))
}

// DOC-24, TICKET-7 (D28-9, D28-13): a change of the document of the read view to another file ends
// the ask of the first one: its late answer does not apply when the first file comes back with
// the version of the ask.
#[test]
fn a_change_to_another_file_ends_the_ask() {
    use crate::core::docs::editing::editor::{Annotated, Msg, News, update};
    use crate::text::markdown::Annotation;
    let mut w = Writer::default();
    let lines = ["fn one() {}", "fn two() {}"];
    update(&mut w, document_msg("/r/a.rs", &lines), times::now());
    update(&mut w, Msg::AskAnnotations(Vec::new()), times::now());
    let (ticket, version) = w.annotations_asked().expect("the ask of a.rs");
    update(
        &mut w,
        document_msg("/r/b.rs", &["fn other() {}"]),
        times::now(),
    );
    update(&mut w, document_msg("/r/a.rs", &lines), times::now());
    assert_eq!(
        w.document().map(|d| d.kept().edits()),
        Some(version),
        "a.rs again, with the version of the ask"
    );
    let row = vec![ink::Row::whole("Ann", Ink::default())];
    let late = Annotated {
        path: "/r/a.rs".into(),
        ticket,
        version,
        annotations: vec![Annotation::new(1, row, 1)],
    };
    update(
        &mut w,
        Msg::News(News::Annotated(Box::new(late))),
        times::now(),
    );
    assert_eq!(
        w.document().map(|d| d.kept().annotations().len()),
        Some(0),
        "the late answer is dropped"
    );
}

/// The places of one comment of documentation, its lines `lines`.
fn one(lines: Range<usize>) -> Vec<Range<usize>> {
    iter::once(lines).collect()
}

// FILES-124, DOC-21: when the places of the comments of documentation come after the file shows,
// the comments render and the top row of the screen keeps its text; the places of another version
// of the text, or of another file, change nothing (FILES-120).
#[test]
fn the_places_of_comments_keep_the_top_row() {
    use crate::core::docs::editing::editor::{Comments, DocumentChange, Msg, update};
    use crate::core::shared::editor_io::Body as DocumentBody;
    let lines: Vec<String> = (0..120)
        .map(|i| {
            if (45..58).contains(&i) {
                format!("/// {}", "**ab** ".repeat(13))
            } else {
                format!("let x{i} = {i};")
            }
        })
        .collect();
    let mut w = Writer::default();
    w.hold(&lines.join("\n"), "/r/a.rs".into());
    let change = DocumentChange {
        key: 1,
        path: "/r/a.rs".into(),
        src: Vec::new(),
        body: Some(DocumentBody {
            stamp: 1,
            held: true,
            plain: false,
        }),
        width: 50,
        head: vec![],
        limit: None,
        live: None,
    };
    update(&mut w, Msg::Document(Box::new(change)), times::now());
    let top = w.document().expect("a document").kept().row_of_line(60);
    w.reader_mut().rows_moved(top, top + 2, None);
    let text = |w: &Writer, row: usize| {
        w.document()
            .and_then(|d| d.geometry().text.get(row).cloned())
    };
    let (before, version) = (text(&w, top), w.document().and_then(|d| d.version()));
    assert_eq!(before.as_deref(), Some("let x60 = 60;"));
    let comments = |path: &str, version: Option<u64>| {
        Msg::Comments(Box::new(Comments {
            path: path.into(),
            version,
            lines: one(45..58),
            rows: 40..100,
        }))
    };
    update(
        &mut w,
        comments("/r/a.rs", version.map(|v| v + 1)),
        times::now(),
    );
    update(&mut w, comments("/r/b.rs", version), times::now());
    assert_eq!(
        (
            w.reader().scroll(),
            text(&w, 45).as_deref().map(|t| t.starts_with("///"))
        ),
        (top, Some(true)),
        "nothing changed"
    );
    update(&mut w, comments("/r/a.rs", version), times::now());
    assert_ne!(w.reader().scroll(), top, "the rows above the screen moved");
    assert_eq!(
        text(&w, w.reader().scroll()),
        before,
        "the top row keeps its text"
    );
    assert_eq!(
        text(&w, w.reader().row()).as_deref(),
        Some("let x62 = 62;"),
        "the cursor keeps its line"
    );
}
