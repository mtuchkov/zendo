//! The rows of the transcript as the rows of its items (VIEW-4, VIEW-6, BUDGET-1): each item keeps
//! its rows, or only their count until a draw or the cursor needs them; the sums of the rows before
//! the items find the item of a row by a binary search. The view of the chat, its frozen rows and
//! the cursor of the transcript share the items: a draw copies only the rows of its window.
use super::Rows;
use ratatui::text::Line;
use std::cell::{Cell, OnceCell};
use std::ops::Range;
use std::rc::Rc;

/// The rows of one item, without the empty row after it; the places in them count from its first
/// row.
#[derive(Default)]
pub struct ItemRows {
    pub lines: Vec<Line<'static>>,
    /// The shell blocks: their first row, the row after them, their command.
    pub blocks: Vec<(usize, usize, String)>,
    /// The rows of the steps of a run of tools, and the step of each.
    pub steps: Vec<(usize, Option<usize>)>,
    /// The chips of a message of the user: the row, the first column, the width, the text.
    pub chips: Vec<(usize, u16, u16, String)>,
}

type Make = Box<dyn FnOnce() -> ItemRows>;

/// An item of the transcript: its rows, or the count of its rows and the render that makes them.
pub struct Part {
    count: usize,
    rows: OnceCell<ItemRows>,
    make: Cell<Option<Make>>,
}

impl Part {
    /// An item with its rows.
    pub fn made(rows: ItemRows) -> Part {
        count_made();
        Part { count: rows.lines.len(), rows: OnceCell::from(rows), make: Cell::new(None) }
    }

    /// An item of `count` rows that `make` renders when a draw or the cursor needs them.
    pub fn later(count: usize, make: impl FnOnce() -> ItemRows + 'static) -> Part {
        Part { count, rows: OnceCell::new(), make: Cell::new(Some(Box::new(make))) }
    }

    /// The rows of the item, without the empty row after it.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The rows; the first call renders them. They keep the count, so the sums stay true.
    pub fn rows(&self) -> &ItemRows {
        self.rows.get_or_init(|| {
            count_made();
            let mut rows = self.make.take().map(|make| make()).unwrap_or_default();
            debug_assert_eq!(rows.lines.len(), self.count, "the count of the rows of an item");
            rows.lines.resize(self.count, Line::default());
            rows
        })
    }
}

/// The rows of a transcript: the items with the sums of their rows, each item with an empty row
/// after it, then the rows after the items (the state of the turn, the queue, the agent).
#[derive(Clone)]
pub struct Shown {
    parts: Rc<Vec<Rc<Part>>>,
    /// The rows before each item, and the rows of all items at the end.
    sums: Rc<Vec<usize>>,
    after: Rc<Vec<Line<'static>>>,
}

impl Default for Shown {
    fn default() -> Self {
        Shown::new(Rc::default(), Rc::new(vec![0]), Vec::new())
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
    pub fn new(parts: Rc<Vec<Rc<Part>>>, sums: Rc<Vec<usize>>, after: Vec<Line<'static>>) -> Shown {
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
        self.sums.last().copied().unwrap_or(0)
    }

    /// The item of row `row`; none for a row after the items.
    fn item_of(&self, row: usize) -> Option<usize> {
        (row < self.items_len()).then(|| self.sums.partition_point(|&s| s <= row) - 1)
    }

    /// `read` of row `row`.
    fn with_line<R>(&self, row: usize, read: impl FnOnce(&Line<'static>) -> R) -> Option<R> {
        let Some(i) = self.item_of(row) else { return self.after.get(row - self.items_len()).map(read) };
        let (part, at) = (&self.parts[i], row - self.sums[i]);
        Some(if at < part.count { read(&part.rows().lines[at]) } else { read(&Line::default()) })
    }

    /// The text of row `row`.
    pub fn text(&self, row: usize) -> Option<String> {
        self.with_line(row, |l| l.spans.iter().map(|s| s.content.as_ref()).collect())
    }

    /// The text of all rows: for a test.
    pub fn texts(&self) -> Vec<String> {
        (0..self.len()).filter_map(|r| self.text(r)).collect()
    }

    /// The items with a row in `rows`, with their first rows.
    fn items_in(&self, rows: Range<usize>) -> impl Iterator<Item = (usize, usize)> + '_ {
        let end = rows.end.min(self.items_len());
        let items = match (rows.start < end).then(|| self.item_of(rows.start)).flatten() {
            Some(first) => first..self.sums.partition_point(|&s| s < end),
            None => 0..0,
        };
        items.map(|i| (i, self.sums[i]))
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
        self.item_of(row).map(|i| (i, &*self.parts[i], self.sums[i]))
    }

    /// The shell blocks that start in the rows `rows`.
    pub fn blocks_in(&self, rows: Range<usize>) -> Vec<(usize, usize, String)> {
        let blocks = self.items_in(rows.clone()).flat_map(|(i, first)| self.parts[i].rows().blocks.iter().map(move |(a, z, c)| (a + first, z + first, c)));
        blocks.filter(|(a, ..)| rows.contains(a)).map(|(a, z, c)| (a, z, c.clone())).collect()
    }

    /// The command of the shell block over row `row`.
    pub fn block_at(&self, row: usize) -> Option<&str> {
        let (_, part, first) = self.part_at(row)?;
        part.rows().blocks.iter().find(|(a, b, _)| (a + first..b + first).contains(&row)).map(|(.., c)| c.as_str())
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
        (0..self.parts.len()).rev().find_map(|i| self.parts[i].rows().lines.iter().rposition(text).map(|k| self.sums[i] + k)).unwrap_or(0)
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

thread_local! {
    /// The items whose rows the view rendered on this thread.
    static MADE: Cell<usize> = const { Cell::new(0) };
    /// The rows that windows copied on this thread.
    static COPIED: Cell<usize> = const { Cell::new(0) };
}

fn count_made() {
    MADE.set(MADE.get() + 1);
}

fn count_copied(rows: usize) {
    COPIED.set(COPIED.get() + rows);
}

/// The items whose rows the view rendered: a test counts the work of an event of the agent and of
/// a draw (BUDGET-1).
pub fn items_made() -> usize {
    MADE.get()
}

/// The rows that the windows of the transcript copied, for the same tests.
pub fn rows_copied() -> usize {
    COPIED.get()
}

#[cfg(test)]
#[path = "shown_tests.rs"]
mod tests;
