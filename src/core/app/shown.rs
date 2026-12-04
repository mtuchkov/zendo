//! The rows of the transcript as the rows of its items (VIEW-4, VIEW-6, BUDGET-1): each item keeps
//! its rows, or only their count until a draw or the cursor needs them; the sums of the rows before
//! the items find the item of a row by a binary search. The view of the chat and the cursor of the
//! transcript share the items and their sums; frozen rows have sums of their own. A draw copies
//! only the rows of its window. The count of an item far from the window is a guess: `settle`
//! gives the items of a window their real counts before the window is read.
use super::Rows;
use super::shown_held::count_copied;
pub use super::shown_held::{items_counted, items_made, rows_copied};
pub use laid::{Laid, RowPlace};
pub use part::{Counter, ItemRows, Part};
use ratatui::text::Line;
use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

/// The rows of a transcript: the items with the sums of their rows, each item with an empty row
/// after it, then the rows after the items (the state of the turn, the queue, the agent).
#[derive(Clone, Default)]
pub struct Shown {
    /// The items and their sums, shared with the cache of the view that follows the thread.
    laid: Rc<RefCell<Laid>>,
    after: Rc<Vec<Line<'static>>>,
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
    pub fn new(laid: Rc<RefCell<Laid>>, after: Vec<Line<'static>>) -> Shown {
        Shown { laid, after: Rc::new(after) }
    }

    /// Rows that are not of items.
    pub fn from_lines(lines: Vec<Line<'static>>) -> Shown {
        Shown { after: Rc::new(lines), ..Shown::default() }
    }

    /// The same rows with sums of their own: what the cache of the view changes later does not
    /// reach them (PANES-51).
    pub fn frozen(&self) -> Shown {
        super::shown_held::count_frozen(self.laid.borrow().len());
        Shown { laid: Rc::new(RefCell::new(self.laid.borrow().clone())), after: self.after.clone() }
    }

    /// The cache of the view holds the sums of these rows too: a change of them there shows here.
    pub fn shared(&self) -> bool {
        Rc::strong_count(&self.laid) > 1
    }

    /// More rows after the items.
    pub fn push_after(&mut self, lines: impl IntoIterator<Item = Line<'static>>) {
        Rc::make_mut(&mut self.after).extend(lines);
    }

