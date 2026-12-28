//! The mouse: the selection that it makes, the pane edge that it drags, and the text that goes to
//! the clipboard or to the chat (ADR 0008). The pointer does not see the app: what another part
//! does for it, it tells its parent (COMP-3), and what the parent knows of a release comes with
//! the message (`Context`).
use crate::core::shared::Focus;
use crate::keys::KeyModifiers;
use crate::text::select::{Region, Selection};
use std::time::{Duration, Instant};

mod msg;
pub use msg::{Cmd, Context, Msg, Out};

/// A pane edge in a drag: the pane, its width at the press, and whether it grows to the right.
pub type Grab = (Focus, u16, bool);

/// The model of the pointer: what it does now, and the last text that zendo copied.
#[derive(Default)]
pub struct Pointer {
    gesture: Gesture,
    /// The last text that zendo copied, for paste when the system clipboard cannot be read.
    last_copy: Option<String>,
}

/// What the pointer shows: the selection, whether it is of the rows of the transcript, which
/// paints them (PANES-50), the pane edge in the grab (PANES-10), and whether a drag selects text
/// and is no click, for the status bar (PANES-45, LINK-1, LINK-9).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub sel: Option<Selection>,
    pub rows: bool,
    pub grabbed: Option<Grab>,
    pub selects: bool,
}

/// What the pointer does now: its selection, the pane edge in its drag, and its last scroll.
#[derive(Clone, Copy, Default)]
struct Gesture {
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
    /// The selection that the last clear ended, until the next clear or press: a key ends a mouse
    /// selection first, and a key of read mode that acts on the selection takes it (NOTE-18).
    ended: Option<Selection>,
}

impl Pointer {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let edge = self.gesture.edge();
        let mut outs = match msg {
            Msg::Copied(text) => {
                self.last_copy = Some(text);
                Vec::new()
            }
            Msg::PasteText(text) => {
                let paste = text.or_else(|| self.last_copy.clone());
                vec![Out::Paste(paste)]
            }
            Msg::Focus(pane) => vec![Out::Focus(pane)],
            gesture => self.gesture.update(gesture),
        };
        // The parent hears of the edge first: what the rest tells it can give the pointer a
        // message of its own, whose edge is newer.
        let now = self.gesture.edge();
        if now != edge {
            outs.insert(0, Out::Edge(now));
        }
        outs
    }

    /// The final selection of the screen that the last clear ended, as a key ends it: none for a
    /// selection of the rows of the transcript, which holds its own (NOTE-18, PANES-50).
    pub fn ended(&self) -> Option<Selection> {
        let g = &self.gesture;
        g.ended.filter(|s| s.done && !g.rows && !s.is_empty())
    }

    /// What the pointer shows, with what the parent knows of the selection (VIEW-1).
    pub fn view(&self, ctx: Context) -> Shown {
        let g = &self.gesture;
        let selects = g.selects(ctx) && g.link_click(KeyModifiers::NONE, ctx).is_none();
        Shown {
            sel: g.sel,
            rows: g.rows,
            grabbed: g.grab,
            selects,
        }
    }
}

