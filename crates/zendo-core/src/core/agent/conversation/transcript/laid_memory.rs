//! The limit of the rows that the items of a thread hold (MODEL-7, VIEW-6, BUDGET-1, in the style
//! of DOC-26): the rows that the last cycles used stay, also when they are over the limit, and of
//! the others a limit of rows, the ones used longest ago out first. An item whose rows go keeps
//! their count, so the sums stay, and a cycle lays it again when its window needs it. Only a cycle
//! lays rows, so the limit holds at each moment for each thread: the rows over the limit go at
//! once, and from the limit down to half of it in parts, a bounded number of rows a trim.
use super::{Entry, Laid};
use std::collections::VecDeque;

/// The rows that the items of a thread keep beyond the rows of the last cycles: a few hundred
/// screens, as the store of the blocks of a document keeps (DOC-26).
pub const SPARE_ROWS: usize = 16_384;

/// The rows that one trim drops below the limit: a part of a millisecond.
pub const DROP_ROWS: usize = 1024;

/// The cycles whose rows stay over the limit: this one and the one before it.
const LAST_CYCLES: u64 = 1;

/// A use of the rows of an item: its place and the cycle of the use. It is current while the item
/// of the place has rows with that last use.
#[derive(Clone, Copy, Debug)]
struct Use {
    place: isize,
    used: u64,
}

#[derive(Clone, Debug)]
pub(super) struct Memory {
    /// The rows that the items hold, and the items that hold rows.
    pub(super) held: usize,
    pub(super) live: usize,
    /// The number of the cycle.
    pub(super) tick: u64,
    pub(super) spare: usize,
    /// The uses of the rows, the oldest first; a later use of an item makes its earlier ones old.
    recent: VecDeque<Use>,
    /// The rows are on their way down to half of the limit.
    dropping: bool,
}

impl Default for Memory {
    fn default() -> Self {
        Memory {
            held: 0,
            live: 0,
            tick: 1,
            spare: SPARE_ROWS,
            recent: VecDeque::new(),
            dropping: false,
        }
    }
}

impl Memory {
    /// The same limit and cycle with no rows: for the rows of another width.
    pub(super) fn emptied(&self) -> Memory {
        Memory {
            tick: self.tick,
            spare: self.spare,
            ..Memory::default()
        }
    }

    /// The entry `e` left the thread, or its item changed: its rows count no more.
    pub(super) fn gone(&mut self, e: &Entry) {
        if let Some(rows) = &e.rows {
            self.held -= rows.rows.len();
            self.live -= 1;
        }
    }
}

impl Laid {
    /// The cycle uses the rows of item `i`.
    pub(super) fn touch(&mut self, i: usize) {
        let (tick, place) = (self.memory.tick, i as isize - self.fronts as isize);
        let e = &mut self.entries[i];
        if e.used != tick {
            e.used = tick;
            self.memory.recent.push_back(Use { place, used: tick });
        }
    }

    /// The item `i` was laid: its rows count.
    pub(super) fn made(&mut self, i: usize) {
        self.work.laid += 1;
        self.work.bytes += self.entries[i].size;
        self.memory.held += self.entries[i].count;
        self.memory.live += 1;
    }

    /// The item at `was` is at `i` now: the use of its rows names its new place, among the uses
    /// of its cycle.
    pub(super) fn moved(&mut self, was: usize, i: usize) {
        let e = &self.entries[i];
        if was != i && e.rows.is_some() {
            let (place, used) = (i as isize - self.fronts as isize, e.used);
            let at = self.memory.recent.partition_point(|u| u.used <= used);
            self.memory.recent.insert(at, Use { place, used });
        }
    }

    /// The thread does not show: its items drop their rows and keep their counts, so that the
    /// threads hold the rows of the one that shows (review W53X-6); its window is laid again when
    /// it shows.
    pub(in crate::core::agent::conversation::transcript) fn hide(&mut self) {
        if self.memory.held == 0 {
            return;
        }
        self.entries.iter_mut().for_each(|e| e.rows = None);
        self.memory = self.memory.emptied();
    }

    /// Over the limit, the items that the last cycles did not use drop their rows, the ones used
    /// longest ago first: down to the limit at once, and then down to half of it, `DROP_ROWS`
    /// rows a trim, so that the next trims have nothing to do (BUDGET-1).
    pub(super) fn trim(&mut self) {
        let Laid {
            memory: m,
            entries,
            fronts,
            work,
            ..
        } = self;
        let entry = |u: &Use| usize::try_from(u.place + *fronts as isize).ok();
        m.dropping |= m.held > m.spare;
        let mut dropped = 0;
        while m.dropping && (m.held > m.spare || dropped < DROP_ROWS) {
            let Some(u) = (m.held > m.spare / 2)
                .then(|| m.recent.pop_front())
                .flatten()
            else {
                m.dropping = false;
                break;
            };
            work.visited += 1;
            let Some(e) = entry(&u)
                .and_then(|i| entries.get_mut(i))
                .filter(|e| e.used == u.used && e.rows.is_some())
            else {
                continue;
            };
            if e.used + LAST_CYCLES >= m.tick {
                // The rows of the last cycles stay, and the uses after this one are no older.
                m.recent.push_front(u);
                m.dropping = false;
                break;
            }
            let n = e.rows.take().map_or(0, |rows| rows.rows.len());
            (m.held, m.live, dropped) = (m.held - n, m.live - 1, dropped + n);
        }
        // The old uses go when they are most of the list: the list stays within the limit.
        if m.recent.len() > 4 * m.live + 64 {
            m.recent.retain(|u| {
                entry(u)
                    .and_then(|i| entries.get(i))
                    .is_some_and(|e| e.used == u.used && e.rows.is_some())
            });
        }
    }
}
