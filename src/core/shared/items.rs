//! The items of a chat thread, each with a stamp that each change of it raises (VIEW-6, BUDGET-1):
//! the view keeps the rows of an item under its stamp, and a log of the last changes tells it the
//! first item that changed since the stamp that it saw, so a draw finds the changes with no walk of
//! all items. The stamps of one list of items rise with each change; the number of the list tells a
//! new thread of a key from the one before it.
use super::Item;
use std::collections::VecDeque;

/// The changes that the log keeps; a stamp older than them gets all items as changed.
pub(crate) const CHANGES: usize = 1024;

#[derive(Clone, Debug, Default)]
pub struct Items {
    /// The number of the list among the lists of the threads of the app.
    number: u64,
    list: Vec<Item>,
    stamps: Vec<u64>,
    /// The stamp of the last change.
    last: u64,
    /// The last changes, the oldest first: the stamp of each and the first item that it changed.
    log: VecDeque<(u64, usize)>,
    /// The stamp of the newest change that left the log.
    dropped: u64,
}

impl Items {
    /// An empty list with the number `number`.
    pub fn new(number: u64) -> Self {
        Items { number, ..Items::default() }
    }

    /// The number of the list: a new thread of a key gets a new number.
    pub fn number(&self) -> u64 {
        self.number
    }

    /// The stamp of a change of the item `i`, or of the places of the items from it.
    fn changed(&mut self, i: usize) -> u64 {
        self.last += 1;
        let stamp = self.last;
        if self.log.len() >= CHANGES
            && let Some((old, _)) = self.log.pop_front()
        {
            self.dropped = old;
        }
        self.log.push_back((stamp, i));
        stamp
    }

    pub fn push(&mut self, it: Item) {
        let stamp = self.changed(self.list.len());
        self.list.push(it);
        self.stamps.push(stamp);
    }

    /// `it` goes before the item `i`: the items from `i` move one place.
    pub fn insert(&mut self, i: usize, it: Item) {
        let stamp = self.changed(i);
        self.list.insert(i, it);
        self.stamps.insert(i, stamp);
    }

    /// The item `i`, to change: its stamp rises.
    pub fn get_mut(&mut self, i: usize) -> Option<&mut Item> {
        self.get_mut_if(i, |_| true)
    }

    /// The item `i`, to change, when `is` holds for it: then its stamp rises.
    pub fn get_mut_if(&mut self, i: usize, is: impl FnOnce(&Item) -> bool) -> Option<&mut Item> {
        if !self.list.get(i).is_some_and(is) {
            return None;
        }
        self.stamps[i] = self.changed(i);
        self.list.get_mut(i)
    }

    /// Each item for which `is` holds, changed by `change`: its stamp rises.
    pub fn change_each(&mut self, is: impl Fn(&Item) -> bool, mut change: impl FnMut(&mut Item)) {
        let found: Vec<usize> = self.list.iter().enumerate().filter(|(_, it)| is(it)).map(|(i, _)| i).collect();
        for i in found {
            self.get_mut(i).into_iter().for_each(&mut change);
        }
    }

    /// The last item, to change: its stamp rises.
    pub fn last_mut(&mut self) -> Option<&mut Item> {
        self.last_mut_if(|_| true)
    }

    /// The last item, to change, when `is` holds for it: then its stamp rises.
    pub fn last_mut_if(&mut self, is: impl FnOnce(&Item) -> bool) -> Option<&mut Item> {
        let last = self.list.len().checked_sub(1)?;
        self.get_mut_if(last, is)
    }

    /// The stamp of the item `i`: the stamp of its last change.
    pub fn stamp(&self, i: usize) -> u64 {
        self.stamps.get(i).copied().unwrap_or(0)
    }

    pub fn stamps(&self) -> &[u64] {
        &self.stamps
    }

    /// The stamp of the last change; 0 before the first one.
    pub fn last_change(&self) -> u64 {
        self.last
    }

    /// The first item that the changes after the stamp `seen` changed; none when no change came
    /// after it. A stamp older than the log gets all items as changed.
    pub fn changed_since(&self, seen: u64) -> Option<usize> {
        if seen < self.dropped {
            return Some(0);
        }
        let from = self.log.partition_point(|(stamp, _)| *stamp <= seen);
        self.log.range(from..).map(|(_, i)| *i).min()
    }
}

impl std::ops::Deref for Items {
    type Target = [Item];

    fn deref(&self) -> &[Item] {
        &self.list
    }
}

#[cfg(test)]
#[path = "items_tests.rs"]
mod tests;
