//! The rows that the items of the transcripts hold (VIEW-6, BUDGET-1, in the style of DOC-26): the
//! rows that the last fit and the last draw read stay, also when they are over the limit, and of
//! the others a limit of rows, the ones used longest ago out first. An item whose rows go keeps the count of its rows, so the sums stay, and renders them
//! again when a draw or the cursor needs them: a width or a thread that comes back costs the items
//! of its window. The rows over the limit go in parts, a bounded number of rows a trim, so that no
//! cycle pays for all of them.
use super::shown::ItemRows;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::{Rc, Weak};

/// The rows that the items keep beyond the rows of the last draw: a few hundred screens, some MB,
/// as the store of the blocks of a document keeps (DOC-26).
pub const SPARE_ROWS: usize = 16_384;

/// The rows that one trim drops: a part of a millisecond. A trim drops more only to keep the bound
/// of memory: the rows that wait for their drop are at most the limit.
pub const DROP_ROWS: usize = 1024;

/// The rows of one item while it holds them, and the draw that used them last.
#[derive(Default)]
pub(in crate::core::app) struct HeldRows {
    pub rows: RefCell<Option<Rc<ItemRows>>>,
    pub used: Cell<u64>,
}

/// The items that hold rows, with the count of their rows.
struct Memory {
    held: Vec<(Weak<HeldRows>, usize)>,
    /// The rows of the items in `held`, at least: an item that went still counts until a trim.
    rows: usize,
    /// The number of the current read of the rows of a thread.
    now: u64,
    /// An item gave its rows since `now` rose.
    read: bool,
    spare: usize,
    /// The items that the last choice took to drop, the ones used longest ago first, and their
    /// rows; `rows` at that choice.
    doomed: VecDeque<(Weak<HeldRows>, usize)>,
    waiting: usize,
    chosen: usize,
}

/// The reads whose rows stay over the limit: this one, and the two before it that read rows. A
/// cycle is a fit and a draw, and the trim of each runs before it reads its window: the rows of
/// the window and of its margin are the rows of the read before, and of the one before that.
const LAST_READS: u64 = 2;

thread_local! {
    static MEMORY: RefCell<Memory> = const { RefCell::new(Memory { held: Vec::new(), rows: 0, now: LAST_READS, read: false, spare: SPARE_ROWS, doomed: VecDeque::new(), waiting: 0, chosen: 0 }) };
}

/// A new read of the rows of a thread starts, for a fit or a draw: the rows that it uses stay over
/// the limit. A read that used no row is no read of its own.
pub fn next_draw() {
    MEMORY.with_borrow_mut(|m| (m.now, m.read) = (m.now + u64::from(m.read), false));
}

/// The rows of `held` are used now.
pub(in crate::core::app) fn use_rows(held: &HeldRows) {
    held.used.set(MEMORY.with_borrow_mut(|m| {
        m.read = true;
        m.now
    }));
}

/// `held` holds `rows` new rows.
pub(in crate::core::app) fn keep(held: &Rc<HeldRows>, rows: usize) {
    use_rows(held);
    MEMORY.with_borrow_mut(|m| {
        m.held.push((Rc::downgrade(held), rows));
        m.rows += rows;
    });
}

/// The items that the last reads did not use drop their rows, the ones used longest ago first,
/// until the others are within the limit; over it, down to half of it, so that the next draws do
/// not sort again. One trim drops `DROP_ROWS` rows of them, and the next trims the rest
/// (BUDGET-1); the rows that wait, and the rows that came since the choice, are at most the limit
/// each: a trim drops what is over that at once.
pub fn trim() {
    MEMORY.with_borrow_mut(|m| {
        if m.rows > m.chosen + m.spare {
            m.drop_rows(usize::MAX);
        }
        if m.doomed.is_empty() && m.rows > m.spare {
            m.choose();
        }
        m.drop_rows(DROP_ROWS.max(m.waiting.saturating_sub(m.spare)));
    });
}

impl Memory {
    /// The items that go: of the items not of the last reads, the ones used longest ago.
    fn choose(&mut self) {
        let last = |h: &HeldRows| h.used.get() + LAST_READS >= self.now;
        let mut live: Vec<(Rc<HeldRows>, usize)> = self.held.drain(..).filter_map(|(h, n)| h.upgrade().filter(|h| h.rows.borrow().is_some()).map(|h| (h, n))).collect();
        live.sort_by_key(|(h, _)| h.used.get());
        let used: usize = live.iter().filter(|(h, _)| last(h)).map(|(_, n)| n).sum();
        let rows: usize = live.iter().map(|(_, n)| n).sum();
        let keep = if rows <= used + self.spare { rows } else { used + self.spare / 2 };
        // The oldest first: the rows of the last reads come last, and `keep` holds them all.
        let mut left = rows;
        for (h, n) in live {
            if left > keep {
                self.doomed.push_back((Rc::downgrade(&h), n));
                left -= n;
            } else {
                self.held.push((Rc::downgrade(&h), n));
            }
        }
        (self.rows, self.chosen, self.waiting) = (rows, rows, rows - left);
    }

    /// About `most` rows of the chosen items go; an item that a read used since the choice stays.
    fn drop_rows(&mut self, most: usize) {
        let mut dropped = 0;
        while dropped < most
            && let Some((h, n)) = self.doomed.pop_front()
        {
            self.waiting -= n;
            match h.upgrade().filter(|h| h.rows.borrow().is_some()) {
                Some(h) if h.used.get() + LAST_READS >= self.now => self.held.push((Rc::downgrade(&h), n)),
                h => {
                    drop(h.and_then(|h| h.rows.borrow_mut().take()));
                    self.rows -= n;
                    dropped += n;
                }
            }
        }
    }
}

/// The rows that the items hold, and of them the rows that the last reads used: for a test and the
/// probe of the memory.
pub fn rows_held() -> (usize, usize) {
    MEMORY.with_borrow(|m| {
        let live = m.held.iter().chain(&m.doomed).filter_map(|(h, n)| h.upgrade().filter(|h| h.rows.borrow().is_some()).map(|h| (h.used.get() + LAST_READS >= m.now, *n)));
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
    /// The items whose rows the view counted with no render.
    static COUNTED: Cell<usize> = const { Cell::new(0) };
}

thread_local! {
    /// The items of the lists that a freeze copied.
    static FROZEN: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn count_frozen(items: usize) {
    FROZEN.set(FROZEN.get() + items);
}

/// The items of the lists that the freezes copied: an event of the agent and a draw copy no list
/// (BUDGET-1).
pub fn items_frozen() -> usize {
    FROZEN.get()
}

pub(in crate::core::app) fn count_counted() {
    COUNTED.set(COUNTED.get() + 1);
}

/// The items whose rows the view counted with no render (BUDGET-1).
pub fn items_counted() -> usize {
    COUNTED.get()
}

pub(in crate::core::app) fn count_made() {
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
