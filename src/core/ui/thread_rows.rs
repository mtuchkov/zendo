//! The rows of the items of a chat thread in the cache of the view (VIEW-4, VIEW-6, BUDGET-1): for
//! each thread of each app at each width, the styled rows of each item under the stamp of its last
//! change, and the sums of the rows before each item. A draw renders only the items that changed
//! since the stamp that it saw, which the log of the changes of the items names, and the sums from
//! the first of them. The cache keeps the threads of the last draw and, of the others, a limit of
//! items, the ones used longest ago out first; the rows of the items have their own limit
//! (`shown_held`), and an item whose rows went keeps their count: a width or a thread that comes
//! back renders only the items of its window. The count of the rows of an item is a guess until a
//! draw counts it: each draw counts a budget of bytes, from the end of the thread to its start,
//! and a window counts its own items, so that no draw pays for the whole thread (BUDGET-1).
use super::*;
use crate::core::app::{At, Laid, Part, Shown};
use crate::core::shared::Items;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

/// The bytes of the items that one draw counts: about a millisecond.
pub(crate) const COUNT_BYTES: usize = 16 * 1024;
/// What a step over an item that is counted costs of that budget: a draw walks a bounded number of
/// items.
const STEP_BYTES: usize = 64;
/// The new items of a draw from which it counts no item of the budget: the first draw of a long
/// thread, a new width, a batch of a replay.
const MANY_ITEMS: usize = 64;

/// The items of the other threads and widths that the cache keeps beyond the thread of the last
/// draw: their counts of rows, and a copy of each item to render it again (DOC-26 style).
pub(crate) const SPARE_ITEMS: usize = 16_384;

/// What the rows of a thread are made for: the identity of the app, the key of the thread, the
/// width, the theme, and the time of a draw.
pub(crate) struct Of<'a> {
    pub app: u64,
    pub thread: &'a str,
    pub width: usize,
    pub theme: &'a Theme,
    pub now: At,
    /// The model holds the sums of these rows since its last fit (VIEW-1): the draw changes none
    /// of them. It counts no item, and the time of a step that runs shows only in the same rows.
    pub quiet: bool,
}

/// The stamp of the rows of an item, with the time of a run of tools that runs, which they show
/// besides the item.
struct Slot {
    stamp: u64,
    shows: Shows,
}

/// The time of a run of tools that runs; none for the other items.
type Shows = Option<String>;

fn shows(it: &Item, of: &Of) -> Shows {
    let Item::Tools { started, took: None, .. } = it else { return None };
    Some(super::steps::shown_time(of.now.since(*started)))
}

/// The rows of the items of one thread of one app at one width.
#[derive(Default)]
struct Kept {
    /// The number of the list of items and the theme of the rows.
    list: u64,
    theme: u64,
    slots: VecDeque<Slot>,
    /// The rows of the items and the sums of the rows before each, shared with the views that
    /// show them; frozen rows have a copy of their own (`Shown::frozen`).
    laid: Rc<RefCell<Laid>>,
    /// The items from this one have counts that are no guesses.
    sure: usize,
    /// The stamp of the last change of the items that the slots show.
    seen: u64,
    /// The items that went before the first item, that the slots show.
    fronts: usize,
    /// The items whose rows show a time that runs.
    clocked: Vec<usize>,
    /// The draw that used the rows last.
    used: u64,
}

impl Kept {
    /// The rows of `items` as they are now: the items that changed since the last draw, or whose
    /// time changed, render again; the others keep their rows. Another list or theme renders all
    /// items.
    fn follow(&mut self, items: &Items, of: &Of, theme: u64, make: &mut impl FnMut(&Rc<Item>, bool) -> Part) {
        if (self.list, self.theme) != (items.number(), theme) {
            let laid = Rc::new(RefCell::new(Laid::after_fronts(items.fronts())));
            *self = Kept { list: items.number(), theme, fronts: items.fronts(), laid, ..Kept::default() };
        }
        self.render_fronts(items, of, make);
        let late = |kept: &Kept, i: usize| items.get(i).is_none_or(|it| shows(it, of) != kept.slots[i].shows);
        let clocks: Vec<usize> = self.clocked.iter().copied().filter(|&i| late(self, i)).collect();
        if of.quiet {
            return clocks.into_iter().for_each(|i| self.show_time(i, items, of, make));
        }
        let from = [items.changed_since(self.seen), clocks.into_iter().min()].into_iter().flatten().min();
        if let Some(from) = from.map(|f| f.min(self.slots.len())) {
            self.render_from(from, items, of, make);
        }
        self.seen = items.last_change();
    }

