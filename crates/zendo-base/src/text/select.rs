//! Mouse selection that stays inside one panel; a copy goes to the terminal in `osc52.rs`, and to
//! the system in `runtime::platform::clipboard`.

use crate::keys::KeyModifiers;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::Color;
use std::cmp::Ordering;
use unicode_width::UnicodeWidthStr;

use super::boxtable;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Note,
    Delta,
    Panel,
    /// The hover of a name in code (NAV-11).
    Hover,
}

/// The char of `row` under column `x` of the screen; past the end of the text, its last char.
pub fn col_at(row: &str, x: usize) -> usize {
    let text = row.trim_end();
    let mut w = 0;
    let under = text.chars().take_while(|c| {
        w += unicode_width::UnicodeWidthChar::width(*c).unwrap_or(0);
        w <= x
    });
    under.count().min(text.chars().count().saturating_sub(1))
}

/// The index of the char under the column `x` of `row`; none past the end of its text.
pub fn char_at(row: &str, x: usize) -> Option<usize> {
    let mut w = 0;
    row.trim_end().chars().position(|c| {
        w += unicode_width::UnicodeWidthChar::width(c).unwrap_or(0);
        w > x
    })
}

/// A mouse selection in one region. The model holds it in the coordinates of its region, whose
/// first cell is (0, 0); `at` gives it in the coordinates of a frame (MOUSE-2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Selection {
    pub region: Region,
    pub rect: Rect,
    pub anchor: (u16, u16),
    pub head: (u16, u16),
    /// The mouse button is up; the text is final.
    pub done: bool,
    /// Alt was held: the text goes to the chat input as a chip (PANES-44).
    pub chat: bool,
    /// Ctrl or Shift was held: whole lines, also in a table (PANES-43).
    pub free: bool,
    /// The pointer of the last drag is above (`Less`) or below (`Greater`) the region: past a table
    /// that the region cuts (PANES-41).
    past: Option<Ordering>,
}

impl Selection {
    pub fn start(region: Region, rect: Rect, x: u16, y: u16) -> Self {
        let p = clamp(rect, i32::from(x), i32::from(y));
        Self {
            region,
            rect,
            anchor: p,
            head: p,
            done: false,
            chat: false,
            free: false,
            past: None,
        }
    }

    /// The selection with the modifier keys of the press.
    pub fn with(mut self, m: KeyModifiers) -> Self {
        self.hold(m);
        self
    }

    /// A modifier key held at a press, a drag or the release counts for the whole selection.
    pub fn hold(&mut self, m: KeyModifiers) {
        self.chat |= m.contains(KeyModifiers::ALT);
        self.free |= m.intersects(KeyModifiers::CONTROL | KeyModifiers::SHIFT);
    }

    /// The pointer is at `x`, `y`, which can be outside the region, on each side.
    pub fn drag(&mut self, x: i32, y: i32) {
        let (cx, cy) = clamp(self.rect, x, y);
        self.past = match () {
            _ if y < i32::from(self.rect.y) => Some(Ordering::Less),
            _ if y >= i32::from(self.rect.bottom()) => Some(Ordering::Greater),
            _ => None,
        };
        // Left of the panel on a lower row: the selection ends with the row above.
        self.head = if x < i32::from(self.rect.x) && cy > self.anchor.1 {
            (self.rect.right().saturating_sub(1), cy - 1)
        } else {
            (cx, cy)
        };
    }

    /// The same selection where its region starts at `origin`: in the cells of a frame.
    pub fn at(mut self, origin: Position) -> Self {
        let shift = |(x, y): (u16, u16)| (x + origin.x, y + origin.y);
        (self.anchor, self.head) = (shift(self.anchor), shift(self.head));
        (self.rect.x, self.rect.y) = shift((self.rect.x, self.rect.y));
        self
    }

    /// The pointer of the last drag is above (`Less`) or below (`Greater`) the region, and the row
    /// of the region on that edge, from its first row (PANES-41).
    pub fn past(&self) -> Option<(Ordering, u16)> {
        let edge = |side| match side {
            Ordering::Greater => self.rect.height.saturating_sub(1),
            _ => 0,
        };
        self.past.map(|side| (side, edge(side)))
    }

    /// The head is on the cell of the press. Past the edge of the region, a cell of a table still
    /// holds text: in read mode the rows of the docs group tell it, and elsewhere nothing does
    /// (PANES-41).
    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    /// A drag straight past the edge that keeps the head on the cell of the press: outside a table
    /// it holds no text (PANES-13).
    fn on_its_cell(&self) -> bool {
        self.anchor == self.head && self.past.is_some()
    }

    /// Start and end in reading order.
    fn ordered(&self) -> ((u16, u16), (u16, u16)) {
        let (a, b) = (self.anchor, self.head);
        if (a.1, a.0) <= (b.1, b.0) {
            (a, b)
        } else {
            (b, a)
        }
    }

