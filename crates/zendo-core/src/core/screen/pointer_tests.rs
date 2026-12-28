//! The pointer without an app (ADR 0008, COMP-4): each test gives the model and a message and
//! checks the model and the out-messages.
use super::{Cmd, Context, Duration, Focus, KeyModifiers, Msg, Out, Pointer, Region, Selection};
use ratatui::layout::Rect;
use zendo_test_support::testing;

/// The context of a release with no selection in the transcript, outside the text of the note.
const NO_TEXT: Context = Context {
    transcript: false,
    note: false,
};

fn press(p: &mut Pointer, region: Region, x: u16, y: u16) -> Vec<Out> {
    let start = Selection::start(region, Rect::new(0, 0, 80, 20), x, y);
    p.update(Msg::Press(Some(start)))
}

fn drag(p: &mut Pointer, moved: (i32, i32), mods: KeyModifiers) -> Vec<Out> {
    p.update(Msg::Drag { moved, mods })
}

fn release(p: &mut Pointer, mods: KeyModifiers, ctx: Context) -> Vec<Out> {
    p.update(Msg::Release { mods, ctx })
}

/// A press in the transcript, which the parent tells the pointer.
fn press_rows(p: &mut Pointer, x: u16, y: u16) {
    press(p, Region::Panel, x, y);
    p.update(Msg::InRows);
}

// ADR 0008, PANES-43: a drag and the release make a final selection, which the pointer gives its
// parent.
#[test]
fn a_drag_and_the_release_make_a_final_selection() {
    let mut p = Pointer::default();
    press(&mut p, Region::Note, 2, 3);
    drag(&mut p, (7, 0), KeyModifiers::NONE);
    let outs = release(&mut p, KeyModifiers::NONE, NO_TEXT);
    let Some(sel) = p.view(NO_TEXT).sel else {
        panic!("a final selection")
    };
    assert!(sel.done && sel.region == Region::Note && !sel.chat);
    assert_eq!(outs, vec![Out::Released { sel, rows: false }]);
    drag(&mut p, (28, 6), KeyModifiers::NONE);
    assert_eq!(
        p.view(NO_TEXT).sel.map(|s| s.head),
        Some((9, 3)),
        "a final selection does not move"
    );
}

// ADR 0008, PANES-50: a selection that holds no text goes at the release, also after a drag: the
// parent tells it from the places of the text, which a scroll moves under the cells.
#[test]
fn a_release_without_text_leaves_no_selection() {
    let mut p = Pointer::default();
    press(&mut p, Region::Note, 2, 3);
    assert_eq!(release(&mut p, KeyModifiers::NONE, NO_TEXT), Vec::new());
    assert!(p.view(NO_TEXT).sel.is_none());
    press_rows(&mut p, 2, 3);
    drag(&mut p, (7, 0), KeyModifiers::NONE);
    assert_eq!(
        release(&mut p, KeyModifiers::NONE, NO_TEXT),
        vec![Out::Unselect],
        "a drag in the transcript that selects nothing leaves no char selected"
    );
    assert!(p.view(NO_TEXT).sel.is_none());
}

// PANES-50: a selection in the transcript holds text while the transcript selects more than one
// char; the release gives it with its rows.
#[test]
fn a_selection_of_the_transcript_holds_the_text_of_its_rows() {
    let mut p = Pointer::default();
    press_rows(&mut p, 2, 3);
    drag(&mut p, (7, 0), KeyModifiers::NONE);
    let ctx = Context {
        transcript: true,
        note: false,
    };
    assert!(p.view(ctx).selects && !p.view(NO_TEXT).selects);
    let outs = release(&mut p, KeyModifiers::NONE, ctx);
    assert!(
        matches!(&outs[..], [Out::Released { rows: true, .. }]),
        "{outs:?}"
    );
}

// ADR 0008, PANES-44: alt in the drag sends the selection to the chat.
#[test]
fn alt_sends_the_selection_to_the_chat() {
    let mut p = Pointer::default();
    press(&mut p, Region::Note, 2, 3);
    drag(&mut p, (7, 0), KeyModifiers::ALT);
    let outs = release(&mut p, KeyModifiers::ALT, NO_TEXT);
    assert!(
        matches!(&outs[..], [Out::Released { sel, .. }] if sel.chat),
        "{outs:?}"
    );
}

