//! The rows of the transcript as the rows of its items (VIEW-4, VIEW-6, BUDGET-1): each item keeps
//! its rows, or only their count until a draw or the cursor needs them; the sums of the rows before
//! the items find the item of a row by a binary search. The view of the chat, its frozen rows and
//! the cursor of the transcript share the items: a draw copies only the rows of its window.
use super::Rows;
use super::shown_held::{Held, count_copied, count_made, keep, use_rows};
pub use super::shown_held::{items_made, rows_copied};
use ratatui::text::Line;
use std::collections::VecDeque;
use std::ops::Range;
use std::rc::Rc;

/// The rows of one item, without the empty row after it; the places in them count from its first
/// row.
#[derive(Clone, Default)]
pub struct ItemRows {
    pub lines: Vec<Line<'static>>,
    /// The shell blocks: their first row, the row after them, their command.
    pub blocks: Vec<(usize, usize, String)>,
    /// The rows of the steps of a run of tools, and the step of each.
    pub steps: Vec<(usize, Option<usize>)>,
    /// The chips of a message of the user: the row, the first column, the width, the text.
    pub chips: Vec<(usize, u16, u16, String)>,
}

/// An item of the transcript: the count of its rows, its rows while it holds them, and the render
/// that makes them, again after the limit of memory took them (`shown_held`).
pub struct Part {
    count: usize,
    held: Rc<Held>,
    make: Box<dyn Fn() -> ItemRows>,
}

impl Part {
    /// An item that `make` renders now.
    pub fn made(make: impl Fn() -> ItemRows + 'static) -> Part {
        let rows = make();
        let part = Part { count: rows.lines.len(), held: Rc::default(), make: Box::new(make) };
        part.hold(rows);
        part
    }

    /// An item of `count` rows that `make` renders when a draw or the cursor needs them.
    pub fn later(count: usize, make: impl Fn() -> ItemRows + 'static) -> Part {
        Part { count, held: Rc::default(), make: Box::new(make) }
    }

    /// The rows of the item, without the empty row after it.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The rows; a call when the item holds none renders them. They keep the count, so the sums
    /// stay true.
    pub fn rows(&self) -> Rc<ItemRows> {
        use_rows(&self.held);
        if let Some(rows) = self.held.rows.borrow().clone() {
            return rows;
        }
        let mut rows = (self.make)();
        debug_assert_eq!(rows.lines.len(), self.count, "the count of the rows of an item");
        rows.lines.resize(self.count, Line::default());
        self.hold(rows)
    }

    fn hold(&self, rows: ItemRows) -> Rc<ItemRows> {
        count_made();
        let rows = Rc::new(rows);
        *self.held.rows.borrow_mut() = Some(rows.clone());
        keep(&self.held, self.count);
        rows
    }

    /// The rows when the item holds them.
    #[cfg(test)]
    fn held(&self) -> Option<Rc<ItemRows>> {
        self.held.rows.borrow().clone()
    }
}

/// The rows of a transcript: the items with the sums of their rows, each item with an empty row
/// after it, then the rows after the items (the state of the turn, the queue, the agent).
#[derive(Clone)]
pub struct Shown {
    parts: Rc<VecDeque<Rc<Part>>>,
    /// The sums of the rows before each item, and of all items at the end, from the sum of the
    /// first item: an item that goes before the first one adds a sum below it, and the others stay.
    sums: Rc<VecDeque<isize>>,
    after: Rc<Vec<Line<'static>>>,
}

impl Default for Shown {
    fn default() -> Self {
        Shown::new(Rc::default(), Rc::new(VecDeque::from([0])), Vec::new())
    }
}

impl FromIterator<String> for Shown {
    fn from_iter<I: IntoIterator<Item = String>>(rows: I) -> Self {
        Shown::from_lines(rows.into_iter().map(Line::raw).collect())
    }
}

/// The rows of one item as text, with an empty row before them and the empty row after them: a
/// table of a message is in its item (PANES-34).
pub struct Local {
    /// The row of the transcript of `rows[1]`.
    first: usize,
    pub rows: Vec<String>,
}