    /// The step `i` shows its time of now, when that takes the rows that it has: the sums stay.
    fn show_time(&mut self, i: usize, items: &Items, of: &Of, make: &mut impl FnMut(&Rc<Item>, bool) -> Part) {
        let Some(it) = items.shared(i).filter(|_| items.stamp(i) == self.slots[i].stamp) else { return };
        let part = make(&it, true);
        if part.count() == self.laid.borrow().count_at(i) {
            self.laid.borrow_mut().set(i, Rc::new(part));
            self.slots[i].shows = shows(&it, of);
        }
    }

    /// The items before the sure ones get their counts, the last first, until `budget` bytes of
    /// them are counted; the sums follow. The end of the thread, where the view starts, is sure
    /// first, and a draw counts a bounded part of a long thread.
    fn count_some(&mut self, budget: usize) {
        let mut laid = self.laid.borrow_mut();
        let (from, mut left) = (self.sure.min(laid.len()), budget as isize);
        let mut i = from;
        while i > 0 && left > 0 {
            i -= 1;
            let part = laid.part(i);
            left -= if part.sure() { STEP_BYTES } else { part.size().max(STEP_BYTES) } as isize;
            part.settle();
        }
        laid.reconcile(i..from);
        self.sure = i;
    }

    /// The items that went before the first item since the last draw render and go before the
    /// slots: the others keep their rows and their sums (BUDGET-1).
    fn render_fronts(&mut self, items: &Items, of: &Of, make: &mut impl FnMut(&Rc<Item>, bool) -> Part) {
        let new = items.fronts().saturating_sub(self.fronts);
        if new == 0 {
            return;
        }
        SLOTS_VISITED.with(|c| add(c, new));
        let mut laid = self.laid.borrow_mut();
        for (i, it) in (0..new).rev().filter_map(|i| Some((i, items.shared(i)?))) {
            ITEMS_MADE.with(|c| add(c, 1));
            let part = make(&it, true);
            laid.push_front(Rc::new(part));
            self.slots.push_front(Slot { stamp: items.stamp(i), shows: shows(&it, of) });
        }
        self.sure += new;
        self.clocked.iter_mut().for_each(|i| *i += new);
        self.clocked.extend((0..new).filter(|&i| self.slots[i].shows.is_some()));
        self.fronts = items.fronts();
    }

    /// The slots from the item `from`: a slot of the same stamp that shows the same keeps its
    /// rows, the others are new: the last item renders at once, the others get a guess of their
    /// rows until `count_some` or a window counts them (`make` is told); the sums follow.
    fn render_from(&mut self, from: usize, items: &Items, of: &Of, make: &mut impl FnMut(&Rc<Item>, bool) -> Part) {
        SLOTS_VISITED.with(|c| add(c, items.len().saturating_sub(from)));
        let mut laid = self.laid.borrow_mut();
        let mut old: HashMap<u64, (Slot, Rc<Part>)> = self.slots.drain(from..).zip(laid.drain(from)).map(|(s, p)| (s.stamp, (s, p))).collect();
        for (i, it) in items.iter_from(from).enumerate().map(|(k, it)| (from + k, it)) {
            let (stamp, shown) = (items.stamp(i), shows(it, of));
            let (slot, part) = old.remove(&stamp).filter(|(s, _)| s.shows == shown).unwrap_or_else(|| {
                ITEMS_MADE.with(|c| add(c, 1));
                let part = items.shared(i).map(|it| make(&it, i + 1 == items.len()));
                (Slot { stamp, shows: shown }, Rc::new(part.unwrap_or_else(|| Part::later(0, Default::default))))
            });
            if !part.sure() {
                self.sure = i + 1;
            }
            self.slots.push_back(slot);
            laid.push(part);
        }
        laid.resum(from);
        self.clocked.retain(|&i| i < from);
        self.clocked.extend((from..self.slots.len()).filter(|&i| self.slots[i].shows.is_some()));
    }
}

/// The rows of the items of a thread, from the cache.
pub(crate) struct ThreadRows<'a> {
    kept: &'a Kept,
}

