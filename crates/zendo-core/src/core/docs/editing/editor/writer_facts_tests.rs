//! The answers of the editor to its parent, without an app (COMP-2, COMP-4).
use crate::core::docs::editing::editor::read::tests::writer_of;
use crate::core::docs::editing::editor::{self, Mode, Say, TextPlace, read};
use crate::core::shared::state::LastDoc;
use crate::core::times;
use std::path::Path;

// COMP-2, ACTIVE-2, FLOAT-1, PROFILE-16: the mode and the float are plain answers that follow the
// messages of the editor: the float in front is in write mode, and tells when it shows an error.
#[test]
fn the_editor_tells_its_mode_and_its_float() {
    let mut w = writer_of(&["one"]);
    let at = times::now();
    assert!(!w.writing() && !w.float_open() && !w.float_failed());
    assert_eq!(w.float_opened(), None);
    editor::update(&mut w, editor::Msg::Mode(Mode::Write), at);
    assert!(w.writing());
    editor::update(&mut w, editor::Msg::Mode(Mode::Read), at);
    editor::update(&mut w, editor::Msg::OpenFloat { error: None }, at);
    assert!(w.float_open() && w.writing() && !w.float_failed());
    assert_eq!(w.float_opened(), Some(at.local), "the time of the update");
    editor::update(&mut w, editor::Msg::CloseFloat, at);
    let error = Some("no notes".to_string());
    editor::update(&mut w, editor::Msg::OpenFloat { error }, at);
    assert!(w.float_failed());
}

// COMP-2: the mark of "say it here" answers with the thread that it is for, until it ends.
#[test]
fn the_editor_tells_the_thread_of_its_mark() {
    let mut w = writer_of(&["one"]);
    let at = times::now();
    assert_eq!(w.say_key(), None);
    let say = Say {
        path: "/r/a.md".into(),
        line: 0,
        col: 0,
        key: "s1".into(),
        rewrite: false,
    };
    editor::update(&mut w, editor::Msg::StartSay(say), at);
    assert_eq!(w.say_key(), Some("s1"));
    editor::update(&mut w, editor::Msg::EndSay, at);
    assert_eq!(w.say_key(), None);
}

// COMP-4, NOTE-27: the mark waits for the turn of its own question: the first question that the
// user sends from the chat input of its thread after the mark. The end of a turn before that
// question, of another question, or in another thread leaves the mark; the end of the turn of its
// question removes it.
#[test]
fn the_mark_ends_only_with_the_turn_of_its_question() {
    let mut w = writer_of(&["one"]);
    let at = times::now();
    let say = Say {
        path: "/r/a.md".into(),
        line: 0,
        col: 0,
        key: "s1".into(),
        rewrite: false,
    };
    let mut up = |msg| drop(editor::update(&mut w, msg, at));
    up(editor::Msg::StartSay(say));
    let ended = |key: &str, n| editor::Msg::SayTurnEnded { key: key.into(), n };
    let numbered = |key: &str, n| editor::Msg::SayNumbered { key: key.into(), n };
    let sent = |key: &str| editor::Msg::SaySent(key.into());
    up(ended("s1", Some(3)));
    up(ended("s1", None));
    // A question that the user did not send, as a message of the board, and one of another thread.
    up(numbered("s1", 4));
    up(sent("s2"));
    up(numbered("s2", 5));
    // The question of the mark, then one more.
    up(sent("s1"));
    up(numbered("s1", 6));
    up(sent("s1"));
    up(numbered("s1", 7));
    for (key, n) in [("s1", 4), ("s1", 5), ("s1", 7), ("s2", 6)] {
        up(ended(key, Some(n)));
    }
    assert_eq!(w.say_key(), Some("s1"), "no turn of its question ended");
    editor::update(&mut w, ended("s1", Some(6)), at);
    assert_eq!(w.say_key(), None, "the turn of its question ended");
}

// COMP-4, NOTE-27: the question of the mark goes back into the chat input from the queue, so its
// turn never runs: the user sends it again, and the end of the turn of that question ends the
// mark. Questions of the thread that go back without the question of the mark change nothing.
#[test]
fn the_mark_takes_its_question_again_when_it_goes_back_into_the_input() {
    let mut w = writer_of(&["one"]);
    let at = times::now();
    let say = Say {
        path: "/r/a.md".into(),
        line: 0,
        col: 0,
        key: "s1".into(),
        rewrite: false,
    };
    let mut up = |msg| drop(editor::update(&mut w, msg, at));
    up(editor::Msg::StartSay(say));
    let sent = |n| {
        [
            editor::Msg::SaySent("s1".into()),
            editor::Msg::SayNumbered {
                key: "s1".into(),
                n,
            },
        ]
    };
    let back = |key: &str, ns: Vec<usize>| editor::Msg::SayWithdrawn {
        key: key.into(),
        ns,
    };
    sent(4).into_iter().for_each(&mut up);
    up(back("s1", vec![2, 3]));
    up(back("s2", vec![4]));
    up(back("s1", vec![4, 5]));
    sent(6).into_iter().for_each(&mut up);
    up(editor::Msg::SayTurnEnded {
        key: "s1".into(),
        n: Some(4),
    });
    assert_eq!(
        w.say_key(),
        Some("s1"),
        "the question that went back does not run"
    );
    editor::update(
        &mut w,
        editor::Msg::SayTurnEnded {
            key: "s1".into(),
            n: Some(6),
        },
        at,
    );
    assert_eq!(
        w.say_key(),
        None,
        "the turn of the question sent again ended"
    );
}

