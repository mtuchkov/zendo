//! A frozen copy of the laid rows of a thread (PANES-51, PANES-57, MODEL-7): while the transcript
//! has the keys, its rows do not move under the cursor, and the items that come meanwhile wait
//! below them. The copy has the items as they were and the sums of their rows, and lays the items
//! of its window from them.
use super::Thread;
use super::laid::Laid;
use crate::core::shared::Items;
use std::ops::Range;

/// A message of a frozen copy.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A fit of the view starts: the rows that the cycles before the last one laid may go, within
    /// the limit of memory of the thread (MODEL-7, review W53X-1).
    Cycle,
    /// The items with a row in the range are laid, and the sums follow their counts (VIEW-4).
    Settle(Range<usize>),
}

/// The laid rows of a thread, and its items, at the moment of the freeze.
#[derive(Clone, Debug, Default)]
pub struct Frozen {
    laid: Laid,
    items: Items,
}

impl Frozen {
    /// The rows of `thread` as they are now. The items are shared, not copied.
    pub fn of(thread: &Thread) -> Frozen {
        Frozen {
            laid: thread.laid().clone(),
            items: thread.items.clone(),
        }
    }

    /// The items `items` laid at the width `w` by one cycle that counts `budget` bytes: the rows
    /// of a thread for the tests of their readers.
    #[cfg(test)]
    pub(in crate::core) fn laid_by(items: Items, w: usize, budget: usize) -> Frozen {
        Frozen {
            laid: Laid::cycled(&items, w, budget),
            items,
        }
    }

    pub fn laid(&self) -> &Laid {
        &self.laid
    }

    pub fn items(&self) -> &Items {
        &self.items
    }

    /// The copy after `msg`: true when a row moved.
    pub fn update(&mut self, msg: Msg) -> bool {
        match msg {
            Msg::Cycle => {
                self.laid.next_cycle();
                false
            }
            Msg::Settle(rows) => self.laid.settle(rows, &self.items),
        }
    }
}