impl Gesture {
    fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Press(sel) => self.press(sel),
            Msg::InRows => self.rows = true,
            Msg::Clear => (self.ended, self.ctrl) = (self.sel.take(), false),
            Msg::Hold(mods) => self.hold(mods),
            Msg::Drag { moved, mods } => return self.drag_by(moved, mods),
            Msg::ViewScrolled => return self.rows_drag().into_iter().collect(),
            Msg::Shifted => self.moved |= self.sel.is_some(),
            Msg::Release { mods, ctx } => return self.release(mods, ctx),
            Msg::Grab(grab) => self.grab = Some(grab),
            Msg::Scrolled(now) => {
                let lines = self.scrolled(now);
                return vec![Out::Lines(lines)];
            }
            Msg::Wheel(ctx) => return self.wheel(ctx).into_iter().collect(),
            Msg::HoverChanged => self.sel = self.sel.filter(|s| s.region != Region::Hover),
            Msg::Pulse => return self.edge().map(Out::EdgeScroll).into_iter().collect(),
            Msg::ReadScreen => {
                return self
                    .sel
                    .map(|s| Out::Do(Cmd::ReadScreen(s)))
                    .into_iter()
                    .collect();
            }
            Msg::ScreenText { text, chat } => return self.text(text, chat).into_iter().collect(),
            // The model of the pointer keeps the copies, and its parent moves the focus.
            Msg::Copied(_) | Msg::PasteText(_) | Msg::Focus(_) => {}
        }
        Vec::new()
    }

    /// A press starts a selection, or with `None` ends the one before.
    fn press(&mut self, sel: Option<Selection>) {
        (self.sel, self.rows, self.ctrl, self.moved) = (sel, false, false, false);
        self.ended = None;
        // The pointer of the press: the edge scroll must not read the one of an old drag.
        if let Some(s) = sel {
            self.at = (i32::from(s.anchor.0), i32::from(s.anchor.1));
        }
    }

    /// A selection grows: the button is down.
    fn dragging(&self) -> bool {
        self.sel.is_some_and(|s| !s.done)
    }

    fn live(&mut self) -> Option<&mut Selection> {
        self.sel.as_mut().filter(|s| !s.done)
    }

    /// The mouse selection holds text: its ends are two places of the text, not two cells of
    /// the screen, which a scroll of the transcript moves; for the transcript, its anchor and
    /// its cursor, which the parent knows (PANES-45, PANES-50).
    fn selects(&self, ctx: Context) -> bool {
        match self.sel {
            Some(_) if self.rows => ctx.transcript,
            Some(s) => !s.is_empty(),
            None => false,
        }
    }

    /// The press with ctrl at the press or in `mods` is a click on the text of the note or of
    /// the transcript, with no drag (LINK-1, LINK-9).
    fn link_click(&self, mods: KeyModifiers, ctx: Context) -> Option<Selection> {
        let in_text = |s: &Selection| (s.region == Region::Note && ctx.note) || self.rows;
        let ctrl = mods.contains(KeyModifiers::CONTROL) || self.ctrl;
        // A hand that moves one char on the row during the click still clicks (LINK-9).
        self.sel.filter(|s| ctrl && !self.moved && in_text(s))
    }

    /// The modifier keys of a mouse event count for the selection that it makes (PANES-43,
    /// PANES-44).
    fn hold(&mut self, m: KeyModifiers) {
        self.ctrl |= m.contains(KeyModifiers::CONTROL);
        if let Some(s) = self.live() {
            s.hold(m);
        }
    }

    /// A drag moves the pane edge in the grab (PANES-10), else the end of the selection, until
    /// the button is up: the pointer is `moved` cells from the press.
    fn drag_by(&mut self, moved: (i32, i32), m: KeyModifiers) -> Vec<Out> {
        if let Some((pane, width, grows_right)) = self.grab {
            let by = if grows_right { moved.0 } else { -moved.0 };
            let width = i32::from(width) + by;
            return vec![Out::Resize { pane, width }];
        }
        self.moved |= self.sel.is_some() && (moved.1 != 0 || moved.0.abs() > 1);
        self.hold(m);
        if let Some(s) = self.live() {
            let at = (
                i32::from(s.anchor.0) + moved.0,
                i32::from(s.anchor.1) + moved.1,
            );
            s.drag(at.0, at.1);
            self.at = at;
        }
        self.rows_drag().into_iter().collect()
    }

    /// A drag that started in the transcript: the char under the pointer, or the top or the
    /// bottom row of the view when the pointer is beyond it.
    fn rows_drag(&self) -> Option<Out> {
        let s = self.sel.filter(|_| self.rows)?;
        let (x, y) = self.at;
        let y = y.clamp(0, i32::from(s.rect.height.saturating_sub(1))) as usize;
        let (h, x, free) = (usize::from(s.rect.height), x.max(0) as usize, s.free);
        Some(Out::RowsDrag { y, h, x, free })
    }

    /// The button is up: the pane edge leaves the grab; a click with ctrl and no drag is no
    /// selection; else the selection is final, and one that holds no text goes away.
    fn release(&mut self, m: KeyModifiers, ctx: Context) -> Vec<Out> {
        if self.grab.take().is_some() {
            return vec![Out::LetGo];
        }
        if let Some(s) = self.link_click(m, ctx) {
            let rows = self.rows;
            (self.sel, self.ctrl) = (None, false);
            let (x, y) = (
                s.anchor.0.saturating_sub(s.rect.x),
                s.anchor.1.saturating_sub(s.rect.y),
            );
            return vec![Out::Click {
                x,
                y,
                height: s.rect.height,
                rows,
            }];
        }
        let rows_drag = self.rows && self.dragging();
        let holds = self.selects(ctx);
        self.hold(m);
        if !holds {
            self.sel = None;
        } else if let Some(s) = self.sel.as_mut() {
            s.done = true;
        }
        let rows = self.rows;
        match self.sel {
            Some(sel) => vec![Out::Released { sel, rows }],
            None if rows_drag => vec![Out::Unselect],
            None => Vec::new(),
        }
    }

    /// The lines of a scroll event at `now`, which starts a run of them.
    fn scrolled(&mut self, now: Instant) -> usize {
        let fast = self
            .last_scroll
            .is_some_and(|t| now.duration_since(t) < Duration::from_millis(40));
        self.last_scroll = Some(now);
        if fast { 1 } else { 3 }
    }

    /// The wheel during a drag in the transcript goes on with it; a press there that selects
    /// nothing, or a click, ends, and leaves no char selected for the cursor to grow from.
    fn wheel(&self, ctx: Context) -> Option<Out> {
        if !(self.rows && self.dragging()) {
            return None;
        }
        let ends = self.link_click(KeyModifiers::NONE, ctx).is_some() || !self.selects(ctx);
        Some(if ends { Out::Unselect } else { Out::Dragging })
    }

    /// The text of a selection of the screen: to the chat with its selection, while there is
    /// one, else to the clipboard.
    fn text(&self, text: String, chat: bool) -> Option<Out> {
        let chat = match self.sel {
            Some(s) if chat => Some(s),
            _ if chat => return None,
            _ => None,
        };
        Some(Out::Text { text, chat })
    }

    /// The direction of the edge scroll: up while a drag in the transcript holds the pointer on
    /// the top row of the pane or above it, down on the bottom row or below it. A press that did
    /// not move is no drag: the pointer of the last drag is old then (LINK-1, PANES-52).
    fn edge(&self) -> Option<isize> {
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
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
