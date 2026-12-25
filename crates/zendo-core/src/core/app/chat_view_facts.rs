//! The facts of the view of the chat pane, which its parent gives out (COMP-11): the keys, the
//! cursor and the selection of the transcript, the text and the shell block under its cursor, and
//! the time of the scroll to the end, in the rows of the last fit of the thread in `threads`.
use super::{ChatView, Threads};
use std::time::Instant;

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
}