// ADR 0008: a fast run of scroll events is a trackpad: one line for each event.
#[test]
fn a_fast_run_of_scroll_events_moves_by_one_line() {
    let (mut p, t) = (Pointer::default(), testing::now());
    assert_eq!(
        p.update(Msg::Scrolled(t)),
        vec![Out::Lines(3)],
        "a wheel notch"
    );
    let soon = t + Duration::from_millis(10);
    assert_eq!(p.update(Msg::Scrolled(soon)), vec![Out::Lines(1)]);
    let later = t + Duration::from_millis(200);
    assert_eq!(p.update(Msg::Scrolled(later)), vec![Out::Lines(3)]);
}

// TEXT-2: without a clipboard of the system, the paste gives the last text that zendo copied; the
// text of the clipboard comes first.
#[test]
fn a_paste_without_a_clipboard_gives_the_last_copy() {
    let mut p = Pointer::default();
    assert_eq!(p.update(Msg::PasteText(None)), vec![Out::Paste(None)]);
    p.update(Msg::Copied("one".into()));
    let one = Out::Paste(Some("one".into()));
    assert_eq!(p.update(Msg::PasteText(None)), vec![one]);
    let two = Out::Paste(Some("two".into()));
    assert_eq!(p.update(Msg::PasteText(Some("two".into()))), vec![two]);
}

// ADR 0008, PANES-10: the edge of a pane stays in the grab until the button is up; a drag changes
// the width of its pane, and the release makes it final.
#[test]
fn a_pane_edge_stays_in_the_grab_until_the_release() {
    let mut p = Pointer::default();
    p.update(Msg::Grab((Focus::Claude, 100, false)));
    assert_eq!(p.view(NO_TEXT).grabbed, Some((Focus::Claude, 100, false)));
    let resize = Out::Resize {
        pane: Focus::Claude,
        width: 93,
    };
    assert_eq!(drag(&mut p, (7, 0), KeyModifiers::NONE), vec![resize]);
    p.update(Msg::Grab((Focus::Tree, 30, true)));
    let grows = Out::Resize {
        pane: Focus::Tree,
        width: 37,
    };
    assert_eq!(drag(&mut p, (7, 0), KeyModifiers::NONE), vec![grows]);
    assert_eq!(
        release(&mut p, KeyModifiers::NONE, NO_TEXT),
        vec![Out::LetGo]
    );
    assert_eq!(p.view(NO_TEXT).grabbed, None);
}

// LINK-1, LINK-9: a press with ctrl on the text of the note, and a hand that moves one char on
// the row, is a click: the release gives the char of the press and leaves no selection. A drag
// with ctrl is a selection.
#[test]
fn a_press_with_ctrl_that_does_not_move_is_a_click() {
    let mut p = Pointer::default();
    let note = Context {
        transcript: false,
        note: true,
    };
    press(&mut p, Region::Note, 4, 2);
    drag(&mut p, (1, 0), KeyModifiers::CONTROL);
    assert!(!p.view(note).selects, "a click selects nothing");
    let click = Out::Click {
        x: 4,
        y: 2,
        height: 20,
        rows: false,
    };
    assert_eq!(release(&mut p, KeyModifiers::CONTROL, note), vec![click]);
    assert!(p.view(NO_TEXT).sel.is_none());
    press(&mut p, Region::Note, 4, 2);
    drag(&mut p, (5, 0), KeyModifiers::CONTROL);
    let outs = release(&mut p, KeyModifiers::CONTROL, note);
    assert!(
        matches!(&outs[..], [Out::Released { .. }]),
        "a drag: {outs:?}"
    );
    press(&mut p, Region::Note, 4, 2);
    let outs = release(&mut p, KeyModifiers::CONTROL, NO_TEXT);
    assert!(
        !matches!(&outs[..], [Out::Click { .. }]),
        "not on text: {outs:?}"
    );
}

// LINK-9: a scroll of the view under a drag moves the text under the pointer: the press is no
// click any more.
#[test]
fn a_scroll_under_a_drag_is_a_move() {
    let mut p = Pointer::default();
    let note = Context {
        transcript: false,
        note: true,
    };
    press(&mut p, Region::Note, 2, 3);
    drag(&mut p, (1, 0), KeyModifiers::CONTROL);
    assert!(!p.view(note).selects, "a shaky click");
    p.update(Msg::Shifted);
    assert!(p.view(note).selects, "the view scrolled under the drag");
}