    pub fn len(&self) -> usize {
        self.laid.borrow().rows() + self.after.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The items with a row in `rows` render, and the sums follow their counts: the rows below an
    /// item whose count was a guess move, the rows above it stay. True when a row moved; the
    /// caller keeps its rows with `place_of` before and `row_of` after.
    pub fn settle(&self, rows: Range<usize>) -> bool {
        let mut laid = self.laid.borrow_mut();
        let items = laid.items_in(rows);
        items.clone().for_each(|i| drop(laid.part(i).rows()));
        laid.reconcile(items)
    }

    /// The place of row `row`: its item and the row in it.
    pub fn place_of(&self, row: usize) -> RowPlace {
        let laid = self.laid.borrow();
        laid.place_of(row.min(laid.rows() + self.after.len()))
    }

    /// The row of `place` now.
    pub fn row_of(&self, place: RowPlace) -> usize {
        self.laid.borrow().row_of(place)
    }

    /// The rows from the first row of the last item of `old` to the end, less the same rows of
    /// `old`: the rows that came below `old` (PANES-53). The counts of earlier items, which may
    /// be guesses in one and counted in the other, do not count.
    pub fn new_below(&self, old: &Shown) -> usize {
        let Some(last) = old.laid.borrow().last_item() else { return self.len().saturating_sub(old.len()) };
        (self.len().saturating_sub(self.row_of(last))).saturating_sub(old.len() - old.row_of(last))
    }

    /// `read` of row `row`.
    fn with_line<R>(&self, row: usize, read: impl FnOnce(&Line<'static>) -> R) -> Option<R> {
        let laid = self.laid.borrow();
        let Some(i) = laid.item_of(row) else { return self.after.get(row - laid.rows()).map(read) };
        let at = row - laid.first(i);
        let rows = (at < laid.count_at(i)).then(|| laid.part(i).rows());
        Some(match rows.as_ref().and_then(|r| r.lines.get(at)) {
            Some(line) => read(line),
            None => read(&Line::default()),
        })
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
        let laid = self.laid.borrow();
        let held = laid.parts().filter_map(|p| p.held());
        held.fold((0, 0), |(n, b), r| (n + r.lines.len(), b + r.lines.iter().map(bytes).sum::<usize>()))
    }

    /// The items whose count is still a guess, for a test.
    #[cfg(test)]
    pub fn guesses(&self) -> usize {
        self.laid.borrow().parts().filter(|p| !p.sure()).count()
    }

    /// The text of all rows, each item with the count of its render: for a test.
    pub fn texts(&self) -> Vec<String> {
        while self.settle(0..self.len()) {}
        (0..self.len()).filter_map(|r| self.text(r)).collect()
    }

    /// The items with a row in the view of `h` rows from the row `start`, or in a screen above or
    /// below it, render if they did not yet: `update` makes them, and a page up or down finds
    /// them made (VIEW-4).
    pub fn prepare(&self, start: usize, h: usize) {
        let laid = self.laid.borrow();
        laid.items_in(around(start, h)).for_each(|i| drop(laid.part(i).rows()));
    }

    /// The rows `rows` with the places that start in them, in rows of the transcript: a draw
    /// copies only these rows. An item whose count the sums do not have yet (no `settle` came
    /// before the read) shows in the rows that the sums give it.
    pub fn window(&self, rows: Range<usize>) -> Rows {
        let rows = rows.start.min(self.len())..rows.end.min(self.len());
        let laid = self.laid.borrow();
        let mut out = Rows::default();
        for i in laid.items_in(rows.clone()) {
            let (first, count, r) = (laid.first(i), laid.count_at(i), laid.part(i).rows());
            let inside = |r: &usize| rows.contains(&(r + first));
            let (a, b) = (rows.start.max(first) - first, (rows.end - first).min(count + 1));
            out.lines.extend((a.min(count)..b.min(count)).map(|k| r.lines.get(k).cloned().unwrap_or_default()));
            out.lines.extend((b > count).then(Line::default));
            out.blocks.extend(r.blocks.iter().filter(|(a, ..)| inside(a)).map(|(a, z, c)| (a + first, z + first, c.clone())));
            out.steps.extend(r.steps.iter().filter(|(row, _)| inside(row)).map(|(row, u)| (row + first, i, *u)));
            out.chips.extend(r.chips.iter().filter(|(row, ..)| inside(row)).map(|(row, x, w, c)| (row + first, *x, *w, c.clone())));
        }
        let at = laid.rows();
        out.lines.extend(self.after[rows.start.max(at) - at..rows.end.max(at) - at].iter().cloned());
        count_copied(out.lines.len());
        out
    }

    /// The item of row `row`, when the row is of an item, with its rows and its first row.
    fn part_at(&self, row: usize) -> Option<(usize, Rc<ItemRows>, usize)> {
        let laid = self.laid.borrow();
        laid.item_of(row).map(|i| (i, laid.part(i).rows(), laid.first(i)))
    }

    /// The shell blocks that start in the rows `rows`.
    pub fn blocks_in(&self, rows: Range<usize>) -> Vec<(usize, usize, String)> {
        let laid = self.laid.borrow();
        let blocks = |i: usize| laid.part(i).rows().blocks.iter().map(|(a, z, c)| (a + laid.first(i), z + laid.first(i), c.clone())).collect::<Vec<_>>();
        laid.items_in(rows.clone()).flat_map(blocks).filter(|(a, ..)| rows.contains(a)).collect()
    }

    /// The command of the shell block over row `row`.
    pub fn block_at(&self, row: usize) -> Option<String> {
        let (_, rows, first) = self.part_at(row)?;
        rows.blocks.iter().find(|(a, b, _)| (a + first..b + first).contains(&row)).map(|(.., c)| c.clone())
    }

    /// The item and the step at row `row`, when a step is there.
    pub fn step_at(&self, row: usize) -> Option<(usize, Option<usize>)> {
        let (i, rows, first) = self.part_at(row)?;
        rows.steps.iter().find(|(r, _)| r + first == row).map(|(_, u)| (i, *u))
    }

    /// The last row with text; the first row when none has text.
    pub fn last_text(&self) -> usize {
        let text = |l: &Line| l.spans.iter().any(|s| !s.content.trim().is_empty());
        let laid = self.laid.borrow();
        if let Some(k) = self.after.iter().rposition(text) {
            return laid.rows() + k;
        }
        (0..laid.len()).rev().find_map(|i| laid.part(i).rows().lines.iter().rposition(text).map(|k| laid.first(i) + k)).unwrap_or(0)
    }

    /// The rows of the item of row `row` as text, or the rows after the items.
    pub fn around(&self, row: usize) -> Local {
        let texts = |lines: &[Line]| lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect::<String>()).collect::<Vec<_>>();
        let (first, mut rows) = match self.part_at(row) {
            Some((_, rows, first)) => (first, texts(&rows.lines)),
            None => (self.laid.borrow().rows(), texts(&self.after)),
        };
        rows.insert(0, String::new());
        rows.push(String::new());
        Local { first, rows }
    }
}

/// The rounds that settle the items of a window of `h` rows at most. A count that arrives moves
/// the window, and the items that it then reaches settle in the next round, until none moves: an
/// item has a row at least, so the rounds that the rows of the window and its margin allow.
pub fn settles(h: usize) -> usize {
    3 * h + 3
}

/// The rows of a view of `h` rows from the row `start`, with a screen above and below it: what a
/// page up or down reaches (VIEW-4).
pub fn around(start: usize, h: usize) -> Range<usize> {
    start.saturating_sub(h)..start + 2 * h
}

#[path = "shown_laid.rs"]
mod laid;
#[path = "shown_part.rs"]
mod part;

#[cfg(test)]
#[path = "shown_tests.rs"]
pub(crate) mod tests;
