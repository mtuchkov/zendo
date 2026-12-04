//! A frozen copy of the laid rows of a thread (PANES-51, PANES-57, MODEL-7): while the transcript
//! has the keys, its rows do not move under the cursor, and the items that come meanwhile wait
//! below them. The copy has the items as they were and the sums of their rows, and lays the items
//! of its window from them.
use super::Thread;
use super::laid::Laid;
use crate::core::shared::Items;
use std::ops::Range;

/// The laid rows of a thread, and its items, at the moment of the freeze.
#[derive(Clone, Debug, Default)]
pub struct Frozen {
    laid: Laid,
    items: Items,
}

impl Frozen {
    /// The rows of `thread` as they are now. The items are shared, not copied.
    pub fn of(thread: &Thread) -> Frozen {
        Frozen { laid: thread.laid().clone(), items: thread.items.clone() }
    }

    /// The items `items` laid at the width `w` by one cycle that counts `budget` bytes: the rows
    /// of a thread for the tests of their readers.
    #[cfg(test)]
    pub(crate) fn laid_by(items: Items, w: usize, budget: usize) -> Frozen {
        Frozen { laid: Laid::cycled(&items, w, budget), items }
    }

    pub fn laid(&self) -> &Laid {
        &self.laid
    }

    pub fn items(&self) -> &Items {
        &self.items
    }

    /// The items with a row in `rows` are laid, and the sums follow their counts. True when a row
    /// moved (VIEW-4).
    pub fn update(&mut self, rows: Range<usize>) -> bool {
        self.laid.settle(rows, &self.items)
    }
}
