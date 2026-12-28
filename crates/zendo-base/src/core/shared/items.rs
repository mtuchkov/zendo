//! The items of a chat thread, each with a stamp that each change of it raises (VIEW-6, BUDGET-1):
//! the view keeps the rows of an item under its stamp, and a log of the last changes tells it the
//! first item that changed since the stamp that it saw, so a draw finds the changes with no walk of
//! all items. The stamps of one list of items rise with each change; the number of the list tells a
//! new thread of a key from the one before it. An item that goes before the first one keeps the
//! places of the others: the view puts it before its rows and keeps theirs. An index of the items
//! answers the reads of the transcript, so that an event of the agent costs in its item.
use super::Item;
use std::collections::VecDeque;
use std::ops;
use std::rc::Rc;
use std::time::Instant;

#[path = "items_index.rs"]
mod index;
pub use index::told_size;
use index::{Facts, Index};

/// The changes that the log keeps; a stamp older than them gets all items as changed.
pub const CHANGES: usize = 1024;

#[derive(Clone, Debug, Default)]
pub struct Items {
    /// The number of the list among the lists of the threads of the app.
    number: u64,
    /// Each item is shared with the view, which renders it later with no copy of its text.
    list: VecDeque<Rc<Item>>,
    stamps: VecDeque<u64>,
    /// The characters of each item in the conversation for a name.
    sizes: VecDeque<usize>,
    /// The items that went before the first item: the place of the item `i` is `i - fronts`.
    fronts: usize,
    /// The stamp of the last change.
    last: u64,
    /// The last changes, the oldest first: the stamp of each and the place of the first item that
    /// it changed.
    log: VecDeque<(u64, i64)>,
    /// The stamp of the newest change that left the log.
    dropped: u64,
    index: Index,
    /// The items that the changes of the list moved: an item that goes between two others moves
    /// the items after it (BUDGET-1). A walk through `iter` or `iter_from` counts nothing: a count
    /// of a walk through `&` needs a cell.
    walked: usize,
}

/// What the conversation from its first item tells the names (NAMES-1): a question of the user, a
/// complete message of the agent, and its size in characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Told {
    pub asked: bool,
    pub complete: bool,
    pub size: usize,
}

impl Told {
    /// The size of the conversation to name, when it has a question of the user and a complete
    /// agent message: one that a later item follows, or any one after the turn (NAMES-1).
    pub fn size_to_name(self) -> Option<usize> {
        (self.asked && self.complete).then_some(self.size)
    }
}

impl Items {
    /// An empty list with the number `number`.
    pub fn new(number: u64) -> Self {
        Items {
            number,
            ..Items::default()
        }
    }

    /// The number of the list: a new thread of a key gets a new number.
    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn get(&self, i: usize) -> Option<&Item> {
        self.list.get(i).map(|it| &**it)
    }

    /// The item `i`, shared: no copy of it.
    pub fn shared(&self, i: usize) -> Option<Rc<Item>> {
        self.list.get(i).cloned()
    }

    pub fn last(&self) -> Option<&Item> {
        self.list.back().map(|it| &**it)
    }

