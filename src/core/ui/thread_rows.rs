//! The rows of the items of a chat thread in the cache of the view (VIEW-4, VIEW-6, BUDGET-1): for
//! each thread of each app at each width, the styled rows of each item under the stamp of its last
//! change, and the sums of the rows before each item. A draw renders only the items that changed
//! since the stamp that it saw, which the log of the changes of the items names, and the sums from
//! the first of them. The cache keeps the threads of the last draw and, of the others, a limit of
//! rows, the ones used longest ago out first.
use super::*;
use crate::core::app::At;
use crate::core::shared::Items;
use std::collections::HashMap;
use std::rc::Rc;

/// The rows of the other threads that the cache keeps beyond the thread of the last draw: a few
/// hundred screens, as the store of the blocks of a document keeps (DOC-26).
pub(crate) const SPARE_ROWS: usize = 16_384;

/// The rows of one item, without the empty row after it; the places in them count from its first
/// row.
#[derive(Default)]
pub(crate) struct ItemRows {
    pub lines: Vec<Line<'static>>,
    pub blocks: Blocks,
    /// The rows of the steps of a run of tools, and the step of each.
    pub steps: Vec<(usize, Option<usize>)>,
    pub chips: MessageChips,
}

/// What the rows of a thread are made for: the identity of the app, the key of the thread, the
/// width, the theme, the details of the steps, and the time of a draw.
pub(crate) struct Of<'a> {
    pub app: u64,
    pub thread: &'a str,
    pub width: usize,
    pub theme: &'a Theme,
    pub details: bool,
    pub now: At,
}

/// The rows of an item, with the time of a run of tools that runs, which they show besides the
/// item.
struct Slot {
    stamp: u64,
    shows: Shows,
    rows: Rc<ItemRows>,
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
    /// The number of the list of items, the theme and the details of the steps of the rows.
    list: u64,
    theme: u64,
    details: bool,
    slots: Vec<Slot>,
    /// The rows before each item, with the empty row after each, and the rows of all items.
    sums: Vec<usize>,
    /// The stamp of the last change of the items that the slots show.
    seen: u64,
    /// The items whose rows show a time that runs.
    clocked: Vec<usize>,
    /// The draw that used the rows last.
    used: u64,
}

impl Kept {
    /// The rows of `items` as they are now: the items that changed since the last draw, or whose
    /// time changed, render again; the others keep their rows. Another list, theme or details of
    /// the steps render all items.
    fn follow(&mut self, items: &Items, of: &Of, theme: u64, make: &mut impl FnMut(&Item) -> ItemRows) {
        if (self.list, self.theme, self.details) != (items.number(), theme, of.details) || self.sums.is_empty() {
            *self = Kept { list: items.number(), theme, details: of.details, sums: vec![0], ..Kept::default() };
        }
        let clocks = self.clocked.iter().copied().filter(|&i| items.get(i).is_none_or(|it| shows(it, of) != self.slots[i].shows));
        let from = [items.changed_since(self.seen), clocks.min()].into_iter().flatten().min();
        if let Some(from) = from.map(|f| f.min(self.slots.len())) {
            self.render_from(from, items, of, make);
        }
        self.seen = items.last_change();
    }

    /// The slots from the item `from`: a slot of the same stamp that shows the same keeps its
    /// rows, the others render; the sums follow.
    fn render_from(&mut self, from: usize, items: &Items, of: &Of, make: &mut impl FnMut(&Item) -> ItemRows) {
        let mut old: HashMap<u64, Slot> = self.slots.drain(from..).map(|s| (s.stamp, s)).collect();
        for (i, it) in items.iter().enumerate().skip(from) {
            let (stamp, shown) = (items.stamp(i), shows(it, of));
            let slot = old.remove(&stamp).filter(|s| s.shows == shown).unwrap_or_else(|| {
                count_item();
                Slot { stamp, shows: shown, rows: Rc::new(make(it)) }
            });
            self.slots.push(slot);
        }
        self.sums.truncate(from + 1);
        let mut at = self.sums[from];
        self.sums.extend(self.slots[from..].iter().map(|s| {
            at += s.rows.lines.len() + 1;
            at
        }));
        self.clocked.retain(|&i| i < from);
        self.clocked.extend((from..self.slots.len()).filter(|&i| self.slots[i].shows.is_some()));
    }

