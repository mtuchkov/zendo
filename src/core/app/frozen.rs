//! The rows of the transcript, frozen while it has the keys or a selection (PANES-51, ADR 0026):
//! the cursor and the selection are row numbers, and frozen rows do not move under them. The frozen
//! rows share the rows of the items of the view: a freeze copies no row (VIEW-6).
use super::Transcript;
use crate::core::app::Shown;
use ratatui::text::Line;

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

#[derive(Default)]
pub(super) struct Freeze {
    rows: Option<Shown>,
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
        self.last.as_ref().is_some_and(|(k, w)| k != key || *w != width)
    }

    /// `rows` are the frozen rows.
    pub(super) fn keep(&mut self, rows: Shown) {
        self.rows = Some(rows);
    }

    /// The next rows freeze again: the cursor moves with them (`view`).
    pub(super) fn again(&self) -> bool {
        self.again.is_some()
    }

    /// The rows are frozen.
    pub(super) fn holds(&self) -> bool {
        self.rows.is_some()
    }

    /// What `view` gives for the same input, with no change of the state: the view of the
    /// screen draws these rows (VIEW-1).
    pub(super) fn peek(&self, (key, width): (&str, usize), hold: bool, live: Shown) -> (Shown, usize) {
        let moved = self.last.as_ref().is_some_and(|(k, w)| k != key || *w != width);
        match &self.rows {
            Some(old) if hold && !moved && self.again.is_none() => (old.clone(), live.new_below(old)),
            _ => (live, 0),
        }
    }

    /// The rows to draw of the thread `key` at `width`, and the number of new rows below them.
    /// `hold`: the transcript has the keys or a selection.
    pub(super) fn view(&mut self, (key, width): (&str, usize), hold: bool, live: Shown, tr: &mut Transcript) -> (Shown, usize) {
        // Another thread or a new width: the rows and their numbers are new (PANES-55, PANES-56).
        let moved = self.last.as_ref().is_some_and(|(k, w)| k != key || *w != width);
        self.last = Some((key.to_string(), width));
        let again = self.again.take();
        // The rows freeze again from the thread: the cursor and the selection keep their places,
        // which the sums of the old frozen rows and of the new ones both have.
        let same = !moved && again.is_some() && self.rows.is_some();
        let (rows, new) = match self.rows.take() {
            Some(old) if hold && !moved && again.is_none() => {
                let new = live.new_below(&old);
                (old, new)
            }
            // Frozen rows have sums of their own: the rows that the thread gets do not move them.
            _ if hold => (live.frozen(), 0),
            _ => (live, 0),
        };
        if hold {
            self.rows = Some(rows.clone());
        }
        if same {
            tr.show_same(rows.clone());
        } else {
            tr.show_rows(rows.clone());
        }
        match (moved, again) {
            (true, _) => tr.go_to_end(),
            (false, Some(Refreeze::End)) => tr.go_to_last_text(),
            (false, Some(Refreeze::Step)) => tr.unselect(),
            (false, None) => {}
        }
        (rows, new)
    }
}

#[cfg(test)]
#[path = "frozen_tests.rs"]
mod tests;
