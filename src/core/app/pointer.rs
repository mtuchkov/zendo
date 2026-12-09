//! The mouse: the selection that it makes, the pane edge that it drags, and the text that goes to
//! the clipboard or to the chat (ADR 0008). The pointer does not see the app.
use crate::core::app::Focus;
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
    /// The last text that zendo copied, for paste when the system clipboard cannot be read.
    last_copy: Option<String>,
    /// The time of the last scroll event: a fast run of them is a trackpad.
    last_scroll: Option<Instant>,
    /// Ctrl was held at the press: a click opens a link, also when the release comes without ctrl,
    /// as some terminals send it (LINK-1).
    ctrl: bool,
    /// The pointer left the char of the press by more than one char or its row, or the view
    /// scrolled under it: a drag, not a shaky click (LINK-9, PANES-52).
    moved: bool,
}

/// A message of the pointer.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A press starts a selection, or with none ends the one before.
    Press(Option<Selection>),
    /// The selection of the press is one of the rows of the chat transcript (PANES-50).
    InRows,
    /// The selection goes.
    Clear,
    /// The modifier keys of a mouse event count for the selection that it makes (PANES-43, PANES-44).
    Hold(KeyModifiers),
    /// A drag: the pointer is `moved` cells from the press.
    Drag { moved: (i32, i32), mods: KeyModifiers },
    /// The view scrolled under a drag: the text under the pointer moved, so the press is no
    /// click (LINK-9).
    Shifted,
    /// The button is up: the selection is final; one that holds no text (`false`) goes away.
    Release(KeyModifiers, bool),
    /// A pane edge is in a drag; the drag ends.
    Grab(Grab),
    LetGo,
    /// A scroll event came at this time.
    Scrolled(Instant),
    /// The text went to the system clipboard.
    Copied(String),
}

impl Pointer {
    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Press(sel) => self.press(sel),
            Msg::InRows => self.rows = true,
            Msg::Clear => (self.sel, self.ctrl) = (None, false),
            Msg::Hold(mods) => self.hold(mods),
            Msg::Drag { moved, mods } => self.drag_by(moved, mods),
            Msg::Shifted => self.moved |= self.sel.is_some(),
            Msg::Release(mods, holds) => drop(self.release(mods, holds)),
            Msg::Grab(grab) => self.grab = Some(grab),
            Msg::LetGo => self.grab = None,
            Msg::Scrolled(now) => self.last_scroll = Some(now),
            Msg::Copied(text) => self.last_copy = Some(text),
        }
    }

    pub fn sel(&self) -> Option<Selection> {
        self.sel
    }

    /// A press starts a selection, or with `None` ends the one before.
    fn press(&mut self, sel: Option<Selection>) {
        (self.sel, self.rows, self.ctrl, self.moved) = (sel, false, false, false);
        // The pointer of the press: the edge scroll must not read the one of an old drag.
        if let Some(s) = sel {
            self.at = (i32::from(s.anchor.0), i32::from(s.anchor.1));
        }
    }

    /// The drag left the char of the press by more than one char or its row, or the view
    /// scrolled under it.
    pub fn moved(&self) -> bool {
        self.moved
    }

    /// Ctrl was held at the press or since (LINK-1).
    pub fn ctrl(&self) -> bool {
        self.ctrl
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

    fn live(&mut self) -> Option<&mut Selection> {
        self.sel.as_mut().filter(|s| !s.done)
    }

    /// The modifier keys of a mouse event count for the selection that it makes (PANES-43, PANES-44).
    fn hold(&mut self, m: KeyModifiers) {
        self.ctrl |= m.contains(KeyModifiers::CONTROL);
        if let Some(s) = self.live() {
            s.hold(m);
        }
    }

    /// A drag moves the end of the selection, until the button is up: the pointer is `moved`
    /// cells from the press.
    fn drag_by(&mut self, moved: (i32, i32), m: KeyModifiers) {
        self.moved |= self.sel.is_some() && (moved.1 != 0 || moved.0.abs() > 1);
        self.hold(m);
        let Some(s) = self.live() else { return };
        let at = (i32::from(s.anchor.0) + moved.0, i32::from(s.anchor.1) + moved.1);
        s.drag(at.0, at.1);
        self.at = at;
    }

    /// The button is up: the selection is final; one that holds no text goes away. The caller
    /// tells it from the places of the text: a scroll moves the text under the cells (PANES-50).
    /// The result is the region of the selection, and whether it goes to the chat.
    fn release(&mut self, m: KeyModifiers, holds: bool) -> Option<(Region, bool)> {
        self.hold(m);
        let s = self.sel.as_mut()?;
        if !holds {
            self.sel = None;
            return None;
        }
        s.done = true;
        Some((s.region, s.chat))
    }

    pub fn grabbed(&self) -> Option<Grab> {
        self.grab
    }

    /// The region of the final selection, and whether it goes to the chat.
    pub fn released(&self) -> Option<(Region, bool)> {
        self.sel.filter(|s| s.done).map(|s| (s.region, s.chat))
    }

    /// Lines for a scroll event at `now`: 3 for a wheel notch, 1 inside a fast run of events (a
    /// trackpad).
    pub fn scroll_step(&self, now: Instant) -> usize {
        let fast = self.last_scroll.is_some_and(|t| now.duration_since(t) < Duration::from_millis(40));
        if fast { 1 } else { 3 }
    }

    pub fn last_copy(&self) -> Option<String> {
        self.last_copy.clone()
    }
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