impl ThreadRows<'_> {
    /// The rows of all items, each with the empty row after it, and the rows `after` them: the
    /// items are shared, not copied.
    pub(crate) fn shown(&self, after: Vec<Line<'static>>) -> Shown {
        Shown::new(self.kept.laid.clone(), after)
    }
}

/// The rows of the threads of the apps of this thread of the process.
struct Store {
    threads: HashMap<(u64, String, usize), Kept>,
    draws: u64,
    spare: usize,
    /// The bytes of the items that one draw counts.
    count: usize,
}

thread_local! {
    static STORE: RefCell<Store> = RefCell::new(Store { threads: HashMap::new(), draws: 0, spare: SPARE_ITEMS, count: COUNT_BYTES });
    /// The items of the threads whose rows the view rendered on this thread.
    static ITEMS_MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The slots of items that the cache visited to find the changed ones.
    static SLOTS_VISITED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn add(counter: &std::cell::Cell<usize>, n: usize) {
    counter.set(counter.get() + n);
}

/// The rows of the items `items` of the thread of `of`, for `read`: `make` renders an item that
/// changed, and is told whether it is the last item. `make` shall not ask the rows of a thread
/// itself.
pub(crate) fn with_rows<R>(of: &Of, items: &Items, mut make: impl FnMut(&Rc<Item>, bool) -> Part, read: impl FnOnce(ThreadRows) -> R) -> R {
    crate::core::app::shown_held::next_draw();
    let theme = stamp(of.theme);
    STORE.with_borrow_mut(|store| {
        store.draws += 1;
        let (draws, spare, count) = (store.draws, store.spare, store.count);
        let key = (of.app, of.thread.to_string(), of.width);
        let kept = store.threads.entry(key.clone()).or_default();
        let made = ITEMS_MADE.get();
        kept.follow(items, of, theme, &mut make);
        // A draw that got many new items paid for them: it counts none besides.
        kept.count_some(if of.quiet || ITEMS_MADE.get() - made > MANY_ITEMS { 0 } else { count });
        kept.used = draws;
        trim(&mut store.threads, draws, spare);
        crate::core::app::shown_held::trim();
        let kept = &store.threads[&key];
        read(ThreadRows { kept })
    })
}

/// The threads that the last draw did not use go, the ones used longest ago first, until their
/// items are within `spare`; over it, down to half of it, so that the next draws do not sort again.
fn trim(threads: &mut HashMap<(u64, String, usize), Kept>, now: u64, spare: usize) {
    let rows = |threads: &HashMap<_, Kept>| threads.values().filter(|k| k.used != now).map(|k| k.slots.len()).sum::<usize>();
    let mut over = rows(threads);
    if over <= spare {
        return;
    }
    let mut old: Vec<(u64, (u64, String, usize))> = threads.iter().filter(|(_, k)| k.used != now).map(|(key, k)| (k.used, key.clone())).collect();
    old.sort_unstable();
    for (_, key) in old {
        if over <= spare / 2 {
            break;
        }
        over -= threads.remove(&key).map_or(0, |k| k.slots.len());
    }
}

/// The items of the threads whose rows the view rendered: a test counts the work of an event of
/// the agent and of a draw (BUDGET-1).
pub fn items_made() -> usize {
    ITEMS_MADE.get()
}

/// The slots of items that the cache visited to find the changes: a draw with no change visits
/// none (BUDGET-1).
#[cfg(test)]
pub(super) fn slots_visited() -> usize {
    SLOTS_VISITED.get()
}

/// The bytes of the items that one draw counts, for a test.
#[cfg(test)]
pub(super) fn set_count_bytes(bytes: usize) {
    STORE.with_borrow_mut(|store| store.count = bytes);
}

/// The limit of the items of the other threads, for a test.
#[cfg(test)]
pub(super) fn set_spare_items(items: usize) {
    STORE.with_borrow_mut(|store| store.spare = items);
}

/// The items that the cache keeps, and of them the items of the threads that the last draw did
/// not use, for a test.
#[cfg(test)]
pub(super) fn kept_items() -> (usize, usize) {
    STORE.with_borrow(|store| {
        let all = store.threads.values().map(|k| k.slots.len()).sum();
        (all, store.threads.values().filter(|k| k.used != store.draws).map(|k| k.slots.len()).sum())
    })
}
