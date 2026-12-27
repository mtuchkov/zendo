//! The plain answers of the docs group about the editor of one pass, with no root (COMP-4).
use super::Docs;
use crate::core::docs::Msg;
use crate::core::docs::editing;
use crate::core::docs::editing::editor::{self, DocumentChange, Pass};
use crate::core::times::now;
use crate::text::markdown;
use std::path::{Path, PathBuf};

fn edit(d: &mut Docs, msg: editor::Msg) {
    d.update(Msg::Editing(editing::Msg::Editor(msg)), now());
}

// COMP-2, COMP-4, FLOAT-8, PROFILE-16: while a float is open, the group answers for the note pane
// on the screen pass and for the float in front, as the messages of the editor leave them.
#[test]
fn the_group_answers_for_the_editor_of_each_pass() {
    let mut d = Docs::default();
    let hold = editor::Msg::Hold {
        path: "/r/a.md".into(),
        text: "# A\n\ntext".into(),
    };
    edit(&mut d, hold);
    let error = Some("no notes".to_string());
    edit(&mut d, editor::Msg::OpenFloat { error });
    let (screen, front) = (Pass::Screen, Pass::Front);
    assert!(!d.writes_in(screen) && d.writes_in(front));
    assert!(!d.float_in(screen) && d.float_in(front));
    assert_eq!(d.path_in(screen), Some(&PathBuf::from("/r/a.md")));
    assert_eq!(d.path_in(front), None);
    assert_eq!(d.float_error_in(front).as_deref(), Some("no notes"));
    assert_eq!(d.float_opened_in(screen), None);
    assert!(d.float_opened_in(front).is_some() && d.float_rect_in(front).is_some());
    assert_eq!(d.text_in(screen), "# A\n\ntext");
    assert!(d.cursor_line_in(screen).is_some());
    assert_eq!(d.lines_in(screen), ["# A", "", "text"]);
    assert_eq!((d.cursor_in(front), d.selection_in(front)), ((2, 0), None));
    assert_eq!(d.say_line_in(screen), None);
    assert!(!d.save_in(screen).dirty && d.save_in(screen).file);
    assert!(!d.save_in(front).file, "a new note has no file");
    assert!(!d.text_selected_in(front) && !d.read_selects_in(screen));
    assert_eq!((d.read_scroll_in(screen), d.last_edit_in(front)), (0, None));
    assert_ne!(d.text_in(front), d.text_in(screen));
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

// COMP-2, COMP-4, DOC-3, ASYNC-4: the group gives the asks of the editor of each pass for the code of
// its window, and none for a document with no code.
#[test]
fn the_group_gives_the_asks_for_the_code_of_the_window() {
    let code = read_on("/r/a.md", &["# A", "", "```rust", "fn main() {}", "```"]);
    let asked = code.highlight_asks_in(Pass::Front, 10);
    assert_eq!(asked.len(), 1, "one run of code");
    assert_eq!(asked[0].lang, "rust");
    assert_eq!(code.highlight_asks_in(Pass::Screen, 10).len(), 1);
    let prose = read_on("/r/b.md", &["# B", "", "text"]);
    assert!(prose.highlight_asks_in(Pass::Front, 10).is_empty());
}

// COMP-2, COMP-4, LINK-5: the group gives the run of a line of the code file of the editor only
// for that file with that text at that line.
#[test]
fn the_group_gives_the_run_of_a_line_of_code() {
    let d = read_on("/r/a.rs", &["fn main() {", "    let x = 1;", "}"]);
    let path = Path::new("/r/a.rs");
    let run = d
        .code_line_run((path, 1), "    let x = 1;")
        .expect("the run of the line");
    assert_eq!((run.lang.as_str(), run.line), ("rs", 1));
    assert!(!run.hashes.is_empty());
    assert_eq!(d.code_line_run((path, 1), "other text"), None);
    assert_eq!(
        d.code_line_run((Path::new("/r/b.rs"), 1), "    let x = 1;"),
        None
    );
}

// COMP-2, COMP-4, VIEW-1: the version of the text of each pass is the one of its editor: an edit of
// the float gives the float a new version and leaves the note pane behind it.
#[test]
fn the_group_gives_the_version_of_each_pass() {
    let mut d = Docs::default();
    let hold = editor::Msg::Hold {
        path: "/r/a.md".into(),
        text: "# A\n\ntext".into(),
    };
    edit(&mut d, hold);
    edit(&mut d, editor::Msg::OpenFloat { error: None });
    let (screen, front) = (d.version_in(Pass::Screen), d.version_in(Pass::Front));
    edit(&mut d, editor::Msg::TypeStr("x".into()));
    assert_eq!(d.version_in(Pass::Screen), screen);
    assert_ne!(d.version_in(Pass::Front), front);
    assert_eq!(d.edit_version(), d.version_in(Pass::Front));
}
