//! The two passes of a reader of the writer.
use super::{Mode, Pass, PathBuf, Writer};
use crate::core::docs::editing::editor::writer::NEW_NOTE;
use crate::core::docs::editing::editor::{Msg, update};
use crate::core::times;
use std::ptr;

// FLOAT-8, VIEW-1: with a float open, the screen sees the note pane as its editor, with its
// mode, its reader and its file, and no float; in front, the float is the editor. Reading a pass
// changes nothing: the writer is borrowed.
#[test]
fn the_screen_sees_the_note_pane_and_the_front_sees_the_float() {
    let mut w = Writer::default();
    update(
        &mut w,
        Msg::Hold {
            path: "/r/a.md".into(),
            text: "# A\n\ntext".into(),
        },
        times::now(),
    );
    let both = |w: &Writer| {
        (
            w.seen(Pass::Screen).path().cloned(),
            w.seen(Pass::Front).path().cloned(),
        )
    };
    assert_eq!(
        both(&w),
        (Some("/r/a.md".into()), Some("/r/a.md".into())),
        "no float: one editor"
    );
    update(&mut w, Msg::OpenFloat { error: None }, times::now());
    let (screen, front) = (w.seen(Pass::Screen), w.seen(Pass::Front));
    assert!(screen.float().is_none() && screen.float_number().is_none() && front.float().is_some());
    assert_eq!((screen.mode(), front.mode()), (Mode::Read, Mode::Write));
    assert_eq!(
        (screen.path(), front.path()),
        (Some(&PathBuf::from("/r/a.md")), None)
    );
    assert_eq!(
        (
            screen.editor().text().as_str(),
            front.editor().text().as_str()
        ),
        ("# A\n\ntext", NEW_NOTE)
    );
    assert!(
        !ptr::eq(screen.reader(), front.reader()),
        "each editor has its reader"
    );
    assert_eq!(
        (w.mode(), w.path()),
        (front.mode(), front.path()),
        "the writer itself is the front"
    );
}
