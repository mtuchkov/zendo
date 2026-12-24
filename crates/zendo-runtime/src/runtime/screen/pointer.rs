//! The mouse as a source of messages (chapter 6 of the zendo book). The runtime keeps the places
//! of the elements of the last frame: the user clicks on what the user sees. A mouse event
//! becomes a message with the elements under the pointer and the position inside each one; the
//! core gets no coordinate of the screen (MOUSE-1, MOUSE-4, MOUSE-7).
use ratatui::crossterm::event::{MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

use crate::core::app::{Msg, Pointed, Target, Under};
use crate::core::screen::pointer;
use crate::text::select::Selection;
use ratatui::buffer::Buffer;

/// The elements of the last frame, in the order in which the view named them, and where the
/// button went down.
#[derive(Default)]
pub struct Mouse {
    hits: Vec<(Rect, Target)>,
    pressed: Option<Position>,
}

impl Mouse {
    /// A frame was drawn: these are its elements.
    pub fn show(&mut self, hits: Vec<(Rect, Target)>) {
        self.hits = hits;
    }

    /// The message of a mouse event: the elements under the pointer, the last one that the view
    /// named first, and for a drag and a release the way from the press.
    pub fn message(&mut self, event: MouseEvent) -> Msg {
        let at = Position::new(event.column, event.row);
        if matches!(event.kind, MouseEventKind::Down(_)) {
            self.pressed = Some(at);
        }
        let way = |from: Position| {
            (
                i32::from(at.x) - i32::from(from.x),
                i32::from(at.y) - i32::from(from.y),
            )
        };
        let held = matches!(event.kind, MouseEventKind::Drag(_) | MouseEventKind::Up(_));
        let moved = self.pressed.filter(|_| held).map_or((0, 0), way);
        if matches!(event.kind, MouseEventKind::Up(_)) {
            self.pressed = None;
        }
        Msg::Pointer(Pointed {
            kind: event.kind,
            mods: event.modifiers,
            under: self.under(at),
            moved,
        })
    }

    fn under(&self, at: Position) -> Vec<Under> {
        let inside = |(area, target): &(Rect, Target)| Under {
            target: target.clone(),
            x: at.x - area.x,
            y: at.y - area.y,
            width: area.width,
            height: area.height,
        };
        self.hits
            .iter()
            .rev()
            .filter(|(area, _)| area.contains(at))
            .map(inside)
            .collect()
    }

    /// Where the last frame shows `target`.
    pub fn place_of(&self, target: &Target) -> Option<Rect> {
        self.hits
            .iter()
            .rev()
            .find(|(_, shown)| shown == target)
            .map(|(area, _)| *area)
    }

    /// The places of the elements that `want` takes, in the order of the frame.
    pub fn places<T>(&self, want: impl Fn(&Target) -> Option<T>) -> Vec<(Rect, T)> {
        self.hits
            .iter()
            .filter_map(|(area, target)| want(target).map(|found| (*area, found)))
            .collect()
    }
}

/// The answer of a command of the pointer, as a message of the pointer, which the loop wraps
/// once (MOUSE-2, COMP-6, ADR 0043).
pub fn screen_text(frame: Option<&Buffer>, mouse: &Mouse, ask: pointer::Cmd) -> pointer::Msg {
    let pointer::Cmd::ReadScreen(selection) = ask;
    read_screen(frame, mouse, &selection)
}

/// The text of a mouse selection in the cells of `frame`, with where the selection asked it to
/// go. The selection is in the coordinates of its region, and `mouse` knows where the frame shows
/// the region.
fn read_screen(frame: Option<&Buffer>, mouse: &Mouse, selection: &Selection) -> pointer::Msg {
    let origin = mouse
        .place_of(&Target::Region(selection.region))
        .map(|area| Position::new(area.x, area.y));
    let shown = frame
        .zip(origin)
        .map(|(frame, origin)| (frame, selection.at(origin)));
    let text = shown
        .filter(|(frame, shown)| frame.area.union(shown.rect) == frame.area)
        .map(|(frame, shown)| shown.text(frame))
        .unwrap_or_default();
    pointer::Msg::ScreenText {
        text,
        chat: selection.chat,
    }
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
