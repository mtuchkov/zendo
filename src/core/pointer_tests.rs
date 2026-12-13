//! The pointer without an app (ADR 0008, COMP-4): each test gives the model and a message and
//! checks the model and the out-messages.
use super::*;
use ratatui::layout::Rect;

fn press(p: &mut Pointer, x: u16, y: u16) {
    p.update(Msg::Press(Some(Selection::start(
        Region::Note,
        Rect::new(0, 0, 80, 20),
        x,
        y,
    ))));
}

fn drag(p: &mut Pointer, moved: (i32, i32), mods: KeyModifiers) {
    p.update(Msg::Drag { moved, mods });
}

// ADR 0008, PANES-43: a drag and the release make a final selection.
#[test]
fn a_drag_and_the_release_make_a_final_selection() {
    let mut p = Pointer::default();
    press(&mut p, 2, 3);
    drag(&mut p, (7, 0), KeyModifiers::NONE);
    p.update(Msg::Release(KeyModifiers::NONE, true));
    assert_eq!(p.view().released(), Some((Region::Note, false)));
    assert!(p.view().sel().is_some_and(|s| s.done));
    drag(&mut p, (28, 6), KeyModifiers::NONE);
    assert_eq!(
        p.view().sel().map(|s| s.head),
        Some((9, 3)),
        "a final selection does not move"
    );
}

// ADR 0008, PANES-50: a selection that holds no text goes at the release, also after a drag: the
// caller tells it from the places of the text, which a scroll moves under the cells.
#[test]
fn a_release_without_text_leaves_no_selection() {
    let mut p = Pointer::default();
    press(&mut p, 2, 3);
    p.update(Msg::Release(KeyModifiers::NONE, false));
    assert_eq!(p.view().released(), None);
    assert!(p.view().sel().is_none());
    press(&mut p, 2, 3);
    drag(&mut p, (7, 0), KeyModifiers::NONE);
    p.update(Msg::Release(KeyModifiers::NONE, false));
    assert_eq!(
        p.view().released(),
        None,
        "a drag back over text that scrolled"
    );
    assert!(p.view().sel().is_none());
}

// ADR 0008, PANES-44: alt in the drag sends the selection to the chat.
#[test]
fn alt_sends_the_selection_to_the_chat() {
    let mut p = Pointer::default();
    press(&mut p, 2, 3);
    drag(&mut p, (7, 0), KeyModifiers::ALT);
    p.update(Msg::Release(KeyModifiers::ALT, true));
    assert_eq!(p.view().released(), Some((Region::Note, true)));
}

// ADR 0008: a fast run of scroll events is a trackpad: one line for each event.
#[test]
fn a_fast_run_of_scroll_events_moves_by_one_line() {
    let (mut p, t) = (Pointer::default(), Instant::now());
    assert_eq!(p.view().scroll_step(t), 3, "a wheel notch");
    p.update(Msg::Scrolled(t));
    assert_eq!(p.view().scroll_step(t + Duration::from_millis(10)), 1);
    p.update(Msg::Scrolled(t + Duration::from_millis(10)));
    assert_eq!(p.view().scroll_step(t + Duration::from_millis(200)), 3);
}

// ADR 0008: the pointer keeps the last text that went to the clipboard, for a paste.
#[test]
fn the_pointer_keeps_the_last_copy() {
    let mut p = Pointer::default();
    assert_eq!(p.last_copy(), None);
    p.update(Msg::Copied("one".into()));
    assert_eq!(p.last_copy().as_deref(), Some("one"));
}

// TEXT-2: without a clipboard of the system, the paste gives the last text that zendo copied; the
// text of the clipboard comes first.
#[test]
fn a_paste_without_a_clipboard_gives_the_last_copy() {
    let mut p = Pointer::default();
    assert_eq!(p.update(Msg::Clipboard(None)), vec![Out::Paste(None)]);
    p.update(Msg::Copied("one".into()));
    assert_eq!(
        p.update(Msg::Clipboard(None)),
        vec![Out::Paste(Some("one".into()))]
    );
    assert_eq!(
        p.update(Msg::Clipboard(Some("two".into()))),
        vec![Out::Paste(Some("two".into()))]
    );
}

