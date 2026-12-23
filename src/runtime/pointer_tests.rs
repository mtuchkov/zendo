//! The mouse of the runtime alone: places of a frame, and events on them.
use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::Mouse;
use crate::core::app::{Focus, Msg, Pointed, Target, overlays};
use crate::core::screen::pointer;
use crate::text::select::Region;
use ratatui::buffer::Buffer;

fn event(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

fn pointed(mouse: &mut Mouse, kind: MouseEventKind, column: u16, row: u16) -> Pointed {
    match mouse.message(event(kind, column, row)) {
        Msg::Pointer(pointed) => pointed,
        other => panic!("not a message of the mouse: {other:?}"),
    }
}

// MOUSE-1, MOUSE-4: a frame with the music button, and an overlay that covers a part of the
// button. A click on a free cell of the button gives the button; a click on a covered cell gives
// the overlay first, which the view named last.
#[test]
fn a_click_becomes_the_message_of_the_element() {
    let mut mouse = Mouse::default();
    mouse.show(vec![
        (Rect::new(0, 0, 80, 24), Target::Pane(Focus::Note)),
        (Rect::new(60, 0, 9, 1), Target::Music),
        (
            Rect::new(64, 0, 16, 10),
            Target::Layer(overlays::Overlay::Tips),
        ),
    ]);
    let down = MouseEventKind::Down(MouseButton::Left);
    let free = pointed(&mut mouse, down, 61, 0);
    assert_eq!(
        free.under.first().map(|under| &under.target),
        Some(&Target::Music)
    );
    assert!(
        free.on(&Target::Pane(Focus::Note)) && !free.on(&Target::Layer(overlays::Overlay::Tips))
    );
    let covered = pointed(&mut mouse, down, 66, 0);
    assert_eq!(
        covered.under.first().map(|under| &under.target),
        Some(&Target::Layer(overlays::Overlay::Tips))
    );
    // The runtime lists each element that the frame names; the view names no element under a
    // modal layer (`Frame::cover`, MOUSE-4), so this one is not a modal layer.
    assert!(
        covered.on(&Target::Music),
        "the button is under the overlay"
    );
    // MOUSE-6, MOUSE-7: the position is inside the element, not on the screen.
    let on_button = covered
        .under
        .iter()
        .find(|under| under.target == Target::Music)
        .unwrap();
    assert_eq!(
        (on_button.x, on_button.y, on_button.width, on_button.height),
        (6, 0, 9, 1)
    );
    assert!(
        pointed(&mut mouse, down, 0, 30).under.is_empty(),
        "outside the frame: no element"
    );
}

// MOUSE-7: a drag and a release tell how far the pointer is from the press, also outside the
// element of the press, on each side.
#[test]
fn a_drag_tells_the_way_from_the_press() {
    let mut mouse = Mouse::default();
    mouse.show(vec![(
        Rect::new(10, 5, 20, 10),
        Target::Region(Region::Note),
    )]);
    let left = MouseButton::Left;
    assert_eq!(
        pointed(&mut mouse, MouseEventKind::Down(left), 12, 6).moved,
        (0, 0)
    );
    assert_eq!(
        pointed(&mut mouse, MouseEventKind::Drag(left), 15, 9).moved,
        (3, 3)
    );
    let out = pointed(&mut mouse, MouseEventKind::Drag(left), 2, 1);
    assert_eq!(out.moved, (-10, -5));
    assert!(out.under.is_empty(), "the pointer left the region");
    assert_eq!(
        pointed(&mut mouse, MouseEventKind::Up(left), 13, 6).moved,
        (1, 0)
    );
    assert_eq!(
        pointed(&mut mouse, MouseEventKind::Drag(left), 20, 9).moved,
        (0, 0),
        "no button is down"
    );
}

// ADR 0043, COMP-6: the read of the screen answers with the message of the pointer; the loop
// wraps it once.
const _: fn(Option<&Buffer>, &Mouse, pointer::Cmd) -> pointer::Msg = super::screen_text;
