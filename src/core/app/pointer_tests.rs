//! The pointer without an app (ADR 0008).
use super::*;
use ratatui::layout::Rect;

fn press(p: &mut Pointer, x: u16, y: u16) {
    p.press(Some(Selection::start(Region::Note, Rect::new(0, 0, 80, 20), x, y)));
}

// ADR 0008, PANES-43: a drag and the release make a final selection.
#[test]
fn a_drag_and_the_release_make_a_final_selection() {
    let mut p = Pointer::default();
    press(&mut p, 2, 3);
    p.drag_by((7, 0), KeyModifiers::NONE);
    assert_eq!(p.release(KeyModifiers::NONE, true), Some((Region::Note, false)));
    assert!(p.sel().is_some_and(|s| s.done));
    p.drag_by((28, 6), KeyModifiers::NONE);
    assert_eq!(p.sel().map(|s| s.head), Some((9, 3)), "a final selection does not move");
}

// ADR 0008, PANES-50: a selection that holds no text goes at the release, also after a drag: the
// caller tells it from the places of the text, which a scroll moves under the cells.
#[test]
fn a_release_without_text_leaves_no_selection() {
    let mut p = Pointer::default();
    press(&mut p, 2, 3);
    assert_eq!(p.release(KeyModifiers::NONE, false), None);
    assert!(p.sel().is_none());
    press(&mut p, 2, 3);
    p.drag_by((7, 0), KeyModifiers::NONE);
    assert_eq!(p.release(KeyModifiers::NONE, false), None, "a drag back over text that scrolled");
    assert!(p.sel().is_none());
}

// ADR 0008, PANES-44: alt in the drag sends the selection to the chat.
#[test]
fn alt_sends_the_selection_to_the_chat() {
    let mut p = Pointer::default();
    press(&mut p, 2, 3);
    p.drag_by((7, 0), KeyModifiers::ALT);
    assert_eq!(p.release(KeyModifiers::ALT, true), Some((Region::Note, true)));
}

// ADR 0008: a fast run of scroll events is a trackpad: one line for each event.
#[test]
fn a_fast_run_of_scroll_events_moves_by_one_line() {
    let (mut p, t) = (Pointer::default(), Instant::now());
    assert_eq!(p.scroll_step(t), 3, "a wheel notch");
    p.update(Msg::Scrolled(t));
    assert_eq!(p.scroll_step(t + Duration::from_millis(10)), 1);
    p.update(Msg::Scrolled(t + Duration::from_millis(10)));
    assert_eq!(p.scroll_step(t + Duration::from_millis(200)), 3);
}

// ADR 0008: the pointer keeps the last text that went to the clipboard, for a paste.
#[test]
fn the_pointer_keeps_the_last_copy() {
    let mut p = Pointer::default();
    assert_eq!(p.last_copy(), None);
    p.update(Msg::Copied("one".into()));
    assert_eq!(p.last_copy().as_deref(), Some("one"));
}

// ADR 0008, PANES-10: the edge of a pane stays in the grab until the button is up.
#[test]
fn a_pane_edge_stays_in_the_grab_until_the_release() {
    let mut p = Pointer::default();
    p.update(Msg::Grab((Focus::Claude, 100, false)));
    assert_eq!(p.grabbed(), Some((Focus::Claude, 100, false)));
    p.update(Msg::LetGo);
    assert_eq!(p.grabbed(), None);
}

// LINK-9: a scroll of the view under a drag moves the text under the pointer: the press is no
// click any more. With no press, nothing moves.
#[test]
fn a_scroll_under_a_drag_is_a_move() {
    let mut p = Pointer::default();
    p.update(Msg::Shifted);
    assert!(!p.moved(), "no press, no move");
    press(&mut p, 2, 3);
    p.drag_by((1, 0), KeyModifiers::NONE);
    assert!(!p.moved(), "a shaky click");
    p.update(Msg::Shifted);
    assert!(p.moved(), "the view scrolled under the drag");
}
