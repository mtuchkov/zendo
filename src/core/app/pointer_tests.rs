//! The pointer in the app: the root gives it its messages and does what it tells (COMP-3,
//! COMP-5, COMP-6).
use super::*;
use ratatui::layout::Rect;

/// The app with a final selection of the note.
fn selected() -> (App, Selection) {
    let mut app = crate::core::app::new::tests::app();
    let start = Selection::start(Region::Note, Rect::new(0, 0, 80, 20), 2, 3);
    app.pointer.update(PointerMsg::Press(Some(start)));
    let none = KeyModifiers::NONE;
    let drag = PointerMsg::Drag {
        moved: (7, 0),
        mods: none,
    };
    app.pointer.update(drag);
    app.pointer.update(PointerMsg::Release(none, true));
    let Some(selection) = app.pointer.view().sel() else {
        panic!("a final selection")
    };
    (app, selection)
}

// MOUSE-2, COMP-6: the root gives the read of the screen that the pointer asks for to the runtime.
#[test]
fn the_root_gives_the_read_of_the_screen_to_the_runtime() {
    let (mut app, selection) = selected();
    let at = app.now;
    let cmds = crate::core::app::step::update(&mut app, Msg::Mouse(PointerMsg::ReadScreen), at);
    let reads: Vec<&Cmd> = cmds
        .iter()
        .filter(|c| matches!(c, Cmd::Pointer(_)))
        .collect();
    assert!(
        matches!(&reads[..], [Cmd::Pointer(crate::core::pointer::Cmd::ReadScreen(s))] if *s == selection),
        "one read of the selection: {cmds:?}"
    );
}

// COMP-3, MOUSE-2: the text of the screen that the runtime read goes to the clipboard.
#[test]
fn the_text_of_the_screen_goes_to_the_clipboard() {
    let (mut app, _) = selected();
    let at = app.now;
    let text = PointerMsg::ScreenText {
        text: "word".into(),
        chat: false,
    };
    let cmds = crate::core::app::step::update(&mut app, Msg::Mouse(text), at);
    let copies: Vec<&Cmd> = cmds.iter().filter(|c| matches!(c, Cmd::Copy(_))).collect();
    assert!(
        matches!(&copies[..], [Cmd::Copy(t)] if t == "word"),
        "one copy: {cmds:?}"
    );
    assert_eq!(app.pointer.last_copy().as_deref(), Some("word"));
}

// TEXT-2: without a clipboard of the system, a paste gets the last text that zendo copied.
#[test]
fn a_paste_without_a_clipboard_gets_the_last_copy() {
    let mut app = crate::core::app::new::tests::app();
    assert_eq!(paste_text(&mut app, None), None);
    app.pointer.update(PointerMsg::Copied("one".into()));
    assert_eq!(paste_text(&mut app, None).as_deref(), Some("one"));
    assert_eq!(
        paste_text(&mut app, Some("two".into())).as_deref(),
        Some("two")
    );
}
