//! The facts of the view of the chat pane, which its parent gives out (COMP-11): the keys, the
//! cursor and the selection of the transcript, the text and the shell block under its cursor, and
//! the time of the scroll to the end, in the rows of the last fit of the thread in `threads`.
use super::{ChatView, Threads};
use crate::core::shared::{Item, StepOutput, ToolUse};
use std::time::Instant;

/// The file of a step, its line and the output that it kept (INTER-9, INTER-15).
pub type StepFile = (String, Option<u32>, Option<StepOutput>);

/// The step `j` of the item `item` of the thread `key` in `threads`.
pub fn step<'a>(threads: &'a Threads, key: &str, (item, j): (usize, usize)) -> Option<&'a ToolUse> {
    match threads.get(key)?.items.get(item)? {
        Item::Tools { uses, .. } => uses.get(j),
        _ => None,
    }
}

impl ChatView {
    /// The transcript has the keys (PANES-46).
    pub fn on(&self) -> bool {
        self.transcript.on()
    }

    /// The row and the char of the cursor of the transcript (PANES-46).
    pub fn cursor_at(&self) -> (usize, usize) {
        self.transcript.cursor()
    }

    /// A drag or a shift key selects in the transcript now (PANES-50).
    pub fn selecting(&self) -> bool {
        self.transcript.selecting()
    }

    /// The selection of the transcript holds text: its ends differ (PANES-50).
    pub fn selects(&self) -> bool {
        self.transcript
            .selection()
            .is_some_and(|(from, to)| from != to)
    }

    /// The selected text of the transcript, or the message under its cursor (PANES-50).
    pub fn text(&self, threads: &Threads) -> String {
        self.transcript.text(&self.rows(threads))
    }

    /// The shell block under the cursor of the transcript (TERM-11).
    pub fn block(&self, threads: &Threads) -> Option<String> {
        self.transcript.block(&self.rows(threads))
    }

    /// A shell block is under the cursor in the rows that the view draws (TERM-11, VIEW-1).
    pub fn shows_block(&self, threads: &Threads) -> bool {
        self.transcript.block(&self.rows(threads).drawn()).is_some()
    }

    /// The time of the next row of the scroll to the end at `now` (PANES-65).
    pub fn follow_time(&self, threads: &Threads, now: Instant) -> Option<Instant> {
        self.follow_at(&self.rows(threads), now)
    }

    /// The item and the step at the row of the cursor; no step for the line of a run (INTER-2).
    pub fn step_at_cursor(&self, threads: &Threads) -> Option<(usize, Option<usize>)> {
        let row = self.transcript.cursor().0;
        self.transcript.step_at(row, &self.rows(threads))
    }

    /// The file of the step of the thread `key` under the cursor, its line and the output that it
    /// kept, when the cursor is on the file in its row (INTER-9, INTER-15).
    pub fn step_file_at(&self, threads: &Threads, key: &str) -> Option<StepFile> {
        let (row, col) = self.transcript.cursor();
        let rows = self.rows(threads);
        let (item, Some(j)) = self.transcript.step_at(row, &rows)? else {
            return None;
        };
        let u = step(threads, key, (item, j))?;
        let place = u.info.place.clone().filter(|p| !p.is_empty())?;
        let text = rows.text(row)?;
        let start = text[..text.find(&place)?].chars().count();
        let title = if u.title.is_empty() {
            place.clone()
        } else {
            u.title.clone()
        };
        let output = || {
            (!u.info.output.is_empty()).then(|| StepOutput {
                title,
                lines: u.info.output.clone(),
            })
        };
        (start..start + place.chars().count())
            .contains(&col)
            .then(|| (place, u.info.line, output()))
    }
}