    /// The items, the first first: a walk of all items.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Item> + ExactSizeIterator {
        self.list.iter().map(|it| &**it)
    }

    /// The items from the item `from`.
    pub fn iter_from(&self, from: usize) -> impl Iterator<Item = &Item> {
        self.list.range(from.min(self.list.len())..).map(|it| &**it)
    }

    /// The items that the changes of the list moved since it began: a test counts the moves of an
    /// event of the agent with it. It does not see a walk through `iter` or `iter_from`.
    pub fn walked(&self) -> usize {
        self.walked
    }

    /// A copy of the items, for a test.
    pub fn to_vec(&self) -> Vec<Item> {
        self.iter().cloned().collect()
    }

    /// The items that went before the first item since the list began.
    pub fn fronts(&self) -> usize {
        self.fronts
    }

    fn place(&self, i: usize) -> i64 {
        i as i64 - self.fronts as i64
    }

    fn at(&self, place: i64) -> usize {
        (place + self.fronts as i64).max(0) as usize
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
        self.log.push_back((stamp, self.place(i)));
        stamp
    }

    pub fn push(&mut self, it: Item) {
        self.push_shared(Rc::new(it));
    }

    /// `it` goes after the last item with no copy of it: a fork refers to the items of its thread
    /// that ended (FORK-24). A change of a shared item changes only a copy of it in this list.
    pub fn push_shared(&mut self, it: Rc<Item>) {
        let i = self.list.len();
        let stamp = self.changed(i);
        let facts = Facts::of(&it, None);
        self.index.set(self.place(i), &facts, true);
        self.list.push_back(it);
        self.stamps.push_back(stamp);
        self.sizes.push_back(facts.size);
    }

    /// `it` goes before the item `i`: the items from `i` move one place. Before the first item, it
    /// takes the place before it, and the others keep their places and stamps; a conversation that
    /// starts at the first item then starts at it.
    pub fn insert(&mut self, i: usize, it: Item) {
        if i >= self.list.len() {
            return self.push(it);
        }
        let facts = Facts::of(&it, None);
        if i == 0 {
            self.fronts += 1;
            self.last += 1;
            self.index.fronted(self.place(0));
            self.index.set(self.place(0), &facts, true);
            self.list.push_front(Rc::new(it));
            self.stamps.push_front(self.last);
            return self.sizes.push_front(facts.size);
        }
        let (place, stamp) = (self.place(i), self.changed(i));
        self.walked += self.list.len() - i;
        for k in (i..self.list.len()).rev() {
            self.index.moved(
                self.place(k),
                &Facts::of(&self.list[k], Some(self.sizes[k])),
            );
        }
        self.index.inserted(place);
        self.index.set(place, &facts, true);
        self.list.insert(i, Rc::new(it));
        self.stamps.insert(i, stamp);
        self.sizes.insert(i, facts.size);
    }

    /// `change` of the item `i` when `is` holds for it: then its stamp rises.
    pub fn change<R>(
        &mut self,
        i: usize,
        is: impl FnOnce(&Item) -> bool,
        change: impl FnOnce(&mut Item) -> R,
    ) -> Option<R> {
        self.change_sized(i, is, change, |_, it| told_size(it))
    }

    /// `change` of the item `i` when `is` holds for it; `size` tells the new size of the item from
    /// its old size.
    fn change_sized<R>(
        &mut self,
        i: usize,
        is: impl FnOnce(&Item) -> bool,
        change: impl FnOnce(&mut Item) -> R,
        size: impl FnOnce(usize, &Item) -> usize,
    ) -> Option<R> {
        if !self.get(i).is_some_and(is) {
            return None;
        }
        let place = self.place(i);
        self.stamps[i] = self.changed(i);
        self.index
            .set(place, &Facts::of(&self.list[i], Some(self.sizes[i])), false);
        let out = change(Rc::make_mut(&mut self.list[i]));
        let facts = Facts::of(&self.list[i], Some(size(self.sizes[i], &self.list[i])));
        self.index.set(place, &facts, true);
        self.sizes[i] = facts.size;
        Some(out)
    }

    /// `change` of the last item when `is` holds for it.
    pub fn change_last<R>(
        &mut self,
        is: impl FnOnce(&Item) -> bool,
        change: impl FnOnce(&mut Item) -> R,
    ) -> Option<R> {
        let last = self.list.len().checked_sub(1)?;
        self.change(last, is, change)
    }

    /// `text` goes at the end of the message of the user or of the agent `i`, when `is` holds for
    /// it: the cost of the text, not of the message. True when it went.
    pub fn append(&mut self, i: usize, is: impl FnOnce(&Item) -> bool, text: &str) -> bool {
        let message = |it: &Item| matches!(it, Item::User(_) | Item::Agent(_)) && is(it);
        let add = |it: &mut Item| {
            if let Item::User(s) | Item::Agent(s) = it {
                s.push_str(text)
            }
        };
        self.change_sized(i, message, add, |size, _| size + text.chars().count())
            .is_some()
    }

    /// The stamp of the item `i`: the stamp of its last change.
    pub fn stamp(&self, i: usize) -> u64 {
        self.stamps.get(i).copied().unwrap_or(0)
    }

    /// The stamps of the items, for a test.
    pub fn stamps(&self) -> Vec<u64> {
        self.stamps.iter().copied().collect()
    }

    /// The stamp of the last change; 0 before the first one.
    pub fn last_change(&self) -> u64 {
        self.last
    }

    /// The first item that the changes after the stamp `seen` changed; none when no change came
    /// after it. A stamp older than the log gets all items as changed. An item that went before the
    /// first one is no change here: `fronts` tells it.
    pub fn changed_since(&self, seen: u64) -> Option<usize> {
        if seen < self.dropped {
            return Some(0);
        }
        let from = self.log.partition_point(|(stamp, _)| *stamp <= seen);
        self.log
            .range(from..)
            .map(|(_, place)| *place)
            .min()
            .map(|place| self.at(place))
    }
}

