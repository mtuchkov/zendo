//! The rows of the transcript, frozen while it has the keys or a selection (PANES-51, ADR 0026):
//! the cursor and the selection are row numbers, and frozen rows do not move under them. A freeze
//! is a copy of the laid rows of the thread in its model, with its items: the rows of the items
//! are shared, not copied (VIEW-6), and the items that come meanwhile wait below them.
use crate::core::agent::transcript::Thread;
use crate::core::agent::transcript::{Frozen, FrozenMsg};
use crate::core::app::{At, Shown};
use crate::text::ink::Row;
use ratatui::text::Line;
use std::ops::Range;

/// The rows of a window of the transcript as the draw makes them, from its first row, with what
/// each row holds in rows of the transcript.
#[derive(Clone, Default)]
pub struct Rows {
    pub lines: Vec<Line<'static>>,
    /// The shell blocks: their first row, the row after them, their command.
    pub blocks: Vec<(usize, usize, String)>,
    /// The steps: their row, their item, and the step in it.
    pub steps: Vec<(usize, usize, Option<usize>)>,
    /// The chips of the messages of the user: the row, the first column, the width, the text.
    pub chips: Vec<(usize, u16, u16, String)>,
}

/// Why the next draw freezes the rows again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refreeze {
    /// `bottom`: the new rows come in, and the cursor goes to the last row with text (PANES-54).
    End,
    /// `o`: a step opens or closes; the cursor stays, and the selection goes (PANES-56).
    Step,
}

/// The rows after the items of a fit, and the time of the clocks of its runs of tools and of the
/// places of the rows after the items.
#[derive(Clone, Default)]
pub(super) struct Live {
    pub(super) after: Vec<Row>,
    /// The names of the keys in the rows after the items at the fit, for the steps of `update`.
    pub(super) names: Vec<(&'static str, String)>,
    pub(super) at: Option<At>,
}

/// Frozen rows: the copy of the thread, and the rows after its items as they were.
#[derive(Clone)]
pub(super) struct Kept {
    copy: Frozen,
    live: Live,
}

impl Kept {
    /// The rows of `thread`, and the rows `live` after them, as they are now.
    pub(super) fn of(thread: Option<&Thread>, live: &Live) -> Kept {
        Kept {
            copy: thread.map(Frozen::of).unwrap_or_default(),
            live: live.clone(),
        }
    }

    pub(super) fn shown(&self) -> Shown<'_> {
        Shown::new(
            self.copy.laid(),
            self.copy.items(),
            &self.live.after,
            self.live.at,
        )
        .named(&self.live.names)
    }

    /// The items with a row in `rows` are laid: true when a row moved.
    pub(super) fn settle(&mut self, rows: Range<usize>) -> bool {
        self.copy.update(FrozenMsg::Settle(rows))
    }

    /// A fit of the view starts: a cycle of the copy, so that its rows keep the limit of memory.
    pub(super) fn cycle(&mut self) {
        self.copy.update(FrozenMsg::Cycle);
    }
}

#[derive(Default)]
pub(super) struct Freeze {
    pub(super) rows: Option<Kept>,
    /// The thread and the width of the last fit.
    last: Option<(String, usize)>,
    again: Option<Refreeze>,
}

impl Freeze {
    pub(super) fn refreeze(&mut self, why: Refreeze) {
        self.again = Some(why);
    }

    /// The thread and the width of the last fit are not `key` and `width`.
    pub(super) fn moved(&self, key: &str, width: usize) -> bool {
        self.last
            .as_ref()
            .is_some_and(|(k, w)| k != key || *w != width)
    }

    /// The thread of the last fit.
    pub(super) fn key(&self) -> Option<&str> {
        self.last.as_ref().map(|(k, _)| k.as_str())
    }

    /// The next rows freeze again: the cursor moves with them (`view`).
    pub(super) fn again(&self) -> bool {
        self.again.is_some()
    }

    /// The rows are frozen.
    pub(super) fn holds(&self) -> bool {
        self.rows.is_some()
    }

    /// The fit of the thread `key` at `width`: the frozen rows that were, and why they freeze
    /// again. The fit is the last one now.
    pub(super) fn take(&mut self, key: &str, width: usize) -> (Option<Kept>, Option<Refreeze>) {
        self.last = Some((key.to_string(), width));
        (self.rows.take(), self.again.take())
    }

    /// What the view of the fit of `key` at `width` gives with no change of the state: the frozen
    /// rows while `hold`, and the number of the rows of `live` below them; else `live` (VIEW-1).
    pub(super) fn peek<'a>(
        &'a self,
        (key, width): (&str, usize),
        hold: bool,
        live: Shown<'a>,
    ) -> (Shown<'a>, usize) {
        match &self.rows {
            Some(old) if hold && !self.moved(key, width) && self.again.is_none() => {
                (old.shown(), live.new_below(&old.shown()))
            }
            _ => (live, 0),
        }
    }
}

#[cfg(test)]
#[path = "frozen_tests.rs"]
mod tests;
