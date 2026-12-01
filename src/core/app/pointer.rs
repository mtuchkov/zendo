//! The mouse: the selection that it makes, the pane edge that it drags, and the text that goes to
//! the clipboard or to the chat (ADR 0008). The pointer does not see the app.
use crate::app::Focus;
use crate::text::select::{Region, Selection};
use ratatui::crossterm::event::KeyModifiers;
use std::time::{Duration, Instant};

/// A pane edge in a drag: the pane, its width at the press, and whether it grows to the right.
pub type Grab = (Focus, u16, bool);

#[derive(Default)]
pub struct Pointer {
    sel: Option<Selection>,
    /// The selection is one of the rows of the chat transcript, not of the screen (PANES-50).
    rows: bool,
    /// The pointer in the last drag, also outside the pane: the edge scroll (PANES-52).
    at: (i32, i32),
    grab: Option<Grab>,
    /// Text for the clipboard, and for a chip in the chat, until the event loop takes it.
    clip: Option<String>,
    /// The last text that zendo copied, for paste when the system clipboard cannot be read.
    last_copy: Option<String>,
    /// The time of the last scroll event: a fast run of them is a trackpad.
    last_scroll: Option<Instant>,
}

impl Pointer {
    pub fn sel(&self) -> Option<Selection> {
        self.sel
    }

    /// A press starts a selection, or with `None` ends the one before.
    pub fn press(&mut self, sel: Option<Selection>) {
        (self.sel, self.rows) = (sel, false);
    }

    /// The selection of the press is one of the rows of the chat transcript (PANES-50).
    pub fn in_rows(&mut self) {
        self.rows = true;
    }

    pub fn rows(&self) -> bool {
        self.rows
    }

    /// The pointer in the last drag, in the cells of the region of the selection; it can be
    /// outside the region, on each side.
    pub fn at(&self) -> (i32, i32) {
        self.at
    }

    /// A selection grows: the button is down.
    pub fn dragging(&self) -> bool {
        self.sel.is_some_and(|s| !s.done)
    }

    pub fn clear(&mut self) {
        self.sel = None;
    }

    pub fn take(&mut self) -> Option<Selection> {
        self.sel.take()
    }

    fn live(&mut self) -> Option<&mut Selection> {
        self.sel.as_mut().filter(|s| !s.done)
    }

    /// The modifier keys of a mouse event count for the selection that it makes (PANES-43, PANES-44).
    pub fn hold(&mut self, m: KeyModifiers) {
        if let Some(s) = self.live() {
            s.hold(m);
        }
    }

    /// A drag moves the end of the selection, until the button is up: the pointer is `moved`
    /// cells from the press.
    pub fn drag_by(&mut self, moved: (i32, i32), m: KeyModifiers) {
        self.hold(m);
        let Some(s) = self.live() else { return };
        let at = (i32::from(s.anchor.0) + moved.0, i32::from(s.anchor.1) + moved.1);
        s.drag(at.0, at.1);
        self.at = at;
    }

    /// The button is up: the selection is final; an empty one goes away. The result is the
    /// region of the selection, and whether it goes to the chat.
    pub fn release(&mut self, m: KeyModifiers) -> Option<(Region, bool)> {
        self.hold(m);
        let s = self.sel.as_mut()?;
        if s.is_empty() {
            self.sel = None;
            return None;
        }
        s.done = true;
        Some((s.region, s.chat))
    }

    /// The draw of the screen behind the float: without the selection, which comes back after it.
    pub(crate) fn set_aside(&mut self) -> Option<Selection> {
        self.sel.take()
    }

    pub(crate) fn bring_back(&mut self, aside: Option<Selection>) {
        self.sel = aside;
    }

    pub fn grabbed(&self) -> Option<Grab> {
        self.grab
    }

    pub fn grab(&mut self, grab: Grab) {
        self.grab = Some(grab);
    }

    pub fn let_go(&mut self) {
        self.grab = None;
    }

    /// Lines for one scroll event: 3 for a wheel notch, 1 inside a fast run of events (a trackpad).
    pub fn scroll_step(&mut self, now: Instant) -> usize {
        let fast = self.last_scroll.is_some_and(|t| now.duration_since(t) < Duration::from_millis(40));
        self.last_scroll = Some(now);
        if fast { 1 } else { 3 }
    }

    /// Text for the clipboard: the end of `update` gives it to the runtime as a command.
    pub fn copy(&mut self, text: String) {
        self.clip = Some(text);
    }

    pub fn clip(&self) -> Option<&str> {
        self.clip.as_deref()
    }

    pub fn take_clip(&mut self) -> Option<String> {
        self.clip.take()
    }

    /// The text went to the system clipboard.
    pub fn copied(&mut self, text: String) {
        self.last_copy = Some(text);
    }

    pub fn last_copy(&self) -> Option<String> {
        self.last_copy.clone()
    }
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
