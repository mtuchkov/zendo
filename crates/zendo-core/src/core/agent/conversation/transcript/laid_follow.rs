//! `update` keeps the laid rows of a thread current (MODEL-7, VIEW-4, BUDGET-1). An event of the
//! agent lays nothing: the entries of the changed items, which the log of the changes names, lose
//! their rows and wait for their count, and a new item gets a guess of its rows from its size. A
//! cycle of the thread that the chat pane shows lays the last item, counts a budget of bytes of
//! the items that wait, from the end of the thread to its start, and lays the items of its
//! window: a burst of events between two cycles costs one layout, and a thread that does not show
//! costs none.
use super::{Entry, Laid};
use crate::core::agent::conversation::transcript::lay;
use crate::core::shared::{Item, Items};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

/// The bytes of the items that one cycle counts: about a millisecond.
pub const COUNT_BYTES: usize = 16 * 1024;
/// What a step over an item that is counted costs of that budget: a cycle walks a bounded number
/// of items.
const STEP_BYTES: usize = 64;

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

/// The bytes of the text of an item, roughly, and a guess of its rows at the width `w`, with no
/// read of the text: a row of text has about 64 bytes, or the width when that is less.
fn guess(it: &Item, w: usize) -> (usize, usize) {
    match it {
        Item::Tools { uses, .. } => (uses.len() * 256, uses.len() + 1),
        Item::Info(s) => (s.len(), 1),
        Item::Question(_) => (1024, 1 + 1024 / w.clamp(1, 64)),
        // A replayed question shows its question, not the context before it (review W45-4).
        Item::User(s) | Item::Steered(s) => {
            let q = lay::question_of(s);
            (q.len(), 1 + q.len() / w.clamp(1, 64))
        }
        Item::Agent(s) | Item::Blocked(s) | Item::Error(s) => {
            (s.len(), 1 + s.len() / w.clamp(1, 64))
        }
    }
}

/// A guess of the rows of `it` at the width `w`, with the empty row after it, by its text alone:
/// the same whatever was counted (PANES-65).
pub fn guessed(it: &Item, w: usize) -> usize {
    guess(it, w).1 + 1
}

/// An entry for `it` with a guess of its rows.
fn entry(it: &Item, stamp: u64, w: usize) -> Entry {
    let (size, count) = guess(it, w);
    Entry {
        stamp,
        count,
        sure: false,
        counted: false,
        size,
        used: 0,
        rows: None,
    }
}

impl Laid {
    /// The entries follow `items` when the items changed, or are a new list, at the width
    /// `width`: a thread with no change keeps its rows, also at another width, until its next
    /// change or cycle.
    pub(in crate::core::agent::conversation::transcript) fn follow(
        &mut self,
        width: usize,
        items: &Items,
    ) {
        if self.width == 0 || items.last_change() != self.seen || items.number() != self.list {
            self.sync(width, items);
        }
    }

    /// The entries are those of `items` at the width `width`, and no item is laid: another width
    /// or a new list of items makes all items guesses; the items that changed since the last call
    /// lose their rows and wait for their count, the others keep theirs. Before the chat pane told
    /// its width, there are no rows.
    fn sync(&mut self, width: usize, items: &Items) {
        if width == 0 {
            return;
        }
        if width != self.width || items.number() != self.list {
            let memory = self.memory.emptied();
            *self = Laid {
                width,
                list: items.number(),
                fronts: items.fronts(),
                budget: self.budget,
                moves: self.moves,
                memory,
                work: self.work,
                ..Laid::default()
            };
        }
        self.follow_fronts(items);
        if !self.follow_changes(items) {
            let from = items
                .changed_since(self.seen)
                .unwrap_or(0)
                .min(self.entries.len());
            self.follow_from(from, items);
        }
        self.seen = items.last_change();
    }

    /// A cycle of the thread that the chat pane shows: the entries follow, the last item, which
    /// a stream changes, is laid, and a part of the items that wait is counted.
    pub(in crate::core::agent::conversation::transcript) fn fit(
        &mut self,
        width: usize,
        items: &Items,
    ) {
        self.memory.tick += 1;
        self.sync(width, items);
        if let Some(last) = self.entries.len().checked_sub(1) {
            self.lay(last, items);
            self.reconcile(last..last + 1);
        }
        self.count_some(self.budget, items);
        self.trim();
    }

    /// The place of the item `i`: it stays when an item goes before the first one.
    fn place(&self, i: usize) -> isize {
        i as isize - self.fronts as isize
    }

    /// The items `items` wait for their count. The ranges stay few: past a limit they join.
    fn wait(&mut self, items: Range<usize>) {
        let r = self.place(items.start)..self.place(items.end);
        match self
            .guesses
            .iter_mut()
            .find(|g| g.start <= r.end && r.start <= g.end)
        {
            Some(g) => *g = g.start.min(r.start)..g.end.max(r.end),
            None => self
                .guesses
                .insert(self.guesses.partition_point(|g| g.start < r.start), r),
        }
        if self.guesses.len() > 32 {
            let whole =
                self.guesses[0].start..self.guesses.iter().map(|g| g.end).max().unwrap_or(0);
            self.guesses.clear();
            self.guesses.push(whole);
        }
    }

