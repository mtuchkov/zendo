//! The pointer in the app: the root gives it its messages and does what it tells (COMP-3,
//! COMP-5, COMP-6).
use super::*;
use ratatui::layout::Rect;

/// The app with a final selection of the note.
fn selected() -> (App, Selection) {
    let mut app = crate::core::app::new::tests::app();
    let start = Selection::start(Region::Note, Rect::new(0, 0, 80, 20), 2, 3);
    app.pointer.update(PointerMsg::Press(Some(start)));
    let mods = KeyModifiers::NONE;
    app.pointer.update(PointerMsg::Drag {
        moved: (7, 0),
        mods,
    });
    let ctx = PointerContext::default();
    app.pointer.update(PointerMsg::Release { mods, ctx });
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
    let mut cmds = Commands::default();
    assert_eq!(paste_text(&mut app, &mut cmds, None), None);
    app.pointer.update(PointerMsg::Copied("one".into()));
    let one = paste_text(&mut app, &mut cmds, None);
    assert_eq!(one.as_deref(), Some("one"));
    let two = paste_text(&mut app, &mut cmds, Some("two".into()));
    assert_eq!(two.as_deref(), Some("two"));
}

// PANES-52, VIEW-11: the root keeps the timer of the edge scroll while the pointer tells a drag
// at the edge of the transcript.
#[test]
fn the_timer_of_the_edge_scroll_follows_the_pointer() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    let edge = |app: &App| {
        crate::core::app::wake::timers(app)
            .into_iter()
            .find(|(name, _)| *name == "edge")
            .and_then(|(_, at)| at)
    };
    let start = Selection::start(Region::Panel, Rect::new(0, 0, 80, 20), 2, 3);
    pointer_msg(&mut app, &mut cmds, PointerMsg::Press(Some(start)));
    pointer_msg(&mut app, &mut cmds, PointerMsg::InRows);
    let mods = KeyModifiers::NONE;
    pointer_msg(
        &mut app,
        &mut cmds,
        PointerMsg::Drag {
            moved: (0, -5),
            mods,
        },
    );
    assert!(edge(&app).is_some(), "a drag above the transcript");
    pointer_msg(
        &mut app,
        &mut cmds,
        PointerMsg::Drag {
            moved: (0, 2),
            mods,
        },
    );
    assert!(edge(&app).is_none(), "a drag inside it");
}

// COMP-3: an answer of the pointer to a message from outside has no root function that waits
// for it: the fallback tells it, and it is not lost without a word.
#[test]
fn an_answer_that_no_step_asked_for_goes_to_the_fallback() {
    let mut app = crate::core::app::new::tests::app();
    let at = app.now;
    let msg = Msg::Mouse(PointerMsg::Scrolled(at.instant));
    let cmds = crate::core::app::step::update(&mut app, msg, at);
    let logs = cmds.iter().filter(|c| matches!(c, Cmd::Log(_))).count();
    assert_eq!(logs, 1, "one line for the log: {cmds:?}");
}
