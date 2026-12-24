//! The new note in a float, with the model of a test and its commands.
use crate::core::app::new::tests;
use crate::core::app::{Cmd, files, float, step};
use crate::core::docs;
use crate::core::docs::editor;

/// The writes that `cmds` ask for.
fn writes(cmds: &[Cmd]) -> usize {
    let write = |cmd: &&Cmd| matches!(cmd, Cmd::Docs(docs::Cmd::Writes(_)));
    cmds.iter().filter(write).count()
}

// PROFILE-16: with the notes off, a text that came into the float all the same is no note: the
// save and the close of the float ask for no write. The core only puts a text into the float in
// write mode; the test puts it there with the message of the editor, which a test of the user
// cannot send (CORE-3).
#[test]
fn the_float_with_the_notes_off_writes_no_text() {
    let mut app = tests::app();
    app.cfg.notes_off = Some("notes: missing field `machine`: notes are off".into());
    step::run(&mut app, float::open_float);
    let typed = editor::Msg::TypeStr("Typed text.".into());
    drop(app.docs.update(docs::Msg::Editor(typed), app.now));
    assert!(
        app.docs.writer().editor().text().contains("Typed text."),
        "the text is in the float"
    );
    assert_eq!(
        writes(&step::run(&mut app, files::save).1),
        0,
        "the save writes no note"
    );
    assert_eq!(
        writes(&step::run(&mut app, float::close_float).1),
        0,
        "the close writes no note"
    );
    assert!(app.docs.writer().float().is_none(), "the float closed");
}