/// What the transcript asks of its items: answers of the index, with no walk.
impl Items {
    /// The last item with the tool call `id`.
    pub fn tool(&self, id: &str) -> Option<usize> {
        self.index.tool(id).map(|p| self.at(p))
    }

    /// The runs of tools that run: they have no time yet.
    pub fn open_tools(&self) -> Vec<usize> {
        self.index.open().map(|p| self.at(p)).collect()
    }

    /// The last run of tools of the turn with a step that has not ended: after the last question
    /// of the user (ACT-1).
    pub fn running_run(&self) -> Option<usize> {
        self.index
            .stepping()
            .filter(|p| self.index.user().is_none_or(|u| u < *p))
            .map(|p| self.at(p))
    }

    /// The last question of the agent, answered or not (ACT-4).
    pub fn last_question(&self) -> Option<usize> {
        self.index.question().map(|p| self.at(p))
    }

    /// The last question of the user.
    pub fn last_user(&self) -> Option<usize> {
        self.index.user().map(|p| self.at(p))
    }

    /// The start of the newest step that runs commands and started at `at` or before; `running`:
    /// only of the steps that have not ended (BG-1).
    pub fn command_before(&self, at: Instant, running: bool) -> Option<Instant> {
        self.index.command_before(at, running)
    }

    /// The first item of the conversation of the Claude session now (NAMES-4).
    pub fn name_from(&self) -> usize {
        self.index.marked().map_or(0, |m| self.at(m))
    }

    /// A new conversation starts after the last item (NAMES-4).
    pub fn new_conversation(&mut self) {
        self.index.mark(self.place(self.list.len()));
    }

    /// The conversation from its first item; `busy`: its last message may still stream (NAMES-1).
    pub fn told(&self, busy: bool) -> Told {
        let from = self.index.marked().unwrap_or(i64::MIN);
        let last = self.place(self.list.len()) - 1;
        let complete = self.index.agents(from, 2).any(|p| !busy || p != last);
        Told {
            asked: self.index.asked(from),
            complete,
            size: self.index.size(),
        }
    }
}

impl ops::Index<usize> for Items {
    type Output = Item;

    fn index(&self, i: usize) -> &Item {
        &self.list[i]
    }
}

impl FromIterator<Item> for Items {
    fn from_iter<I: IntoIterator<Item = Item>>(items: I) -> Self {
        let mut list = Items::default();
        items.into_iter().for_each(|it| list.push(it));
        list
    }
}

#[cfg(test)]
#[path = "items_tests.rs"]
mod tests;
