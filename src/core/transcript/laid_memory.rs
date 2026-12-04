//! The limit of the rows that the items of a thread hold (MODEL-7, VIEW-6, BUDGET-1, in the style
//! of DOC-26): the rows that the last cycles used stay, also when they are over the limit, and of
//! the others a limit of rows, the ones used longest ago out first. An item whose rows go keeps
//! their count, so the sums stay, and `update` lays it again when a window needs it. The rows over
//! the limit go in parts, a bounded number of rows a trim, so that no message pays for all of them.
use super::{Entry, Laid};
use std::collections::VecDeque;

/// The rows that the items of a thread keep beyond the rows of the last cycles: a few hundred
/// screens, as the store of the blocks of a document keeps (DOC-26).
pub const SPARE_ROWS: usize = 16_384;

/// The rows that one trim drops: a part of a millisecond. A trim drops more only to keep the bound
/// of memory: the rows over twice the limit go at once.
pub const DROP_ROWS: usize = 1024;

/// The cycles whose rows stay over the limit: this one and the one before it.
const LAST_CYCLES: u64 = 1;

/// A use of the rows of an item: its place, its stamp, and the cycle of the use. It is current
/// while the item has that stamp and that last use.
#[derive(Clone, Copy, Debug)]
struct Use {
    place: isize,
    stamp: u64,
    used: u64,
}

#[derive(Clone, Debug)]
pub(super) struct Memory {
    /// The rows that the items hold, and the items that hold rows.
    pub held: usize,
    live: usize,
    /// The number of the cycle.
    pub tick: u64,
    pub spare: usize,
    /// The uses of the rows, the oldest first; a later use of an item makes its earlier ones old.
    recent: VecDeque<Use>,
    /// The rows are on their way down to half of the limit.
    dropping: bool,
}

impl Default for Memory {
    fn default() -> Self {
        Memory { held: 0, live: 0, tick: 1, spare: SPARE_ROWS, recent: VecDeque::new(), dropping: false }
    }
}

impl Memory {
    /// The same limit and cycle with no rows: for the rows of another width.
    pub fn emptied(&self) -> Memory {
        Memory { tick: self.tick, spare: self.spare, ..Memory::default() }
    }

    /// The entry `e` left the thread: its rows count no more.
    pub fn gone(&mut self, e: &Entry) {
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
            self.memory.recent.push_back(Use { place, stamp: e.stamp, used: tick });
        }
    }

    /// The item `i` was laid: its rows count.
    pub(super) fn made(&mut self, i: usize) {
        self.work.laid += 1;
        self.memory.held += self.entries[i].count;
        self.memory.live += 1;
        self.touch(i);
    }

    /// The item at `was` is at `i` now: the use of its rows names its new place.
    pub(super) fn moved(&mut self, was: usize, i: usize) {
        let e = &self.entries[i];
        if was != i && e.rows.is_some() {
            self.memory.recent.push_back(Use { place: i as isize - self.fronts as isize, stamp: e.stamp, used: e.used });
        }
    }

    /// Over the limit, the items that the last cycles did not use drop their rows, the ones used
    /// longest ago first, down to half of the limit, so that the next trims have nothing to do.
    /// One trim drops `DROP_ROWS` rows of them, and the next trims the rest (BUDGET-1).
    pub(super) fn trim(&mut self) {
        let Laid { memory: m, entries, fronts, work, .. } = self;
        m.dropping |= m.held > m.spare;
        let most = DROP_ROWS.max(m.held.saturating_sub(2 * m.spare));
        let (mut dropped, mut steps) = (0, 4 * DROP_ROWS);
        while m.dropping && dropped < most && steps > 0 {
            steps -= 1;
            let Some(u) = (m.held > m.spare / 2).then(|| m.recent.pop_front()).flatten() else {
                m.dropping = false;
                break;
            };
            work.visited += 1;
            let at = usize::try_from(u.place + *fronts as isize).ok();
            let Some(e) = at.and_then(|i| entries.get_mut(i)).filter(|e| e.stamp == u.stamp && e.used == u.used && e.rows.is_some()) else { continue };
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
            let current = |u: &Use| usize::try_from(u.place + *fronts as isize).ok().and_then(|i| entries.get(i)).is_some_and(|e| e.stamp == u.stamp && e.used == u.used && e.rows.is_some());
            m.recent.retain(current);
        }
    }
}