    /// The selected columns of row `y`, end exclusive.
    fn cols(&self, y: u16) -> Option<(u16, u16)> {
        let (s, e) = self.ordered();
        if y < s.1 || y > e.1 {
            return None;
        }
        let from = if y == s.1 { s.0 } else { self.rect.x };
        let to = if y == e.1 { e.0 + 1 } else { self.rect.right() };
        Some((from, to.min(self.rect.right())))
    }

    /// The rows of the panel as the screen shows them, and the selection in them, when it starts in
    /// a cell of a table with box borders (PANES-34).
    fn in_table(&self, buf: &Buffer) -> Option<(Vec<String>, boxtable::Range)> {
        if self.free {
            return None;
        }
        let rows: Vec<String> = (self.rect.y..self.rect.bottom())
            .map(|y| screen_row(buf, self.rect, y))
            .collect();
        let at = |(x, y): (u16, u16)| ((y - self.rect.y) as usize, (x - self.rect.x) as usize);
        let range = boxtable::resolve(&rows, at(self.anchor), at(self.head), self.past);
        range.cols.is_some().then_some((rows, range))
    }

    pub fn paint(&self, buf: &mut Buffer, bg: Color, fg: Color) {
        if let Some((rows, range)) = self.in_table(buf) {
            for (i, (a, b)) in
                (0..rows.len()).filter_map(|i| range.span(i, 0).map(|s| (i as u16, s)))
            {
                for x in a as u16..b as u16 {
                    if let Some(c) = buf.cell_mut(Position::new(self.rect.x + x, self.rect.y + i)) {
                        c.set_bg(bg).set_fg(fg);
                    }
                }
            }
            return;
        }
        if self.on_its_cell() {
            return;
        }
        let (s, e) = self.ordered();
        for y in s.1..=e.1 {
            let Some((from, to)) = self.cols(y) else {
                continue;
            };
            for x in from..to {
                if let Some(c) = buf.cell_mut(Position::new(x, y)) {
                    c.set_bg(bg).set_fg(fg);
                }
            }
        }
    }

    /// The text under the selection, as the screen shows it.
    pub fn text(&self, buf: &Buffer) -> String {
        if let Some((rows, range)) = self.in_table(buf) {
            return range.text(&rows);
        }
        if self.on_its_cell() {
            return String::new();
        }
        let (s, e) = self.ordered();
        let mut rows = Vec::new();
        for y in s.1..=e.1 {
            let Some((from, to)) = self.cols(y) else {
                continue;
            };
            let mut row = String::new();
            let mut x = from;
            while x < to {
                let sym = buf
                    .cell(Position::new(x, y))
                    .map(|c| c.symbol())
                    .unwrap_or(" ");
                row.push_str(sym);
                // A wide character covers the next cell too.
                x += sym.width().max(1) as u16;
            }
            rows.push(row.trim_end().to_string());
        }
        without_margin(&rows)
    }
}

/// The lines `rows` of a selection with no common left margin of the lines after the first, so
/// that indented panels copy cleanly; the first line starts where the selection starts.
pub fn without_margin<S: AsRef<str>>(rows: &[S]) -> String {
    let lead = |r: &str| r.len() - r.trim_start().len();
    let margin = rows
        .iter()
        .skip(1)
        .map(AsRef::as_ref)
        .filter(|r| !r.is_empty())
        .map(lead)
        .min()
        .unwrap_or(0);
    let mut out = String::new();
    for (i, r) in rows.iter().map(AsRef::as_ref).enumerate() {
        if i > 0 {
            out.push('\n');
            out.push_str(r.get(margin.min(lead(r))..).unwrap_or(r));
        } else {
            out.push_str(r);
        }
    }
    out.trim_end().to_string()
}

/// Row `y` of `rect`, one char for each cell: a wide char and the cell that it covers are one char.
fn screen_row(buf: &Buffer, rect: Rect, y: u16) -> String {
    let mut row = String::new();
    let mut x = rect.x;
    while x < rect.right() {
        let sym = buf
            .cell(Position::new(x, y))
            .map(|c| c.symbol())
            .filter(|s| !s.is_empty())
            .unwrap_or(" ");
        row.push_str(sym);
        x += sym.width().max(1) as u16;
    }
    row
}

fn clamp(r: Rect, x: i32, y: i32) -> (u16, u16) {
    let within = |at: i32, first: u16, end: u16| {
        at.clamp(
            i32::from(first),
            i32::from(end.saturating_sub(1)).max(i32::from(first)),
        ) as u16
    };
    (within(x, r.x, r.right()), within(y, r.y, r.bottom()))
}

#[cfg(test)]
#[path = "select_tests.rs"]
mod tests;
