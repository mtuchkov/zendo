//! The answers of the docs group about the map between the rows of read mode and the source lines,
//! with no root (COMP-4).
use super::Docs;
use crate::core::docs::Msg;
use crate::core::docs::editing;
use crate::core::docs::editing::editor::{self, Comments, DocumentChange, Pass, Say};
use crate::core::shared::editor_io::Body as DocumentBody;
use crate::core::times::now;
use crate::text::markdown;
use std::iter;
use std::path::Path;

fn edit(d: &mut Docs, msg: editor::Msg) {
    d.update(Msg::Editing(editing::Msg::Editor(msg)), now());
}

/// A change of the document of the key 1 at `path` with the lines `lines`, and `body`.
fn change(path: &str, lines: &[String], body: Option<DocumentBody>) -> DocumentChange {
    DocumentChange {
        key: 1,
        path: path.into(),
        src: lines
            .iter()
            .map(|l| (l.clone(), markdown::Mark::None))
            .collect(),
        body,
        width: 40,
        head: vec![],
        limit: None,
        live: None,
    }
}

fn lines(of: &[&str]) -> Vec<String> {
    of.iter().map(|l| l.to_string()).collect()
}

// COMP-2, COMP-4, NOTE-28, NOTE-25: the group maps a place of the rows of the key to the source and
// back, counts the lines of the rows, and tells the row of the mark of "say it here" in its file;
// rows of another key map nothing.
#[test]
fn the_group_maps_the_rows_of_a_key() {
    let src = lines(&["- one two three four five six seven eight", "", "nine"]);
    let mut d = Docs::default();
    let doc = change("/r/a.md", &src, None);
    edit(&mut d, editor::Msg::Document(Box::new(doc)));
    let key = Some(1);
    let shown = d.read_to_shown(key, &src, (2, 1));
    assert!(
        shown.0 > 2,
        "the item wraps: the rows are not the lines: {shown:?}"
    );
    assert_eq!(d.read_to_source(key, &src, shown), (2, 1));
    assert_eq!(d.read_line_count(key), 3);
    assert_eq!(d.read_to_source(Some(2), &src, shown), (0, 0));
    assert_eq!(d.read_line_count(None), 0);
    let at = Path::new("/r/a.md");
    assert_eq!(d.say_row_in(Pass::Front, at), None, "no mark");
    let say = Say {
        path: at.into(),
        line: 2,
        col: 1,
        key: "t".into(),
        rewrite: false,
    };
    edit(&mut d, editor::Msg::StartSay(say));
    assert_eq!(d.say_row_in(Pass::Front, at), Some(shown.0));
    assert_eq!(d.say_row_in(Pass::Screen, Path::new("/r/b.md")), None);
    assert_eq!(d.read_document_path(), Some(at));
    assert_eq!(Docs::default().read_document_path(), None);
}

// COMP-2, COMP-4, FILES-119, FILES-120: the group tells the comments of documentation of the held
// code file only for that file at that version, and which lines show as comments.
#[test]
fn the_group_tells_the_comments_of_the_held_code_file() {
    let src: Vec<String> = (0..20)
        .map(|i| match i {
            5..8 => "/// **ab**".to_string(),
            _ => format!("let x{i} = {i};"),
        })
        .collect();
    let mut d = Docs::default();
    let hold = editor::Msg::Hold {
        path: "/r/a.rs".into(),
        text: src.join("\n"),
    };
    edit(&mut d, hold);
    let body = Some(DocumentBody {
        stamp: 1,
        held: true,
        plain: false,
    });
    edit(
        &mut d,
        editor::Msg::Document(Box::new(change("/r/a.rs", &[], body))),
    );
    let (path, version) = d.held_version().map(|(p, v)| (p.to_path_buf(), v)).unwrap();
    assert_eq!(d.read_comments(&path, version), Some((false, None)));
    let comments = Comments {
        path: path.clone(),
        version: Some(version),
        lines: iter::once(5..8).collect(),
        rows: 0..20,
    };
    edit(&mut d, editor::Msg::Comments(Box::new(comments)));
    assert_eq!(d.read_comments(&path, version), Some((true, Some(version))));
    assert!(d.read_shows_comment(6) && !d.read_shows_comment(9));
    assert_eq!(d.read_comments(&path, version + 1), None, "another version");
    assert_eq!(d.read_comments(Path::new("/r/b.rs"), version), None);
}
