//! The answers of the editor about the map between the rows of read mode and the source lines,
//! without an app (COMP-2, COMP-4, NOTE-28).
use crate::core::docs::editing::editor::read::tests::writer_of;
use crate::core::docs::editing::editor::{self, Pass, Say};
use crate::core::times;
use std::iter;
use std::path::Path;

/// The source lines of the rows of `writer_of`.
fn src(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|l| l.to_string()).collect()
}

// COMP-2, NOTE-28: a place of the rows of the key maps to its source line and char, and back.
#[test]
fn the_editor_maps_its_rows_of_a_key_to_the_source_and_back() {
    let lines = ["one two", "", "three"];
    let w = writer_of(&lines);
    let key = Some(1);
    assert_eq!(w.read_to_source(key, &src(&lines), (2, 3)), (2, 3));
    assert_eq!(w.read_to_shown(key, &src(&lines), (2, 3)), (2, 3));
    assert_eq!(w.read_to_source(key, &src(&lines), (0, 4)), (0, 4));
    assert_eq!(w.read_line_count(key), 3, "a row of each source line");
}

// COMP-2, FAIL-1: rows of another key are no rows: a place maps to the start, and no line counts.
#[test]
fn rows_of_another_key_map_nothing() {
    let lines = ["one two", "", "three"];
    let w = writer_of(&lines);
    assert_eq!(w.read_to_source(Some(2), &src(&lines), (2, 3)), (0, 0));
    assert_eq!(w.read_to_shown(None, &src(&lines), (2, 3)), (0, 0));
    assert_eq!(w.read_line_count(Some(2)), 0);
}

// COMP-2, NOTE-25: the row of the mark of "say it here" is an answer only in the file of the mark.
#[test]
fn the_editor_tells_the_row_of_the_say_mark_in_its_file() {
    let mut w = writer_of(&["one", "", "three"]);
    assert_eq!(
        w.say_row_in(Pass::Front, Path::new("/r/a.md")),
        None,
        "no mark"
    );
    let say = Say {
        path: "/r/a.md".into(),
        line: 2,
        col: 1,
        key: "t".into(),
        rewrite: false,
    };
    editor::update(&mut w, editor::Msg::StartSay(say), times::now());
    assert_eq!(w.say_row_in(Pass::Front, Path::new("/r/a.md")), Some(2));
    assert_eq!(w.say_row_in(Pass::Screen, Path::new("/r/a.md")), Some(2));
    assert_eq!(w.say_row_in(Pass::Front, Path::new("/r/b.md")), None);
}

// COMP-2, FILES-119: the file of the document of the read view; a line of prose is no comment.
#[test]
fn the_editor_tells_the_file_of_its_document_and_its_comments() {
    let w = writer_of(&["one"]);
    assert_eq!(w.read_document_path(), Some(Path::new("/r/a.md")));
    assert!(!w.read_shows_comment(0));
    assert_eq!(editor::Writer::default().read_document_path(), None);
}

// COMP-2, FILES-119, FILES-120: the comments of documentation of the held code file are an answer
// only for that file at that version; their lines show as comments.
#[test]
fn the_editor_tells_the_comments_of_its_held_code_file() {
    use crate::core::docs::editing::editor::{Comments, DocumentChange, Msg, Writer, update};
    use crate::core::shared::editor_io::Body as DocumentBody;
    let lines: Vec<String> = (0..20)
        .map(|i| match i {
            5..8 => "/// **ab**".to_string(),
            _ => format!("let x{i} = {i};"),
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
    let (path, version) = w.held_version().map(|(p, v)| (p.to_path_buf(), v)).unwrap();
    assert_eq!(w.read_comments(&path, version), Some((false, None)));
    let comments = Comments {
        path: path.clone(),
        version: Some(version),
        lines: iter::once(5..8).collect(),
        rows: 0..20,
    };
    update(&mut w, Msg::Comments(Box::new(comments)), times::now());
    assert_eq!(w.read_comments(&path, version), Some((true, Some(version))));
    assert!(w.read_shows_comment(6) && !w.read_shows_comment(9));
    assert_eq!(w.read_comments(&path, version + 1), None, "another version");
    assert_eq!(w.read_comments(Path::new("/r/b.rs"), version), None);
}

// NOTE-28: on rows that are not the lines, a wrapped item, a place maps to its own source line and
// back: the map follows the rows.
#[test]
fn the_map_follows_rows_that_are_not_the_lines() {
    let lines = [
        "- one two three four five six seven eight nine ten eleven",
        "",
        "twelve",
    ];
    let w = writer_of(&lines);
    let key = Some(1);
    let shown = w.read_to_shown(key, &src(&lines), (2, 1));
    assert!(shown.0 > 2, "the item wraps: {shown:?}");
    assert_eq!(w.read_to_source(key, &src(&lines), shown), (2, 1));
    assert_eq!(
        w.read_to_source(key, &src(&lines), (1, 0)).0,
        0,
        "the second row of the item"
    );
}
