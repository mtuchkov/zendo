//! The laid rows of a chat thread in its model (MODEL-7, VIEW-4, BUDGET-1): for each item the
//! stamp of its last change, the count of its rows and, while the limit of memory lets it, its
//! rows with no theme; the sums of the rows before each item find the item of a row by a binary
//! search. The count of an item is a guess until `update` counts it or lays it; `reconcile` then
//! corrects the sums from it, and a `RowPlace` keeps a row of an item through the correction. All
//! of it is plain data that only the `update` of the transcript changes.
use super::lay::ItemInks;
use crate::core::shared::Items;
use std::collections::VecDeque;
use std::ops::Range;
use std::rc::Rc;

/// A row as its item and the row in it: it stays when the counts of other items change, and when
/// an item goes before the first one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowPlace {
    /// The place of the item: its number less the items that went before the first one. The
    /// number of items for the rows after them.
    item: isize,
    off: usize,
}

/// One item of the laid thread.
#[derive(Clone, Debug)]
struct Entry {
    /// The stamp of the item when it was laid or guessed.
    stamp: u64,
    /// The rows of the item, without the empty row after it: a guess until the item is sure.
    count: usize,
    sure: bool,
    /// A count with no layout gave `count`: a layout with another count is a defect of the count,
    /// which `Work::miscounted` tells; the count follows the layout.
    counted: bool,
    /// The bytes of the source of the item, roughly: what a count of it costs.
    size: usize,
    /// The cycle that used the rows last.
    used: u64,
    rows: Option<Rc<ItemInks>>,
}

/// The work that `update` did on the laid rows of a thread since it began: a test compares it
/// before and after an event (BUDGET-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// The items that were laid, and the bytes of their source, roughly.
    pub laid: usize,
    pub bytes: usize,
    /// The items that were counted with no layout.
    pub counted: usize,
    /// The items that were visited to find the changed ones, to count, or to drop rows.
    pub visited: usize,
    /// The items whose layout had another count of rows than their count with no layout.
    pub miscounted: usize,
}

/// The laid rows of one thread at one width.
#[derive(Clone, Debug)]
pub struct Laid {
    /// The width of the rows; 0 before the chat pane told its width.
    width: usize,
    entries: VecDeque<Entry>,
    /// The sums of the rows before each item, and of all items at the end, from the sum of the
    /// first item: an item that goes before the first one adds a sum below it, and the others stay.
    sums: VecDeque<isize>,
    /// The items that went before the first item.
    fronts: usize,
    /// The places of the items whose count may be a guess, as ranges, the first first: the
    /// cycles count them, the last first. An item outside them is sure.
    guesses: Vec<Range<isize>>,
    /// The stamp of the last change of the items that the entries show.
    seen: u64,
    /// The number of the list of items that the entries show: the stamps of a new list start
    /// again, so its entries are laid again (`Items::number`).
    list: u64,
    /// The bytes of the items that one cycle counts.
    budget: usize,
    /// The corrections of the sums that moved a row.
    moves: u64,
    memory: memory::Memory,
    work: Work,
}

impl Default for Laid {
    fn default() -> Self {
        Laid {
            width: 0,
            entries: VecDeque::new(),
            sums: VecDeque::from([0]),
            fronts: 0,
            guesses: Vec::new(),
            seen: 0,
            list: 0,
            budget: follow::COUNT_BYTES,
            moves: 0,
            memory: memory::Memory::default(),
            work: Work::default(),
        }
    }
}

impl Laid {
    /// The width of the rows.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The number of items.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The rows of the items, with the empty row after each.
    pub fn rows(&self) -> usize {
        self.first(self.entries.len())
    }

    /// The first row of item `i`; the row after the items for the number of items.
    pub fn first(&self, i: usize) -> usize {
        (self.sums[i] - self.sums[0]) as usize
    }

    /// The rows that the sums give item `i`, without the empty row after it.
    pub fn count_at(&self, i: usize) -> usize {
        (self.sums[i + 1] - self.sums[i] - 1).max(0) as usize
    }

    /// The rows of item `i` while the model holds them: a borrow, so that the limit of the rows
    /// is the limit of memory.
    pub fn rows_of(&self, i: usize) -> Option<&ItemInks> {
        self.entries.get(i).and_then(|e| e.rows.as_deref())
    }

    /// The count of item `i` is not a guess.
    pub fn sure(&self, i: usize) -> bool {
        self.entries.get(i).is_some_and(|e| e.sure)
    }

    /// Items wait for their count: the next cycles count them.
    pub fn counts_left(&self) -> bool {
        !self.guesses.is_empty()
    }

    /// The corrections of the sums that moved a row, since the thread began: a caller that
    /// settles a window sees with it whether its rows moved.
    pub fn moves(&self) -> u64 {
        self.moves
    }

    /// The rows that the items hold.
    pub fn held(&self) -> usize {
        self.memory.held
    }

