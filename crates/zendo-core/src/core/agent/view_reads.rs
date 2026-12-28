//! The facts of the view of the chat pane, which the root and the view read from the group: whether
//! the pane shows, the pinned thread, and the cursor of the transcript (PANES-15, PANES-46). Only a
//! message changes the view (COMP-11).
use super::Agent;
use crate::text::rejoin::Cont;
use std::time::Instant;

impl Agent {
    /// The chat pane is open (PANES-15).
    pub fn chat_shown(&self) -> bool {
        self.conversation.chat_shown()
    }

    /// The thread shown regardless of the note, until the unpin.
    pub fn chat_pinned(&self) -> Option<&str> {
        self.conversation.chat_pinned()
    }

    /// The transcript has the keys (PANES-46).
    pub fn transcript_on(&self) -> bool {
        self.conversation.transcript_on()
    }

    /// The row and the char of the cursor of the transcript (PANES-46).
    pub fn transcript_cursor(&self) -> (usize, usize) {
        self.conversation.transcript_cursor()
    }

    /// The selection of the transcript holds text: its ends differ (PANES-50).
    pub fn transcript_selects(&self) -> bool {
        self.conversation.transcript_selects()
    }

    /// The selected text of the transcript, or the message under its cursor, in the rows of the
    /// last fit: the root sends `settle_selection` first, so that its rows have their counts
    /// (PANES-50).
    pub fn transcript_text(&self) -> String {
        self.conversation.transcript_text()
    }

    /// The number of the rows of the transcript in the last fit (VIEW-4).
    pub fn transcript_rows(&self) -> usize {
        self.conversation.transcript_rows()
    }

    /// The text of the row `row` of the transcript in the last fit (PANES-50).
    pub fn transcript_row(&self, row: usize) -> String {
        self.conversation.transcript_row(row)
    }

    /// How the row `row` of the transcript in the last fit continues the row above it where the
    /// wrap broke a line (PANES-70).
    pub fn transcript_cont(&self, row: usize) -> Option<Cont> {
        self.conversation.transcript_cont(row)
    }

    /// The ends of the selection of the transcript, each a row and a char (PANES-50).
    pub fn transcript_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.conversation.transcript_selection()
    }

    /// The shell block under the cursor of the transcript, in the rows of the last fit (TERM-11).
    pub fn transcript_block(&self) -> Option<String> {
        self.conversation.transcript_block()
    }

    /// A shell block is under the cursor of the transcript in the rows that the view draws: the
    /// status bar names its key (TERM-11, VIEW-1).
    pub fn shows_block(&self) -> bool {
        self.conversation.shows_block()
    }

    /// The texts in which the root looks for the link under the cursor of the transcript, each
    /// with the char of the cursor in it (LINK-1, ADR 0031); none without a row there.
    pub fn link_texts(&self) -> Option<Vec<(String, usize)>> {
        self.conversation.link_texts()
    }

    /// The time of the next row of the scroll of the transcript to the end at `now` (PANES-65).
    pub fn follow_at(&self, now: Instant) -> Option<Instant> {
        self.conversation.follow_at(now)
    }
}

#[cfg(test)]
#[path = "view_reads_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "view_tests.rs"]
mod view_tests;
