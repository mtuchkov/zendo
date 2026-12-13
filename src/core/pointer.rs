//! The mouse: the selection that it makes, the pane edge that it drags, and the text that goes to
//! the clipboard or to the chat (ADR 0008). The pointer does not see the app: what another part
//! does for it, it tells its parent (COMP-3).
use crate::core::shared::Focus;
use crate::text::select::{Region, Selection};
use ratatui::crossterm::event::KeyModifiers;
use std::time::{Duration, Instant};

/// A pane edge in a drag: the pane, its width at the press, and whether it grows to the right.
pub type Grab = (Focus, u16, bool);

/// The model of the pointer: what it does now, and the last text that zendo copied.
#[derive(Default)]
pub struct Pointer {
    gesture: Gesture,
    /// The last text that zendo copied, for paste when the system clipboard cannot be read.
    last_copy: Option<String>,
}

/// What the pointer does now: its selection, the pane edge in its drag, and its last scroll. The
/// parent reads it through the view of the pointer (VIEW-1).
#[derive(Clone, Copy, Default)]
pub struct Gesture {
    sel: Option<Selection>,
    /// The selection is one of the rows of the chat transcript, not of the screen (PANES-50).
    rows: bool,
    /// The pointer in the last drag, also outside the pane: the edge scroll (PANES-52).
    at: (i32, i32),
    grab: Option<Grab>,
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
    /// The modifier keys of a mouse event count for the selection that it makes (PANES-43,
    /// PANES-44).
    Hold(KeyModifiers),
    /// A drag: the pointer is `moved` cells from the press.
    Drag {
        moved: (i32, i32),
        mods: KeyModifiers,
    },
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
    /// The short timer of a drag at the edge of the transcript (PANES-52).
    Pulse,
    /// The final selection holds the text that the last frame shows in its cells: read it
    /// (MOUSE-2).
    ReadScreen,
    /// The text of a mouse selection, as the last frame showed it; `chat`: it goes to the chat
    /// input as a chip (PANES-44), else to the clipboard.
    ScreenText {
        text: String,
        chat: bool,
    },
    /// The text went to the system clipboard.
    Copied(String),
    /// The system clipboard was read for a paste: its text, none where it cannot be read
    /// (TEXT-2).
    Clipboard(Option<String>),
}

/// A command of the pointer for the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// Read the text of a mouse selection from the cells of the last frame: the user selected
    /// what the screen showed (MOUSE-2).
    ReadScreen(Selection),
}

/// What the pointer tells its parent.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// Give the command to the runtime (COMP-6).
    Do(Cmd),
    /// The drag at the edge of the chat transcript scrolls it by a row, up for -1 and down for 1,
    /// and its selection grows (PANES-52).
    EdgeScroll(isize),
    /// The text of a mouse selection came: to the chat input when `chat` (PANES-44), else to the
    /// clipboard.
    Text { text: String, chat: bool },
    /// The text of a paste: the text of the clipboard, else the last text that zendo copied
    /// (TEXT-2).
    Paste(Option<String>),
}

impl Pointer {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Copied(text) => self.last_copy = Some(text),
            Msg::Clipboard(text) => {
                return vec![Out::Paste(text.or_else(|| self.last_copy.clone()))];
            }
            gesture => return self.gesture.update(gesture),
        }
        Vec::new()
    }

    /// What the pointer does now (VIEW-1).
    pub fn view(&self) -> Gesture {
        self.gesture
    }

    pub fn last_copy(&self) -> Option<String> {
        self.last_copy.clone()
    }
}

impl Gesture {
    fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Press(sel) => self.press(sel),
            Msg::InRows => self.rows = true,
            Msg::Clear => (self.sel, self.ctrl) = (None, false),
            Msg::Hold(mods) => self.hold(mods),
            Msg::Drag { moved, mods } => self.drag_by(moved, mods),
            Msg::Shifted => self.moved |= self.sel.is_some(),
            Msg::Release(mods, holds) => self.release(mods, holds),
            Msg::Grab(grab) => self.grab = Some(grab),
            Msg::LetGo => self.grab = None,
            Msg::Scrolled(now) => self.last_scroll = Some(now),
            Msg::Pulse => return self.edge().map(Out::EdgeScroll).into_iter().collect(),
            Msg::ReadScreen => {
                return self
                    .sel
                    .map(|s| Out::Do(Cmd::ReadScreen(s)))
                    .into_iter()
                    .collect();
            }
            Msg::ScreenText { text, chat } => return vec![Out::Text { text, chat }],
            // The model of the pointer keeps the copies.
            Msg::Copied(_) | Msg::Clipboard(_) => {}
        }
        Vec::new()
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

    /// The modifier keys of a mouse event count for the selection that it makes (PANES-43,
    /// PANES-44).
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
        let at = (
            i32::from(s.anchor.0) + moved.0,
            i32::from(s.anchor.1) + moved.1,
        );
        s.drag(at.0, at.1);
        self.at = at;
    }

    /// The button is up: the selection is final; one that holds no text goes away. The caller
    /// tells it from the places of the text: a scroll moves the text under the cells (PANES-50).
    fn release(&mut self, m: KeyModifiers, holds: bool) {
        self.hold(m);
        if !holds {
            self.sel = None;
        } else if let Some(s) = self.sel.as_mut() {
            s.done = true;
        }
    }

    pub fn grabbed(&self) -> Option<Grab> {
        self.grab
    }

    /// The region of the final selection, and whether it goes to the chat.
    pub fn released(&self) -> Option<(Region, bool)> {
        self.sel.filter(|s| s.done).map(|s| (s.region, s.chat))
    }

    /// The direction of the edge scroll: up while a drag in the transcript holds the pointer on
    /// the top row of the pane or above it, down on the bottom row or below it. A press that did
    /// not move is no drag: the pointer of the last drag is old then (LINK-1, PANES-52).
    pub fn edge(&self) -> Option<isize> {
        let s = self
            .sel
            .filter(|_| self.rows && self.dragging() && self.moved)?;
        let (_, y) = self.at;
        match () {
            _ if y <= 0 => Some(-1),
            _ if y + 1 >= i32::from(s.rect.height) => Some(1),
            _ => None,
        }
    }

    /// Lines for a scroll event at `now`: 3 for a wheel notch, 1 inside a fast run of events (a
    /// trackpad).
    pub fn scroll_step(&self, now: Instant) -> usize {
        let fast = self
            .last_scroll
            .is_some_and(|t| now.duration_since(t) < Duration::from_millis(40));
        if fast { 1 } else { 3 }
    }
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
