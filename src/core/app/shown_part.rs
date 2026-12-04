//! One item of the shown transcript (VIEW-4, VIEW-6, BUDGET-1): the count of its rows, which is a
//! guess until the item is counted or rendered, its rows while it holds them, and the render that
//! makes them, again after the limit of memory took them (`shown_held`).
use crate::core::app::shown_held::{HeldRows, count_counted, count_made, keep, use_rows};
use ratatui::text::Line;
use std::cell::Cell;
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

/// The count of the rows of an item with no render of them.
pub type Counter = Box<dyn Fn() -> usize>;

/// An item of the transcript. Its count is the count of its render once the item is sure; a holder
/// of sums of rows follows a count that changed when it settles the item (`Laid::reconcile`).
pub struct Part {
    count: Cell<usize>,
    /// The count is counted or is the count of the render; else it is a guess.
    sure: Cell<bool>,
    /// The counter gave the count: a render with another count is a defect of the counter, which
    /// a debug build tells; the count follows the render.
    counted: Cell<bool>,
    /// The bytes of the source of the item, roughly: what a count of it costs.
    size: usize,
    held: Rc<HeldRows>,
    counter: Option<Counter>,
    make: Box<dyn Fn() -> ItemRows>,
}

impl Part {
    /// An item that `make` renders now.
    pub fn made(make: impl Fn() -> ItemRows + 'static) -> Part {
        let part = Part::lazy(0, 0, None, make);
        part.rows();
        part
    }

    /// An item of `count` rows that `make` renders when a draw or the cursor needs them.
    pub fn later(count: usize, make: impl Fn() -> ItemRows + 'static) -> Part {
        let part = Part::lazy(0, count, None, make);
        part.sure.set(true);
        part
    }

    /// An item of about `guess` rows and `size` bytes of source: `counter` counts its rows when
    /// the budget of a cycle reaches it, or `make` renders them when there is no counter or a
    /// draw or the cursor needs them first.
    pub fn lazy(size: usize, guess: usize, counter: Option<Counter>, make: impl Fn() -> ItemRows + 'static) -> Part {
        Part { count: Cell::new(guess), sure: Cell::new(false), counted: Cell::new(false), size, held: Rc::default(), counter, make: Box::new(make) }
    }

    /// The rows of the item, without the empty row after it: a guess until the item is sure.
    pub fn count(&self) -> usize {
        self.count.get()
    }

    /// The count is not a guess.
    pub fn sure(&self) -> bool {
        self.sure.get()
    }

    pub fn size(&self) -> usize {
        self.size
    }

    /// The count of a guessed item becomes sure: counted, or rendered when it has no counter.
    pub fn settle(&self) {
        if self.sure.get() {
            return;
        }
        match &self.counter {
            Some(counter) => {
                count_counted();
                self.count.set(counter());
                self.sure.set(true);
                self.counted.set(true);
            }
            None => drop(self.rows()),
        }
    }

    /// The rows; a call when the item holds none renders them. The count follows the render, also
    /// a count that differed from it.
    pub fn rows(&self) -> Rc<ItemRows> {
        use_rows(&self.held);
        if let Some(rows) = self.held.rows.borrow().clone() {
            return rows;
        }
        count_made();
        let rows = Rc::new((self.make)());
        debug_assert!(!self.counted.get() || rows.lines.len() == self.count.get(), "the count of the rows of an item: {} of {}", self.count.get(), rows.lines.len());
        self.count.set(rows.lines.len());
        self.sure.set(true);
        *self.held.rows.borrow_mut() = Some(rows.clone());
        keep(&self.held, rows.lines.len());
        rows
    }

    /// The rows when the item holds them.
    #[cfg(test)]
    pub(super) fn held(&self) -> Option<Rc<ItemRows>> {
        self.held.rows.borrow().clone()
    }
}
