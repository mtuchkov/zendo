//! The answers of the editor for one pass, without an app (COMP-2, COMP-4).
use crate::core::docs::editing::editor::{Mode, Msg, Pass, Say, Writer, update};
use crate::core::shared::doc_facts::Save;
use crate::core::times;
use ratatui::layout::Rect;
use std::path::PathBuf;

fn held() -> Writer {
    let mut w = Writer::default();
    let hold = Msg::Hold {
        path: "/r/a.md".into(),
        text: "# A\n\ntext".into(),
    };
    update(&mut w, hold, times::now());
    w
}

// COMP-2, FLOAT-8, VIEW-1, ACTIVE-2: with a float open, the screen pass answers for the note pane
// behind it, in read mode and with its file, and the front for the float, in write mode with no
// file before its first save; with no float both answer for the note pane.
#[test]
fn each_pass_answers_for_its_editor() {
    let mut w = held();
    let at = times::now();
    for pass in [Pass::Screen, Pass::Front] {
        assert!(!w.writes_in(pass) && !w.float_in(pass), "{pass:?}");
        assert_eq!(w.path_in(pass), Some(&PathBuf::from("/r/a.md")));
    }
    update(&mut w, Msg::OpenFloat { error: None }, at);
    let rect = Rect::new(2, 3, 40, 10);
    update(&mut w, Msg::FloatRect(rect), at);
    assert!(!w.writes_in(Pass::Screen) && !w.float_in(Pass::Screen));
    assert!(w.writes_in(Pass::Front) && w.float_in(Pass::Front));
    assert_eq!(
        (w.path_in(Pass::Screen).is_some(), w.path_in(Pass::Front)),
        (true, None)
    );
    assert_eq!(
        (w.float_rect_in(Pass::Screen), w.float_rect_in(Pass::Front)),
        (None, Some(rect))
    );
    assert_eq!(
        (
            w.float_opened_in(Pass::Screen),
            w.float_opened_in(Pass::Front)
        ),
        (None, Some(at.local))
    );
    assert_eq!(w.text_in(Pass::Screen), "# A\n\ntext");
    assert_eq!(
        w.cursor_line_in(Pass::Front),
        Some(""),
        "the body line of a new note"
    );
    assert_ne!(w.text_in(Pass::Front), w.text_in(Pass::Screen));
}

// COMP-2, PROFILE-16: the error of a float that the notes turned off is an answer of the front only.
#[test]
fn the_error_of_the_float_is_of_the_front() {
    let mut w = held();
    let error = Some("no notes".to_string());
    update(&mut w, Msg::OpenFloat { error }, times::now());
    assert_eq!(w.float_error_in(Pass::Screen), None);
    assert_eq!(w.float_error_in(Pass::Front).as_deref(), Some("no notes"));
}

// COMP-2, COMP-4, VIEW-1: the edit, the version, the save and the selections of each pass are plain
// answers that follow the messages of the editor.
#[test]
fn each_pass_answers_with_its_edit_and_its_save() {
    let mut w = held();
    let at = times::now();
    update(&mut w, Msg::StartHeld, at);
    update(&mut w, Msg::Mode(Mode::Write), at);
    let before = w.version_in(Pass::Screen);
    assert_eq!(w.last_edit_in(Pass::Screen), None);
    let clean = Save {
        dirty: false,
        saved_at: None,
        file: true,
    };
    assert_eq!(w.save_in(Pass::Front), clean);
    update(&mut w, Msg::TypeStr("x".into()), at);
    update(&mut w, Msg::Touch, at);
    assert!(w.version_in(Pass::Front) > before);
    assert_eq!(w.last_edit_in(Pass::Front), Some(at.instant));
    assert!(w.save_in(Pass::Front).dirty, "a change that no save wrote");
    let saved = Msg::Saved {
        path: "/r/a.md".into(),
    };
    update(&mut w, saved, at);
    assert_eq!(w.save_in(Pass::Front).saved_at, Some(at.local));
    assert!(!w.text_selected_in(Pass::Front));
    let row = w.cursor_in(Pass::Front).0;
    update(&mut w, Msg::Anchor((0, 0)), at);
    update(&mut w, Msg::Cursor { row, col: 2 }, at);
    assert!(w.text_selected_in(Pass::Front));
    assert!(!w.read_selects_in(Pass::Front));
    assert_eq!(w.read_scroll_in(Pass::Screen), w.read_scroll());
}

// COMP-2, FLOAT-8: the lines, the cursor and the selection of write mode are of the editor of the
// pass: the float in front, the note pane on the screen behind it.
#[test]
fn each_pass_answers_with_its_lines_and_its_cursor() {
    let mut w = held();
    let at = times::now();
    update(&mut w, Msg::Cursor { row: 2, col: 2 }, at);
    update(&mut w, Msg::OpenFloat { error: None }, at);
    assert_eq!(w.lines_in(Pass::Screen), ["# A", "", "text"]);
    assert_eq!(w.lines_in(Pass::Front), ["# ", "", ""]);
    assert_eq!(
        (w.cursor_in(Pass::Screen), w.cursor_in(Pass::Front)),
        ((2, 2), (2, 0))
    );
    assert_eq!(w.selection_in(Pass::Front), None);
    update(&mut w, Msg::Anchor((0, 0)), at);
    assert_eq!(w.selection_in(Pass::Front), Some(((0, 0), (2, 0))));
    assert_eq!(w.selection_in(Pass::Screen), None);
}

// COMP-2: the mark of "say it here" answers with its line only in the file that it is in.
#[test]
fn the_mark_of_say_it_here_is_of_its_file() {
    let mut w = held();
    let at = times::now();
    let say = Say {
        path: "/r/a.md".into(),
        line: 2,
        col: 0,
        key: "s1".into(),
        rewrite: false,
    };
    update(&mut w, Msg::StartSay(say), at);
    assert_eq!(w.say_line_in(Pass::Screen), Some(2));
    update(&mut w, Msg::OpenFloat { error: None }, at);
    assert_eq!(w.say_line_in(Pass::Front), None, "the float has no file");
    assert_eq!(w.say_line_in(Pass::Screen), Some(2));
}

// FILES-129, COMP-4: the files whose text no save wrote are those of each editor, also of the
// float in front of the note pane: a saved float that has new text names its file.
#[test]
fn a_float_with_unsaved_text_names_its_file() {
    let mut w = held();
    let at = times::now();
    update(&mut w, Msg::OpenFloat { error: None }, at);
    update(&mut w, Msg::TypeStr("idea".into()), at);
    update(&mut w, Msg::Touch, at);
    let saved = Msg::Saved {
        path: "/r/docs/idea.md".into(),
    };
    update(&mut w, saved, at);
    assert!(
        w.unsaved_docs().is_empty(),
        "the float is saved, the pane reads"
    );
    update(&mut w, Msg::TypeStr(" more".into()), at);
    update(&mut w, Msg::Touch, at);
    assert_eq!(w.unsaved_docs(), [PathBuf::from("/r/docs/idea.md")]);
}