// ADR 0008, PANES-10: the edge of a pane stays in the grab until the button is up.
#[test]
fn a_pane_edge_stays_in_the_grab_until_the_release() {
    let mut p = Pointer::default();
    p.update(Msg::Grab((Focus::Claude, 100, false)));
    assert_eq!(p.view().grabbed(), Some((Focus::Claude, 100, false)));
    p.update(Msg::LetGo);
    assert_eq!(p.view().grabbed(), None);
}

// LINK-9: a scroll of the view under a drag moves the text under the pointer: the press is no
// click any more. With no press, nothing moves.
#[test]
fn a_scroll_under_a_drag_is_a_move() {
    let mut p = Pointer::default();
    p.update(Msg::Shifted);
    assert!(!p.view().moved(), "no press, no move");
    press(&mut p, 2, 3);
    drag(&mut p, (1, 0), KeyModifiers::NONE);
    assert!(!p.view().moved(), "a shaky click");
    p.update(Msg::Shifted);
    assert!(p.view().moved(), "the view scrolled under the drag");
}

// PANES-52, COMP-3: a tick of the edge scroll while a drag in the transcript holds the pointer
// on the top row or above it scrolls up, on the bottom row or below it down; the pointer tells
// its parent, which gives it to the chat view.
#[test]
fn a_pulse_at_the_edge_of_the_transcript_scrolls_it() {
    let mut p = Pointer::default();
    press(&mut p, 2, 3);
    p.update(Msg::InRows);
    drag(&mut p, (0, -5), KeyModifiers::NONE);
    assert_eq!(
        p.update(Msg::Pulse),
        vec![Out::EdgeScroll(-1)],
        "above the pane"
    );
    drag(&mut p, (0, 20), KeyModifiers::NONE);
    assert_eq!(
        p.update(Msg::Pulse),
        vec![Out::EdgeScroll(1)],
        "below the pane"
    );
    drag(&mut p, (0, 2), KeyModifiers::NONE);
    assert_eq!(p.update(Msg::Pulse), Vec::new(), "inside the pane");
}

// PANES-52, LINK-1: no drag in the transcript, no edge scroll: a press of the note, and a press in
// the transcript that did not move.
#[test]
fn a_pulse_without_a_drag_in_the_transcript_does_nothing() {
    let mut p = Pointer::default();
    assert_eq!(p.update(Msg::Pulse), Vec::new(), "no press");
    press(&mut p, 2, 0);
    drag(&mut p, (0, -3), KeyModifiers::NONE);
    assert_eq!(p.update(Msg::Pulse), Vec::new(), "a drag in the note");
    press(&mut p, 2, 0);
    p.update(Msg::InRows);
    assert_eq!(
        p.update(Msg::Pulse),
        Vec::new(),
        "a press that did not move"
    );
}

// MOUSE-2, COMP-6: the text of a final selection is what the last frame shows: the pointer asks
// the runtime to read it from the cells, and the answer goes to the parent with where it goes.
#[test]
fn the_text_of_a_selection_comes_from_the_screen() {
    let mut p = Pointer::default();
    assert_eq!(p.update(Msg::ReadScreen), Vec::new(), "no selection");
    press(&mut p, 2, 3);
    drag(&mut p, (7, 0), KeyModifiers::ALT);
    p.update(Msg::Release(KeyModifiers::ALT, true));
    let Some(selection) = p.view().sel() else {
        panic!("a final selection")
    };
    assert_eq!(
        p.update(Msg::ReadScreen),
        vec![Out::Do(Cmd::ReadScreen(selection))]
    );
    let text = Msg::ScreenText {
        text: "word".into(),
        chat: true,
    };
    let told = Out::Text {
        text: "word".into(),
        chat: true,
    };
    assert_eq!(p.update(text), vec![told], "PANES-44: it goes to the chat");
}