    fn total(&self) -> usize {
        self.sums.last().copied().unwrap_or(0)
    }
}

/// The rows of the items of a thread, from the cache.
pub(crate) struct ThreadRows<'a> {
    slots: &'a [Slot],
    sums: &'a [usize],
}

impl ThreadRows<'_> {
    /// The rows of all items, each with the empty row after it, at the end of `out`: the places
    /// of the items move to their rows; a step names its item.
    pub(crate) fn append_all(&self, out: &mut crate::core::app::Rows) {
        let base = out.lines.len();
        for (i, s) in self.slots.iter().enumerate() {
            let (r, at) = (&s.rows, base + self.sums[i]);
            out.lines.extend(r.lines.iter().cloned());
            out.lines.push(Line::raw(""));
            out.blocks.extend(r.blocks.iter().map(|(a, z, c)| (a + at, z + at, c.clone())));
            out.steps.extend(r.steps.iter().map(|(row, u)| (row + at, i, *u)));
            out.chips.extend(r.chips.iter().map(|(row, x, w, c)| (row + at, *x, *w, c.clone())));
        }
    }

    /// The last `n` rows of the items, each with the empty row after it.
    pub(crate) fn tail(&self, n: usize) -> Vec<Line<'static>> {
        let total = self.sums.last().copied().unwrap_or(0);
        let first = total.saturating_sub(n);
        let from = self.sums.partition_point(|&s| s <= first).saturating_sub(1);
        let rows = self.slots[from..].iter().flat_map(|s| s.rows.lines.iter().cloned().chain([Line::raw("")]));
        rows.skip(first - self.sums[from]).collect()
    }
}

/// The rows of the threads of the apps of this thread of the process.
struct Store {
    threads: HashMap<(u64, String, usize), Kept>,
    draws: u64,
    spare: usize,
}

thread_local! {
    static STORE: std::cell::RefCell<Store> = std::cell::RefCell::new(Store { threads: HashMap::new(), draws: 0, spare: SPARE_ROWS });
    /// The items of the threads whose rows the view rendered on this thread.
    static ITEMS_MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The rows of the items `items` of the thread of `of`, for `read`: `make` renders an item that
/// changed. `make` shall not ask the rows of a thread itself.
pub(crate) fn with_rows<R>(of: &Of, items: &Items, mut make: impl FnMut(&Item) -> ItemRows, read: impl FnOnce(ThreadRows) -> R) -> R {
    let theme = stamp(of.theme);
    STORE.with_borrow_mut(|store| {
        store.draws += 1;
        let (draws, spare) = (store.draws, store.spare);
        let key = (of.app, of.thread.to_string(), of.width);
        let kept = store.threads.entry(key.clone()).or_default();
        kept.follow(items, of, theme, &mut make);
        kept.used = draws;
        trim(&mut store.threads, draws, spare);
        let kept = &store.threads[&key];
        read(ThreadRows { slots: &kept.slots, sums: &kept.sums })
    })
}

/// The threads that the last draw did not use go, the ones used longest ago first, until their
/// rows are within `spare`; over it, down to half of it, so that the next draws do not sort again.
fn trim(threads: &mut HashMap<(u64, String, usize), Kept>, now: u64, spare: usize) {
    let rows = |threads: &HashMap<_, Kept>| threads.values().filter(|k| k.used != now).map(Kept::total).sum::<usize>();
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
        over -= threads.remove(&key).map_or(0, |k| k.total());
    }
}

/// The items of the threads whose rows the view rendered: a test counts the work of an event of
/// the agent and of a draw (BUDGET-1).
pub fn items_made() -> usize {
    ITEMS_MADE.get()
}

fn count_item() {
    ITEMS_MADE.set(ITEMS_MADE.get() + 1);
}

/// The limit of the rows of the other threads, for a test.
#[cfg(test)]
pub(super) fn set_spare_rows(rows: usize) {
    STORE.with_borrow_mut(|store| store.spare = rows);
}

/// The rows that the cache keeps, and of them the rows of the threads that the last draw did not
/// use, for a test.
#[cfg(test)]
pub(super) fn kept_rows() -> (usize, usize) {
    STORE.with_borrow(|store| {
        let all = store.threads.values().map(Kept::total).sum();
        (all, store.threads.values().filter(|k| k.used != store.draws).map(Kept::total).sum())
    })
}