    pub fn work(&self) -> Work {
        self.work
    }

    /// The items `items` laid at the width `w` by one cycle that counts `budget` bytes: the rows
    /// of a thread for the tests of their readers.
    #[cfg(test)]
    pub(in crate::core) fn cycled(items: &Items, w: usize, budget: usize) -> Laid {
        let mut laid = Laid {
            budget,
            ..Laid::default()
        };
        laid.fit(w, items);
        laid
    }

    /// A new cycle of a copy of the rows, which only settles: the rows of the cycles before the
    /// last one may go (MODEL-7).
    pub(in crate::core::agent::conversation::transcript) fn next_cycle(&mut self) {
        self.memory.tick += 1;
    }

    /// The rows that the items keep beyond the rows of the last cycles, for a test.
    #[cfg(test)]
    pub(in crate::core::agent::conversation::transcript) fn set_spare(&mut self, rows: usize) {
        self.memory.spare = rows;
    }

    /// The bytes of the items that one cycle counts, for a test.
    #[cfg(test)]
    pub(in crate::core::agent::conversation::transcript) fn set_budget(&mut self, bytes: usize) {
        self.budget = bytes;
    }

    /// The items, with the rows after them, whose first row `is` takes: a binary search.
    fn items_while(&self, is: impl Fn(usize) -> bool) -> usize {
        let base = self.sums[0];
        self.sums.partition_point(|&s| is((s - base) as usize))
    }

    /// The item of row `row`; none for a row after the items.
    pub fn item_of(&self, row: usize) -> Option<usize> {
        (row < self.rows()).then(|| self.items_while(|s| s <= row) - 1)
    }

    /// The items with a row in `rows`.
    pub fn items_in(&self, rows: Range<usize>) -> Range<usize> {
        let end = rows.end.min(self.rows());
        match (rows.start < end)
            .then(|| self.item_of(rows.start))
            .flatten()
        {
            Some(first) => first..self.items_while(|s| s < end),
            None => 0..0,
        }
    }

    /// The row after the item of `row`, and a guess of the rows of the items after it by their
    /// texts alone, the same whatever was counted; none when that item is the last one (PANES-65).
    pub fn ahead(&self, row: usize, items: &Items) -> Option<(usize, usize)> {
        let next = self.item_of(row)? + 1;
        let guess = (next..items.len())
            .filter_map(|i| items.get(i))
            .map(|it| follow::guessed(it, self.width))
            .sum();
        (next < items.len()).then(|| (self.first(next), guess))
    }

    /// The place of row `row`.
    pub fn place_of(&self, row: usize) -> RowPlace {
        let (i, first) = self
            .item_of(row)
            .map_or((self.entries.len(), self.rows()), |i| (i, self.first(i)));
        RowPlace {
            item: i as isize - self.fronts as isize,
            off: row - first,
        }
    }

    /// The row of `place` now; a place of an item that is no more is the row after the items.
    pub fn row_of(&self, place: RowPlace) -> usize {
        let i = (place.item + self.fronts as isize).max(0) as usize;
        if i >= self.entries.len() {
            return self.rows() + place.off;
        }
        self.first(i) + place.off.min(self.count_at(i))
    }

    /// The place of the first row of the last item.
    pub fn last_item(&self) -> Option<RowPlace> {
        self.entries.len().checked_sub(1).map(|i| RowPlace {
            item: i as isize - self.fronts as isize,
            off: 0,
        })
    }

    /// The sums from item `from` follow the counts of the items.
    fn resum(&mut self, from: usize) {
        self.sums.truncate(from + 1);
        let mut at = self.sums[from];
        self.sums.extend(self.entries.range(from..).map(|e| {
            at += (e.count + 1) as isize;
            at
        }));
    }

    /// The sums follow the counts of the items `items`, which a count or a layout changed: the
    /// rows below them move, the rows above them stay. True when a count differed.
    fn reconcile(&mut self, items: Range<usize>) -> bool {
        let items = items.start..items.end.min(self.entries.len());
        let (mut shift, mut changed) = (0isize, false);
        for i in items.clone() {
            // The sum before the item holds the shift of the items before it already.
            let have = self.sums[i + 1] - (self.sums[i] - shift);
            let delta = (self.entries[i].count + 1) as isize - have;
            changed |= delta != 0;
            shift += delta;
            self.sums[i + 1] += shift;
        }
        if shift != 0 {
            self.sums
                .range_mut(items.end + 1..)
                .for_each(|s| *s += shift);
        }
        self.moves += u64::from(changed);
        changed
    }
}

#[path = "laid_follow.rs"]
mod follow;
#[path = "laid_memory.rs"]
mod memory;
#[cfg(test)]
pub use follow::COUNT_BYTES;
pub use follow::{around, settles};
#[cfg(test)]
pub use memory::DROP_ROWS;

#[cfg(test)]
#[path = "laid_tests.rs"]
mod tests;