// PANES-50: a drag in the transcript selects its rows: the pointer tells the char under it, on
// the top or the bottom row of the view when it is beyond it.
#[test]
fn a_drag_in_the_transcript_selects_its_rows() {
    let mut p = Pointer::default();
    press_rows(&mut p, 2, 3);
    let to = |y, x| Out::RowsDrag {
        y,
        h: 20,
        x,
        free: false,
    };
    assert_eq!(drag(&mut p, (5, 2), KeyModifiers::NONE), vec![to(5, 7)]);
    assert_eq!(
        drag(&mut p, (-9, -8), KeyModifiers::NONE).last(),
        Some(&to(0, 0))
    );
    assert_eq!(
        drag(&mut p, (0, 30), KeyModifiers::NONE).last(),
        Some(&to(19, 2))
    );
    assert_eq!(
        p.update(Msg::ViewScrolled),
        vec![to(19, 2)],
        "the view moved"
    );
    press(&mut p, Region::Note, 2, 3);
    assert_eq!(
        drag(&mut p, (5, 2), KeyModifiers::NONE),
        Vec::new(),
        "the note"
    );
}

// PANES-50, PANES-52, LINK-9: the wheel during a drag in the transcript goes on with the drag; a
// press there that selects nothing, or a click, ends, and leaves no char selected.
#[test]
fn the_wheel_goes_on_with_a_drag_in_the_transcript() {
    let mut p = Pointer::default();
    let rows = Context {
        transcript: true,
        note: false,
    };
    assert_eq!(p.update(Msg::Wheel(rows)), Vec::new(), "no drag");
    press_rows(&mut p, 2, 3);
    assert_eq!(
        p.update(Msg::Wheel(NO_TEXT)),
        vec![Out::Unselect],
        "nothing selected"
    );
    drag(&mut p, (5, 2), KeyModifiers::NONE);
    assert_eq!(p.update(Msg::Wheel(rows)), vec![Out::Dragging]);
    press_rows(&mut p, 2, 3);
    p.update(Msg::Hold(KeyModifiers::CONTROL));
    assert_eq!(p.update(Msg::Wheel(rows)), vec![Out::Unselect], "a click");
}

// NAV-14: the hover of a name went or scrolled: a selection in it goes; one elsewhere stays.
#[test]
fn a_selection_in_the_hover_goes_with_it() {
    let mut p = Pointer::default();
    press(&mut p, Region::Note, 2, 3);
    p.update(Msg::HoverChanged);
    assert!(
        p.view(NO_TEXT).sel.is_some(),
        "the note keeps its selection"
    );
    press(&mut p, Region::Hover, 2, 3);
    p.update(Msg::HoverChanged);
    assert!(p.view(NO_TEXT).sel.is_none());
}

