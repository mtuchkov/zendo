//! `update` keeps the laid rows of a thread current (MODEL-7, VIEW-4, BUDGET-1): after a change of
//! the items, the entries from the first changed item follow, which the log of the changes names;
//! the last item is laid at once, each other new item gets a guess of its rows. A cycle counts a
//! budget of bytes of the guessed items, from the end of the thread to its start, and a window
//! lays its own items, so that no message pays for the whole thread.
use super::{Entry, Laid};
use crate::core::shared::{Item, Items};
use crate::core::transcript::lay;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

/// The bytes of the items that one cycle counts: about a millisecond.
pub const COUNT_BYTES: usize = 16 * 1024;
/// What a step over an item that is counted costs of that budget: a cycle walks a bounded number
/// of items.
const STEP_BYTES: usize = 64;
/// The new items of a cycle from which it counts no item of the budget: the first cycle of a
/// long thread, a new width, a batch of a replay.
const MANY_ITEMS: usize = 64;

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

/// An entry for `it`: laid at once, or with a guess of its rows.
fn entry(it: &Item, stamp: u64, w: usize, at_once: bool) -> Entry {
    if at_once {
        let rows = Rc::new(lay::item_inked(it, w));
        return Entry { stamp, count: rows.rows.len(), sure: true, counted: false, size: 0, used: 0, rows: Some(rows) };
    }
    let (size, guess) = lay::guess_rows(it, w);
    Entry { stamp, count: guess, sure: false, counted: false, size, used: 0, rows: None }
}

impl Laid {
    /// The entries follow `items` when the items changed, at the width `width`: a thread with no
    /// change keeps its rows, also at another width, until its next change or cycle.
    pub(in crate::core::transcript) fn follow(&mut self, width: usize, items: &Items) {
        if self.width == 0 || items.fronts() != self.fronts || items.last_change() != self.seen {
            self.sync(width, items);
        }
    }

    /// The entries are those of `items` at the width `width`: another width lays all items again,
    /// as guesses; the items that changed since the last call get new entries, the others keep
    /// theirs. Before the chat pane told its width, there are no rows.
    fn sync(&mut self, width: usize, items: &Items) {
        if width == 0 {
            return;
        }
        if width != self.width {
            let memory = self.memory.emptied();
            *self = Laid { width, fronts: items.fronts(), budget: self.budget, moves: self.moves, memory, work: self.work, ..Laid::default() };
        }
        self.follow_fronts(items);
        if let Some(from) = items.changed_since(self.seen) {
            self.follow_from(from.min(self.entries.len()), items);
        }
        self.seen = items.last_change();
        self.trim();
    }

    /// A cycle: the entries follow, and a part of the guessed items is counted. A cycle that got
    /// many new items paid for them: it counts none besides.
    pub(in crate::core::transcript) fn fit(&mut self, width: usize, items: &Items) {
        self.memory.tick += 1;
        self.sync(width, items);
        let budget = if self.fresh > MANY_ITEMS { 0 } else { self.budget };
        self.fresh = 0;
        self.count_some(budget, items);
        self.trim();
    }

    /// The items that went before the first item since the last call are laid and go before the
    /// entries: the others keep their rows and their sums (BUDGET-1).
    fn follow_fronts(&mut self, items: &Items) {
        let new = items.fronts().saturating_sub(self.fronts);
        self.work.visited += new;
        for (i, it) in (0..new).rev().filter_map(|i| Some((i, items.get(i)?))) {
            let e = entry(it, items.stamp(i), self.width, true);
            self.sums.push_front(self.sums[0] - (e.count + 1) as isize);
            self.entries.push_front(e);
            self.fronts += 1;
            self.made(0);
        }
        self.sure += new;
        self.fronts = items.fronts();
    }

    /// The entries from the item `from`: an entry of the same stamp stays, the others are new: the
    /// last item is laid at once, the others get a guess of their rows until `count_some` or a
    /// window settles them; the sums follow.
    fn follow_from(&mut self, from: usize, items: &Items) {
        self.work.visited += items.len().saturating_sub(from);
        let mut old: HashMap<u64, (usize, Entry)> = self.entries.drain(from..).enumerate().map(|(k, e)| (e.stamp, (from + k, e))).collect();
        for (i, it) in (from..items.len()).filter_map(|i| Some((i, items.get(i)?))) {
            match old.remove(&items.stamp(i)) {
                Some((was, e)) => {
                    self.entries.push_back(e);
                    self.moved(was, i);
                }
                None => {
                    let e = entry(it, items.stamp(i), self.width, i + 1 == items.len());
                    let laid = e.rows.is_some();
                    self.entries.push_back(e);
                    self.fresh += 1;
                    if laid {
                        self.made(i);
                    }
                }
            }
            if !self.entries[i].sure {
                self.sure = i + 1;
            }
        }
        old.into_values().for_each(|(_, e)| self.memory.gone(&e));
        self.resum(from);
    }

    /// The items before the sure ones get their counts, the last first, until `budget` bytes of
    /// them are counted; the sums follow. The end of the thread, where the view starts, is sure
    /// first, and a cycle counts a bounded part of a long thread.
    fn count_some(&mut self, budget: usize, items: &Items) {
        let (from, mut left) = (self.sure.min(self.entries.len()), budget as isize);
        let mut i = from;
        while i > 0 && left > 0 {
            i -= 1;
            let e = &self.entries[i];
            left -= if e.sure { STEP_BYTES } else { e.size.max(STEP_BYTES) } as isize;
            self.work.visited += 1;
            self.count(i, items);
        }
        self.reconcile(i..from);
        self.sure = i;
    }

    /// The count of a guessed item becomes sure: counted, or laid when it has no count of its own.
    fn count(&mut self, i: usize, items: &Items) {
        if self.entries[i].sure {
            return;
        }
        match items.get(i).and_then(|it| lay::count_rows(it, self.width)) {
            Some(n) => {
                self.work.counted += 1;
                let e = &mut self.entries[i];
                (e.count, e.sure, e.counted) = (n, true, true);
            }
            None => self.lay(i, items),
        }
    }

    /// The item `i` has its rows: laid now when the model holds none. The count follows the
    /// layout, also a count that differed from it.
    fn lay(&mut self, i: usize, items: &Items) {
        self.touch(i);
        if self.entries[i].rows.is_some() {
            return;
        }
        let Some(it) = items.get(i) else { return };
        let rows = Rc::new(lay::item_inked(it, self.width));
        let e = &mut self.entries[i];
        debug_assert!(!e.counted || rows.rows.len() == e.count, "the count of the rows of an item: {} of {}", e.count, rows.rows.len());
        (e.count, e.sure, e.rows) = (rows.rows.len(), true, Some(rows));
        self.made(i);
    }

    /// The items with a row in `rows` are laid, and the sums follow their counts: the rows below
    /// an item whose count was a guess move, the rows above it stay. True when a row moved; the
    /// caller keeps its rows with `place_of` before and `row_of` after.
    pub(in crate::core::transcript) fn settle(&mut self, rows: Range<usize>, items: &Items) -> bool {
        let window = self.items_in(rows);
        window.clone().for_each(|i| self.lay(i, items));
        let moved = self.reconcile(window);
        self.trim();
        moved
    }
}