impl Local {
    /// The place `(row, char)` of the transcript in `rows`: a row above the item is the empty row
    /// before it, a row below it is past the end.
    pub fn inside(&self, (row, col): (usize, usize)) -> (usize, usize) {
        ((row + 1).saturating_sub(self.first).min(self.rows.len()), col)
    }

    /// The place in the transcript of the place `(row, char)` of `rows`.
    pub fn outside(&self, (row, col): (usize, usize)) -> (usize, usize) {
        ((row + self.first).saturating_sub(1), col)
    }
}

impl Shown {
    pub fn new(parts: Rc<VecDeque<Rc<Part>>>, sums: Rc<VecDeque<isize>>, after: Vec<Line<'static>>) -> Shown {
        Shown { parts, sums, after: Rc::new(after) }
    }

    /// Rows that are not of items.
    pub fn from_lines(lines: Vec<Line<'static>>) -> Shown {
        Shown { after: Rc::new(lines), ..Shown::default() }
    }

    /// More rows after the items.
    pub fn push_after(&mut self, lines: impl IntoIterator<Item = Line<'static>>) {
        Rc::make_mut(&mut self.after).extend(lines);
    }

    pub fn len(&self) -> usize {
        self.items_len() + self.after.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn items_len(&self) -> usize {
        self.sums.len().checked_sub(1).map_or(0, |i| self.first(i))
    }

    /// The first row of item `i`; of the rows after the items for the number of items.
    fn first(&self, i: usize) -> usize {
        (self.sums[i] - self.sums[0]) as usize
    }

    /// The items, with the rows after them, whose first row `is` takes: a binary search.
    fn items_while(&self, is: impl Fn(usize) -> bool) -> usize {
        let base = self.sums.front().copied().unwrap_or(0);
        self.sums.partition_point(|&s| is((s - base) as usize))
    }

    /// The item of row `row`; none for a row after the items.
    fn item_of(&self, row: usize) -> Option<usize> {
        (row < self.items_len()).then(|| self.items_while(|s| s <= row) - 1)
    }

    /// `read` of row `row`.
    fn with_line<R>(&self, row: usize, read: impl FnOnce(&Line<'static>) -> R) -> Option<R> {
        let Some(i) = self.item_of(row) else { return self.after.get(row - self.items_len()).map(read) };
        let (part, at) = (&self.parts[i], row - self.first(i));
        Some(if at < part.count { read(&part.rows().lines[at]) } else { read(&Line::default()) })
    }

    /// The text of row `row`.
    pub fn text(&self, row: usize) -> Option<String> {
        self.with_line(row, |l| l.spans.iter().map(|s| s.content.as_ref()).collect())
    }

    /// The rows that the items of these rows hold, and their bytes, roughly: the lines, their
    /// spans and the text of the spans. For the probe of the memory of the drawn thread.
    #[cfg(test)]
    pub fn held(&self) -> (usize, usize) {
        let bytes = |l: &Line| size_of::<Line>() + l.spans.capacity() * size_of::<ratatui::text::Span>() + l.spans.iter().map(|s| s.content.len()).sum::<usize>();
        let held = self.parts.iter().filter_map(|p| p.held());
        held.fold((0, 0), |(n, b), r| (n + r.lines.len(), b + r.lines.iter().map(bytes).sum::<usize>()))
    }

    /// The text of all rows: for a test.
    pub fn texts(&self) -> Vec<String> {
        (0..self.len()).filter_map(|r| self.text(r)).collect()
    }

    /// The items with a row in `rows`, with their first rows.
    fn items_in(&self, rows: Range<usize>) -> impl Iterator<Item = (usize, usize)> + '_ {
        let end = rows.end.min(self.items_len());
        let items = match (rows.start < end).then(|| self.item_of(rows.start)).flatten() {
            Some(first) => first..self.items_while(|s| s < end),
            None => 0..0,
        };
        items.map(|i| (i, self.first(i)))
    }

    /// The items with a row in the view of `h` rows from the row `start`, or in a screen above or
    /// below it, render if they did not yet: `update` makes them, and a page up or down finds
    /// them made (VIEW-4).
    pub fn prepare(&self, start: usize, h: usize) {
        self.items_in(start.saturating_sub(h)..start + 2 * h).for_each(|(i, _)| {
            let _ = self.parts[i].rows();
        });
    }

    /// The rows `rows` with the places that start in them, in rows of the transcript: a draw
    /// copies only these rows.
    pub fn window(&self, rows: Range<usize>) -> Rows {
        let rows = rows.start.min(self.len())..rows.end.min(self.len());
        let mut out = Rows::default();
        for (i, first) in self.items_in(rows.clone()) {
            let (part, inside) = (&self.parts[i], |r: &usize| rows.contains(&(r + first)));
            let r = part.rows();
            let (a, b) = (rows.start.max(first) - first, (rows.end - first).min(part.count + 1));
            out.lines.extend(r.lines[a.min(part.count)..b.min(part.count)].iter().cloned());
            out.lines.extend((b > part.count).then(Line::default));
            out.blocks.extend(r.blocks.iter().filter(|(a, ..)| inside(a)).map(|(a, z, c)| (a + first, z + first, c.clone())));
            out.steps.extend(r.steps.iter().filter(|(row, _)| inside(row)).map(|(row, u)| (row + first, i, *u)));
            out.chips.extend(r.chips.iter().filter(|(row, ..)| inside(row)).map(|(row, x, w, c)| (row + first, *x, *w, c.clone())));
        }
        let at = self.items_len();
        out.lines.extend(self.after[rows.start.max(at) - at..rows.end.max(at) - at].iter().cloned());
        count_copied(out.lines.len());
        out
    }

    /// The part of item `i`, when the row `row` is in it, with its first row.
    fn part_at(&self, row: usize) -> Option<(usize, &Part, usize)> {
        self.item_of(row).map(|i| (i, &*self.parts[i], self.first(i)))
    }

    /// The shell blocks that start in the rows `rows`.
    pub fn blocks_in(&self, rows: Range<usize>) -> Vec<(usize, usize, String)> {
        let blocks = |(i, first): (usize, usize)| self.parts[i].rows().blocks.iter().map(|(a, z, c)| (a + first, z + first, c.clone())).collect::<Vec<_>>();
        self.items_in(rows.clone()).flat_map(blocks).filter(|(a, ..)| rows.contains(a)).collect()
    }

    /// The command of the shell block over row `row`.
    pub fn block_at(&self, row: usize) -> Option<String> {
        let (_, part, first) = self.part_at(row)?;
        part.rows().blocks.iter().find(|(a, b, _)| (a + first..b + first).contains(&row)).map(|(.., c)| c.clone())
    }

    /// The item and the step at row `row`, when a step is there.
    pub fn step_at(&self, row: usize) -> Option<(usize, Option<usize>)> {
        let (i, part, first) = self.part_at(row)?;
        part.rows().steps.iter().find(|(r, _)| r + first == row).map(|(_, u)| (i, *u))
    }

    /// The last row with text; the first row when none has text.
    pub fn last_text(&self) -> usize {
        let text = |l: &Line| l.spans.iter().any(|s| !s.content.trim().is_empty());
        if let Some(k) = self.after.iter().rposition(text) {
            return self.items_len() + k;
        }
        (0..self.parts.len()).rev().find_map(|i| self.parts[i].rows().lines.iter().rposition(text).map(|k| self.first(i) + k)).unwrap_or(0)
    }

    /// The rows of the item of row `row` as text, or the rows after the items.
    pub fn around(&self, row: usize) -> Local {
        let texts = |lines: &[Line]| lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect::<String>()).collect::<Vec<_>>();
        let (first, mut rows) = match self.part_at(row) {
            Some((_, part, first)) => (first, texts(&part.rows().lines)),
            None => (self.items_len(), texts(&self.after)),
        };
        rows.insert(0, String::new());
        rows.push(String::new());
        Local { first, rows }
    }
}

#[cfg(test)]
#[path = "shown_tests.rs"]
mod tests;