    /// The items that went before the first item since the last call get entries before the
    /// others, which keep their rows and their sums (BUDGET-1).
    fn follow_fronts(&mut self, items: &Items) {
        let new = items.fronts().saturating_sub(self.fronts);
        self.work.visited += new;
        for (i, it) in (0..new).rev().filter_map(|i| Some((i, items.get(i)?))) {
            let e = entry(it, items.stamp(i), self.width);
            self.sums.push_front(self.sums[0] - (e.count + 1) as isize);
            self.entries.push_front(e);
        }
        self.fronts = items.fronts();
        if new > 0 {
            self.wait(0..new);
        }
    }

    /// The changes since the last call, when each is a change of an item in its place or a new
    /// last item: only their entries change, whatever the length of the thread (BUDGET-1). False
    /// when an item went between two others, or the log does not hold the changes.
    fn follow_changes(&mut self, items: &Items) -> bool {
        let Some(changes) = items.changes_since(self.seen) else {
            return false;
        };
        let (old, mut len, mut changed) = (self.entries.len(), self.entries.len(), Vec::new());
        for i in changes {
            match i.cmp(&len) {
                Ordering::Less => changed.push(i),
                Ordering::Equal => len += 1,
                Ordering::Greater => return false,
            }
        }
        if len != items.len() {
            return false;
        }
        self.work.visited += changed.len() + len - old;
        changed
            .into_iter()
            .filter(|i| *i < old)
            .for_each(|i| self.change(i, items));
        self.entries.extend(
            (old..len).filter_map(|i| Some(entry(items.get(i)?, items.stamp(i), self.width))),
        );
        if len > old {
            self.resum(old);
            self.wait(old..len);
        }
        true
    }

    /// The item `i` changed in its place: its rows go, and it keeps the count of its rows until
    /// a cycle counts it, so the rows of the others stay.
    fn change(&mut self, i: usize, items: &Items) {
        let (Some(it), stamp) = (items.get(i), items.stamp(i)) else {
            return;
        };
        if self.entries[i].stamp == stamp {
            return;
        }
        self.memory.gone(&self.entries[i]);
        let e = &mut self.entries[i];
        (e.stamp, e.sure, e.counted, e.size, e.rows) =
            (stamp, false, false, guess(it, self.width).0, None);
        self.wait(i..i + 1);
    }

    /// The entries from the item `from`, after an item went between two others: an entry of the
    /// same stamp stays, the others are new, with a guess of their rows; the sums follow.
    fn follow_from(&mut self, from: usize, items: &Items) {
        self.work.visited += items.len().saturating_sub(from);
        let mut old: HashMap<u64, (usize, Entry)> = self
            .entries
            .drain(from..)
            .enumerate()
            .map(|(k, e)| (e.stamp, (from + k, e)))
            .collect();
        for (i, it) in (from..items.len()).filter_map(|i| Some((i, items.get(i)?))) {
            match old.remove(&items.stamp(i)) {
                Some((was, e)) => {
                    self.entries.push_back(e);
                    self.moved(was, i);
                }
                None => self
                    .entries
                    .push_back(entry(it, items.stamp(i), self.width)),
            }
        }
        old.into_values().for_each(|(_, e)| self.memory.gone(&e));
        self.resum(from);
        // The places of the items from `from` changed: the ranges that reach them join.
        let place = self.place(from);
        let start = self
            .guesses
            .iter()
            .filter(|g| g.end > place)
            .map(|g| g.start)
            .min()
            .unwrap_or(place)
            .min(place);
        self.guesses.retain(|g| g.end <= place);
        if from < self.entries.len() {
            self.guesses.push(start..self.place(self.entries.len()));
        }
    }

    /// The items that wait get their counts, the last first, until `budget` bytes of them are
    /// counted; the sums follow. The end of the thread, where the view starts, is sure first, and
    /// a cycle counts a bounded part of a long thread.
    fn count_some(&mut self, budget: usize, items: &Items) {
        let mut left = budget as isize;
        while left > 0
            && let Some(g) = self.guesses.pop()
        {
            let index = |place: isize| {
                (place + self.fronts as isize).clamp(0, self.entries.len() as isize) as usize
            };
            let (low, high) = (index(g.start), index(g.end));
            let mut i = high;
            while i > low && left > 0 {
                i -= 1;
                let e = &self.entries[i];
                left -= if e.sure {
                    STEP_BYTES
                } else {
                    e.size.max(STEP_BYTES)
                } as isize;
                self.work.visited += 1;
                self.count(i, items);
            }
            self.reconcile(i..high);
            if i > low {
                self.guesses.push(g.start..self.place(i));
            }
        }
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
        self.work.miscounted += usize::from(e.counted && rows.rows.len() != e.count);
        (e.count, e.sure, e.rows) = (rows.rows.len(), true, Some(rows));
        self.made(i);
    }

    /// The items with a row in `rows` are laid, and the sums follow their counts: the rows below
    /// an item whose count was a guess move, the rows above it stay. True when a row moved; the
    /// caller keeps its rows with `place_of` before and `row_of` after.
    pub(in crate::core::agent::conversation::transcript) fn settle(
        &mut self,
        rows: Range<usize>,
        items: &Items,
    ) -> bool {
        let window = self.items_in(rows);
        window.clone().for_each(|i| self.lay(i, items));
        let moved = self.reconcile(window);
        self.trim();
        moved
    }
}