// COMP-2, DOC-4: the read cursor, its selection and its place are plain answers; the place in the
// text is only for the document whose rows made it, and not while the cursor is in the head.
#[test]
fn the_editor_tells_the_place_of_its_read_cursor() {
    let mut w = writer_of(&["one two", "", "three four"]);
    let at = times::now().instant;
    assert_eq!(w.read_last_row(), Some(2), "three rows, no head");
    let place = read::Msg::SetPlace {
        scroll: 1,
        row: 2,
        col: 3,
    };
    read::update(&mut w, place, at);
    assert_eq!((w.read_scroll(), w.read_cursor()), (1, (2, 3)));
    assert!(!w.read_selects() && w.read_selection().is_none());
    read::update(&mut w, read::Msg::Select, at);
    read::update(&mut w, read::Msg::MoveRows { by: -2 }, at);
    assert!(w.read_selects());
    assert_eq!(
        w.read_selection(),
        Some(((0, 3), (2, 3))),
        "the start comes first"
    );
    let place = read::Msg::SetPlace {
        scroll: 1,
        row: 2,
        col: 3,
    };
    read::update(&mut w, place, at);
    let text = TextPlace::at("/r/a.md".into(), 1, (2, 1));
    read::update(&mut w, read::Msg::Remember(text), at);
    let a = Some(Path::new("/r/a.md"));
    let kept = LastDoc {
        path: "a.md".into(),
        scroll: 1,
        row: 2,
        col: 3,
        text: Some((2, 1)),
        ..LastDoc::default()
    };
    assert_eq!(w.read_place("a.md".into(), a), kept);
    let other = w.read_place("a.md".into(), Some(Path::new("/r/b.md")));
    assert_eq!(other.text, None, "the rows of another document");
}

// COMP-2, UNDO-12, DOC-1: the text of write mode answers with its lines, its cursor, its version
// and whether a save waits, and the note pane with the document that it holds; the next undo of a
// typed char is no change of another writer.
#[test]
fn the_editor_tells_its_text_and_its_cursor() {
    let mut w = writer_of(&["one"]);
    let at = times::now();
    let start = editor::Msg::StartOn {
        text: "one\ntwo".into(),
        path: "/r/a.md".into(),
    };
    editor::update(&mut w, start, at);
    editor::update(&mut w, editor::Msg::Cursor { row: 1, col: 2 }, at);
    assert_eq!(w.edit_lines(), ["one", "two"]);
    assert_eq!((w.edit_line(1), w.edit_line(2)), (Some("two"), None));
    assert_eq!(w.edit_text(), "one\ntwo");
    assert_eq!(w.edit_cursor(), (1, 2));
    assert!(!w.edit_dirty());
    assert_eq!(
        w.held_version(),
        Some((Path::new("/r/a.md"), w.edit_version()))
    );
    assert_eq!(w.held_text().as_deref(), Some("one\ntwo"));
    let (version, now) = (w.edit_version(), at.instant);
    editor::update(&mut w, editor::Msg::TypeStr("x".into()), at);
    assert!(w.edit_dirty() && !w.undoes_external());
    assert_ne!(w.edit_version(), version, "an edit gives a new version");
    editor::update(&mut w, editor::Msg::Touch, at);
    assert_eq!(w.last_edit(), Some(now));
}

// COMP-2, NOTE-19: the selection of write mode answers with its other end, its ends in order and its
// text; with no selection the other end is the cursor. A place by the rows keeps its column.
#[test]
fn the_editor_tells_its_selection_of_write_mode() {
    let mut w = writer_of(&["one"]);
    let at = times::now();
    let start = editor::Msg::StartOn {
        text: "one two".into(),
        path: "/r/a.md".into(),
    };
    editor::update(&mut w, start, at);
    let place = editor::Msg::Place {
        row: 0,
        col: 5,
        want_x: 7,
    };
    editor::update(&mut w, place, at);
    assert_eq!(w.edit_anchor(), (0, 5));
    assert_eq!((w.edit_selection(), w.edit_selected_text()), (None, None));
    assert_eq!(w.edit_want_x(), Some(7));
    editor::update(&mut w, editor::Msg::Anchor((0, 1)), at);
    assert_eq!(w.edit_anchor(), (0, 1));
    assert_eq!(w.edit_selection(), Some(((0, 1), (0, 5))));
    assert_eq!(w.edit_selected_text().as_deref(), Some("ne t"));
}
