//! The pointer in the app: the root gives it its messages and does what it tells (COMP-3,
//! COMP-5, COMP-6).
use super::{App, Cmd, Commands, PointerMsg, paste_text, pointer_msg};
use crate::core::app::Msg;
use crate::core::app::new::tests;
use crate::core::app::{selection, step, wake};
use crate::core::screen::pointer::Context as PointerContext;
use crate::core::screen::{copies, pointer};
use crate::text::select::Region;
use crate::text::select::Selection;
use ratatui::crossterm::event::KeyCode;
use ratatui::crossterm::event::KeyEvent;
use ratatui::crossterm::event::KeyModifiers;
use ratatui::layout::Rect;
use std::time::Instant;

/// The app with a final selection of the note.
fn selected() -> (App, Selection) {
    let mut app = tests::app();
    let start = Selection::start(Region::Note, Rect::new(0, 0, 80, 20), 2, 3);
    app.pointer.update(PointerMsg::Press(Some(start)));
    let mods = KeyModifiers::NONE;
    app.pointer.update(PointerMsg::Drag {
        moved: (7, 0),
        mods,
    });
    let ctx = PointerContext::default();
    app.pointer.update(PointerMsg::Release { mods, ctx });
    let Some(selection) = app.pointer.view(PointerContext::default()).sel else {
        panic!("a final selection")
    };
    (app, selection)
}

// MOUSE-2, COMP-6: the root gives the read of the screen that the pointer asks for to the runtime.
#[test]
fn the_root_gives_the_read_of_the_screen_to_the_runtime() {
    let (mut app, selection) = selected();
    let at = app.now;
    let cmds = step::update(&mut app, Msg::Mouse(PointerMsg::ReadScreen), at);
    let reads: Vec<&Cmd> = cmds
        .iter()
        .filter(|c| matches!(c, Cmd::Pointer(_)))
        .collect();
    assert!(
        matches!(&reads[..], [Cmd::Pointer(pointer::Cmd::ReadScreen(s))] if *s == selection),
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
    let cmds = step::update(&mut app, Msg::Mouse(text), at);
    let copies: Vec<&Cmd> = cmds
        .iter()
        .filter(|c| matches!(c, Cmd::Copies(_)))
        .collect();
    assert!(
        matches!(&copies[..], [Cmd::Copies(copies::Cmd::Copy(t))] if t == "word"),
        "one copy: {cmds:?}"
    );
    let mut cmds = Commands::default();
    let pasted = paste_text(&mut app, &mut cmds, None);
    assert_eq!(
        pasted.as_deref(),
        Some("word"),
        "the pointer keeps the copy"
    );
}

// TEXT-2: without a clipboard of the system, a paste gets the last text that zendo copied.
#[test]
fn a_paste_without_a_clipboard_gets_the_last_copy() {
    let mut app = tests::app();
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
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let edge = |app: &App| {
        wake::timers(app)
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

/// The app with a drag in the transcript above its top row: the timer of the edge scroll runs.
fn edge_drag(app: &mut App, cmds: &mut Commands) {
    let start = Selection::start(Region::Panel, Rect::new(0, 0, 80, 20), 2, 3);
    pointer_msg(app, cmds, PointerMsg::Press(Some(start)));
    pointer_msg(app, cmds, PointerMsg::InRows);
    let mods = KeyModifiers::ALT;
    pointer_msg(
        app,
        cmds,
        PointerMsg::Drag {
            moved: (4, -5),
            mods,
        },
    );
    assert!(edge_timer(app).is_some(), "a drag above the transcript");
}

fn edge_timer(app: &App) -> Option<Instant> {
    let timers = wake::timers(app);
    timers
        .into_iter()
        .find(|(name, _)| *name == "edge")
        .and_then(|(_, at)| at)
}

// PANES-52, VIEW-11: the release ends the drag at the edge: the timer stops.
#[test]
fn the_release_of_a_drag_at_the_edge_stops_its_timer() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    edge_drag(&mut app, &mut cmds);
    selection::end_selection(&mut app, &mut cmds, KeyModifiers::ALT);
    assert!(
        edge_timer(&app).is_none(),
        "no edge scroll after the release"
    );
}

// PANES-52, VIEW-11: a key during the drag ends the selection, and with it the edge scroll.
#[test]
fn a_key_during_a_drag_at_the_edge_stops_its_timer() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    edge_drag(&mut app, &mut cmds);
    let key = KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE);
    let at = app.now;
    step::update(&mut app, Msg::Key(key), at);
    assert!(edge_timer(&app).is_none(), "no edge scroll after a key");
}

// COMP-3: only the root asks the pointer for an answer, in its own call; a message of the
// runtime (the pulse of the edge scroll, the read of the screen and its text) gets none, also
// during a drag at the edge, so the step that gives it to the pointer loses no answer.
#[test]
fn a_message_from_outside_gets_no_answer() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    edge_drag(&mut app, &mut cmds);
    let text = PointerMsg::ScreenText {
        text: "a".into(),
        chat: false,
    };
    for msg in [PointerMsg::Pulse, PointerMsg::ReadScreen, text] {
        let shown = format!("{msg:?}");
        let answers = pointer_msg(&mut app, &mut cmds, msg);
        assert!(answers.is_empty(), "{shown}: {answers:?}");
    }
    // The step of a pulse passes the check of `outside_msg` in a debug build.
    let at = app.now;
    step::update(&mut app, Msg::Mouse(PointerMsg::Pulse), at);
}
