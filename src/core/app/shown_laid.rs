//! The items of a shown transcript with the sums of their rows (VIEW-4, BUDGET-1): the sums find
//! the item of a row by a binary search. The count of an item is a guess until the item is counted
//! or rendered; `reconcile` then corrects the sums from it, and a `RowPlace` keeps a row of an item
//! through the correction, so the screen and the cursor stay on their text.
use super::part::Part;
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

#[derive(Clone)]
pub struct Laid {
    parts: VecDeque<Rc<Part>>,
    /// The sums of the rows before each item, and of all items at the end, from the sum of the
    /// first item: an item that goes before the first one adds a sum below it, and the others stay.
    sums: VecDeque<isize>,
    /// The items that went before the first item.
    fronts: usize,
}

impl Default for Laid {
    fn default() -> Self {
        Laid { parts: VecDeque::new(), sums: VecDeque::from([0]), fronts: 0 }
    }
}

impl FromIterator<Rc<Part>> for Laid {
    fn from_iter<I: IntoIterator<Item = Rc<Part>>>(parts: I) -> Self {
        let mut laid = Laid { parts: parts.into_iter().collect(), ..Laid::default() };
        laid.resum(0);
        laid
    }
}

impl Laid {
    /// No items yet, of a list that had `fronts` items go before its first one: a place means the
    /// same item in each of the sums of the list.
    pub fn after_fronts(fronts: usize) -> Laid {
        Laid { fronts, ..Laid::default() }
    }

    /// The number of items.
    pub fn len(&self) -> usize {
        self.parts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    pub fn part(&self, i: usize) -> &Rc<Part> {
        &self.parts[i]
    }

    pub fn parts(&self) -> impl DoubleEndedIterator<Item = &Rc<Part>> {
        self.parts.iter()
    }

    /// The rows of the items, with the empty row after each.
    pub fn rows(&self) -> usize {
        self.first(self.parts.len())
    }

    /// The first row of item `i`; the row after the items for the number of items.
    pub fn first(&self, i: usize) -> usize {
        (self.sums[i] - self.sums[0]) as usize
    }

    /// The rows that the sums give item `i`, without the empty row after it: the count of the
    /// item once `reconcile` saw it.
    pub fn count_at(&self, i: usize) -> usize {
        (self.sums[i + 1] - self.sums[i] - 1).max(0) as usize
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
        match (rows.start < end).then(|| self.item_of(rows.start)).flatten() {
            Some(first) => first..self.items_while(|s| s < end),
            None => 0..0,
        }
    }

    /// `part` goes before the first item: the sums of the others stay.
    pub fn push_front(&mut self, part: Rc<Part>) {
        self.sums.push_front(self.sums[0] - (part.count() + 1) as isize);
        self.parts.push_front(part);
        self.fronts += 1;
    }

    /// The items from `from` leave; `push` and `resum` put the items of now in their place.
    pub fn drain(&mut self, from: usize) -> Vec<Rc<Part>> {
        self.parts.drain(from.min(self.parts.len())..).collect()
    }

    /// `part` takes the place of item `i`, with the same count of rows.
    pub fn set(&mut self, i: usize, part: Rc<Part>) {
        self.parts[i] = part;
    }

    pub fn push(&mut self, part: Rc<Part>) {
        self.parts.push_back(part);
    }

    /// The sums from item `from` follow the counts of the items.
    pub fn resum(&mut self, from: usize) {
        self.sums.truncate(from + 1);
        let mut at = self.sums[from];
        self.sums.extend(self.parts.range(from..).map(|p| {
            at += (p.count() + 1) as isize;
            at
        }));
    }

    /// The sums follow the counts of the items `items`, which a count or a render changed: the
    /// rows below them move, the rows above them stay. True when a count differed.
    pub fn reconcile(&mut self, items: Range<usize>) -> bool {
        let items = items.start..items.end.min(self.parts.len());
        let (mut shift, mut changed) = (0isize, false);
        for i in items.clone() {
            // The sum before the item holds the shift of the items before it already.
            let have = self.sums[i + 1] - (self.sums[i] - shift);
            let delta = (self.parts[i].count() + 1) as isize - have;
            changed |= delta != 0;
            shift += delta;
            self.sums[i + 1] += shift;
        }
        if shift != 0 {
            self.sums.range_mut(items.end + 1..).for_each(|s| *s += shift);
        }
        changed
    }

    /// The place of row `row`.
    pub fn place_of(&self, row: usize) -> RowPlace {
        let (i, first) = self.item_of(row).map_or((self.parts.len(), self.rows()), |i| (i, self.first(i)));
        RowPlace { item: i as isize - self.fronts as isize, off: row - first }
    }

    /// The row of `place` now; a place of an item that is no more is the row after the items.
    pub fn row_of(&self, place: RowPlace) -> usize {
        let i = (place.item + self.fronts as isize).max(0) as usize;
        if i >= self.parts.len() {
            return self.rows() + place.off;
        }
        self.first(i) + place.off.min(self.count_at(i))
    }

    /// The place of the first row of the last item.
    pub fn last_item(&self) -> Option<RowPlace> {
        self.parts.len().checked_sub(1).map(|i| RowPlace { item: i as isize - self.fronts as isize, off: 0 })
    }
}