// PANES-52, COMP-3: a tick of the edge scroll while a drag in the transcript holds the pointer
// on the top row or above it scrolls up, on the bottom row or below it down; the pointer tells
// its parent, which gives it to the chat view.
#[test]
fn a_pulse_at_the_edge_of_the_transcript_scrolls_it() {
    let mut p = Pointer::default();
    press_rows(&mut p, 2, 3);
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

// PANES-52, VIEW-11: the pointer tells its parent when a drag at the edge of the transcript
// starts, turns and ends, for the timer of the edge scroll, before what the same message does
// next, which can give the pointer a message of its own.
#[test]
fn the_pointer_tells_when_a_drag_at_the_edge_starts_and_ends() {
    let mut p = Pointer::default();
    press_rows(&mut p, 2, 3);
    let above = drag(&mut p, (0, -5), KeyModifiers::NONE);
    assert_eq!(above.first(), Some(&Out::Edge(Some(-1))), "{above:?}");
    let still = drag(&mut p, (1, -6), KeyModifiers::NONE);
    assert!(
        !still.iter().any(|o| matches!(o, Out::Edge(_))),
        "{still:?}"
    );
    let below = drag(&mut p, (0, 20), KeyModifiers::NONE);
    assert_eq!(below.first(), Some(&Out::Edge(Some(1))), "{below:?}");
    let rows = Context {
        transcript: true,
        note: false,
    };
    let up = release(&mut p, KeyModifiers::NONE, rows);
    assert_eq!(up.first(), Some(&Out::Edge(None)), "{up:?}");
}

// PANES-52, LINK-1: no drag in the transcript, no edge scroll: a press of the note, and a press in
// the transcript that did not move.
#[test]
fn a_pulse_without_a_drag_in_the_transcript_does_nothing() {
    let mut p = Pointer::default();
    assert_eq!(p.update(Msg::Pulse), Vec::new(), "no press");
    press(&mut p, Region::Note, 2, 0);
    drag(&mut p, (0, -3), KeyModifiers::NONE);
    assert_eq!(p.update(Msg::Pulse), Vec::new(), "a drag in the note");
    press_rows(&mut p, 2, 0);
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
    press(&mut p, Region::Note, 2, 3);
    drag(&mut p, (7, 0), KeyModifiers::ALT);
    release(&mut p, KeyModifiers::ALT, NO_TEXT);
    let Some(selection) = p.view(NO_TEXT).sel else {
        panic!("a final selection")
    };
    let read = Out::Do(Cmd::ReadScreen(selection));
    assert_eq!(p.update(Msg::ReadScreen), vec![read]);
    let text = |chat| Msg::ScreenText {
        text: "word".into(),
        chat,
    };
    let to_chat = Out::Text {
        text: "word".into(),
        chat: Some(selection),
    };
    assert_eq!(p.update(text(true)), vec![to_chat], "PANES-44: to the chat");
    let to_clipboard = Out::Text {
        text: "word".into(),
        chat: None,
    };
    assert_eq!(
        p.update(text(false)),
        vec![to_clipboard],
        "to the clipboard"
    );
    p.update(Msg::Clear);
    assert_eq!(
        p.update(text(true)),
        Vec::new(),
        "no selection for the chat"
    );
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime moves the focus to a pane as a click moves it;
// the pointer tells its parent, and its gesture does not change.
#[test]
fn a_focus_goes_to_the_parent() {
    let mut p = Pointer::default();
    let before = p.view(NO_TEXT);
    assert_eq!(p.update(Msg::Focus(Focus::Tree)), [Out::Focus(Focus::Tree)]);
    assert_eq!(p.view(NO_TEXT), before, "the gesture is as it was");
}

// NOTE-18: a clear, as a key makes it, ends the final selection and keeps it for the key; the
// next clear or press drops it, and a selection that is not final or holds no text is none.
#[test]
fn a_clear_keeps_the_final_selection_that_it_ended() {
    let mut p = Pointer::default();
    press(&mut p, Region::Note, 2, 3);
    drag(&mut p, (7, 1), KeyModifiers::NONE);
    p.update(Msg::Clear);
    assert_eq!(p.ended(), None, "a drag with the button down is not final");
    press(&mut p, Region::Note, 2, 3);
    drag(&mut p, (7, 1), KeyModifiers::NONE);
    release(&mut p, KeyModifiers::NONE, NO_TEXT);
    let sel = p.view(NO_TEXT).sel;
    p.update(Msg::Clear);
    assert!(p.view(NO_TEXT).sel.is_none(), "the clear ends it");
    assert_eq!(p.ended(), sel, "the key takes it");
    p.update(Msg::Clear);
    assert_eq!(p.ended(), None, "the next key ends nothing");
    press(&mut p, Region::Note, 2, 3);
    drag(&mut p, (7, 1), KeyModifiers::NONE);
    release(&mut p, KeyModifiers::NONE, NO_TEXT);
    p.update(Msg::Clear);
    p.update(Msg::Press(None));
    assert_eq!(p.ended(), None, "a press drops it");
}

// NOTE-18, PANES-50: a selection of the rows of the transcript is the transcript's own: a clear
// keeps none of it for a key.
#[test]
fn a_clear_keeps_no_selection_of_the_transcript_rows() {
    let mut p = Pointer::default();
    press_rows(&mut p, 2, 3);
    drag(&mut p, (7, 1), KeyModifiers::NONE);
    let ctx = Context {
        transcript: true,
        note: false,
    };
    release(&mut p, KeyModifiers::NONE, ctx);
    assert!(p.view(ctx).sel.is_some(), "a final selection of rows");
    p.update(Msg::Clear);
    assert_eq!(p.ended(), None);
}
