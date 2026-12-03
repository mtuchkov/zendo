//! The rows that the items of the transcripts hold (VIEW-6, BUDGET-1, in the style of DOC-26): the
//! rows that the last draw used stay, and of the others a limit of rows, the ones used longest ago
//! out first. An item whose rows go keeps the count of its rows, so the sums stay, and renders them
//! again when a draw or the cursor needs them: a width or a thread that comes back costs the items
//! of its window.
use super::shown::ItemRows;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// The rows that the items keep beyond the rows of the last draw: a few hundred screens, some MB,
/// as the store of the blocks of a document keeps (DOC-26).
pub const SPARE_ROWS: usize = 16_384;

/// The rows of one item while it holds them, and the draw that used them last.
#[derive(Default)]
pub(super) struct Held {
    pub rows: RefCell<Option<Rc<ItemRows>>>,
    pub used: Cell<u64>,
}

/// The items that hold rows, with the count of their rows.
struct Memory {
    held: Vec<(Weak<Held>, usize)>,
    /// The rows of the items in `held`, at least: an item that went still counts until a trim.
    rows: usize,
    /// The number of the current draw.
    now: u64,
    spare: usize,
}

thread_local! {
    static MEMORY: RefCell<Memory> = const { RefCell::new(Memory { held: Vec::new(), rows: 0, now: 1, spare: SPARE_ROWS }) };
}

/// A new draw starts: the rows that it uses stay over the limit.
pub fn next_draw() {
    MEMORY.with_borrow_mut(|m| m.now += 1);
}

/// The rows of `held` are used now.
pub(super) fn use_rows(held: &Held) {
    held.used.set(MEMORY.with_borrow(|m| m.now));
}

/// `held` holds `rows` new rows.
pub(super) fn keep(held: &Rc<Held>, rows: usize) {
    use_rows(held);
    MEMORY.with_borrow_mut(|m| {
        m.held.push((Rc::downgrade(held), rows));
        m.rows += rows;
    });
}

/// The items that the current draw did not use drop their rows, the ones used longest ago first,
/// until the others are within the limit; over it, down to half of it, so that the next draws do
/// not sort again.
pub fn trim() {
    MEMORY.with_borrow_mut(|m| {
        if m.rows > m.spare {
            m.trim();
        }
    });
}

impl Memory {
    fn trim(&mut self) {
        let now = self.now;
        let mut live: Vec<(Rc<Held>, usize)> = self.held.drain(..).filter_map(|(h, n)| h.upgrade().filter(|h| h.rows.borrow().is_some()).map(|h| (h, n))).collect();
        live.sort_by_key(|(h, _)| h.used.get());
        let used: usize = live.iter().filter(|(h, _)| h.used.get() == now).map(|(_, n)| n).sum();
        let mut rows: usize = live.iter().map(|(_, n)| n).sum();
        let keep = if rows <= used + self.spare { rows } else { used + self.spare / 2 };
        for (h, n) in live {
            if rows > keep && h.used.get() != now {
                h.rows.borrow_mut().take();
                rows -= n;
            } else {
                self.held.push((Rc::downgrade(&h), n));
            }
        }
        self.rows = rows;
    }
}

/// The rows that the items hold, and of them the rows that the current draw used: for a test and
/// the probe of the memory.
pub fn rows_held() -> (usize, usize) {
    MEMORY.with_borrow(|m| {
        let live = m.held.iter().filter_map(|(h, n)| h.upgrade().filter(|h| h.rows.borrow().is_some()).map(|h| (h.used.get() == m.now, *n)));
        live.fold((0, 0), |(all, used), (now, n)| (all + n, used + if now { n } else { 0 }))
    })
}

/// The limit of the rows beyond the rows of the current draw, for a test.
#[cfg(test)]
pub fn set_spare_rows(rows: usize) {
    MEMORY.with_borrow_mut(|m| m.spare = rows);
}

thread_local! {
    /// The items whose rows the view rendered on this thread.
    static MADE: Cell<usize> = const { Cell::new(0) };
    /// The rows that windows copied on this thread.
    static COPIED: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn count_made() {
    MADE.set(MADE.get() + 1);
}

pub(super) fn count_copied(rows: usize) {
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
