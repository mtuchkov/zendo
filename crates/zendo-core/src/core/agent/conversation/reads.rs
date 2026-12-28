//! The facts and the views of the threads and of the view of the chat pane, which the agent group
//! gives the root (COMP-11).
use super::Conversation;
use super::hold::{HOLD_AGAIN, Hold};
#[cfg(test)]
use super::transcript::ChatView;
use super::transcript::{Drawn, Shown, Threads};
use crate::core::shared::At;
use crate::core::shared::agent::Held;
use crate::core::shared::paint::ChatLook;
use crate::core::shared::row_map;
use crate::core::shared::{Ask, Item};
use crate::text::rejoin::Cont;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use std::time::Instant;

impl Conversation {
    /// The chat pane is open (PANES-15).
    pub(in crate::core::agent) fn chat_shown(&self) -> bool {
        self.view.shown()
    }

    /// The thread shown regardless of the note, until the unpin.
    pub(in crate::core::agent) fn chat_pinned(&self) -> Option<&str> {
        self.view.pinned()
    }

    /// The transcript has the keys (PANES-46).
    pub(in crate::core::agent) fn transcript_on(&self) -> bool {
        self.view.on()
    }

    /// The row and the char of the cursor of the transcript (PANES-46).
    pub(in crate::core::agent) fn transcript_cursor(&self) -> (usize, usize) {
        self.view.cursor_at()
    }

    /// The selection of the transcript holds text: its ends differ (PANES-50).
    pub(in crate::core::agent) fn transcript_selects(&self) -> bool {
        self.view.selects()
    }

    /// The selected text of the transcript, or the message under its cursor, in the rows of the
    /// last fit: the root sends `settle_selection` first, so that its rows have their counts
    /// (PANES-50).
    pub(in crate::core::agent) fn transcript_text(&self) -> String {
        self.view.text(&self.threads)
    }

    /// The number of the rows of the transcript in the last fit (VIEW-4).
    pub(in crate::core::agent) fn transcript_rows(&self) -> usize {
        self.view.rows(&self.threads).len()
    }

    /// The text of the row `row` of the transcript in the last fit (PANES-50).
    pub(in crate::core::agent) fn transcript_row(&self, row: usize) -> String {
        self.view.row_text(&self.threads, row)
    }

    /// How the row `row` of the transcript continues the row above it (PANES-70).
    pub(in crate::core::agent) fn transcript_cont(&self, row: usize) -> Option<Cont> {
        self.view.row_cont(&self.threads, row)
    }

    /// The ends of the selection of the transcript, each a row and a char (PANES-50).
    pub(in crate::core::agent) fn transcript_selection(
        &self,
    ) -> Option<((usize, usize), (usize, usize))> {
        self.view.selection()
    }

    /// The shell block under the cursor of the transcript, in the rows of the last fit (TERM-11).
    pub(in crate::core::agent) fn transcript_block(&self) -> Option<String> {
        self.view.block(&self.threads)
    }

    /// A shell block is under the cursor of the transcript in the rows that the view draws: the
    /// status bar names its key (TERM-11, VIEW-1).
    pub(in crate::core::agent) fn shows_block(&self) -> bool {
        self.view.shows_block(&self.threads)
    }

    /// The texts in which the root looks for the link under the cursor of the transcript, each
    /// with the char of the cursor in it (LINK-1, ADR 0031); none without a row there.
    pub(in crate::core::agent) fn link_texts(&self) -> Option<Vec<(String, usize)>> {
        self.view
            .link_texts(&self.threads, row_map::shown_to_source_in)
    }

    /// The time of the next row of the scroll of the transcript to the end at `now` (PANES-65).
    pub(in crate::core::agent) fn follow_at(&self, now: Instant) -> Option<Instant> {
        self.view.follow_time(&self.threads, now)
    }
}

impl Conversation {
    /// The rows of the end of the thread `key` in the session view that waits, with the clocks and
    /// the places at `now`: the root builds the asks of their code on them (HANDOFF-1, DOC-3).
    pub(in crate::core::agent) fn chat_tail(&self, key: &str, now: At) -> Shown<'_> {
        self.view.tail(key, &self.threads, now)
    }

    /// The rows that the chat pane draws, and the first row of its window of `h` rows; while the
    /// transcript has the keys (`on`), the window follows its cursor (VIEW-1, DOC-3).
    pub(in crate::core::agent) fn chat_window(&self, h: usize, on: bool) -> (Shown<'_>, usize) {
        let rows = self.view.rows(&self.threads).drawn();
        let start = self.view.start_rows(&rows, h, on);
        (rows, start)
    }

    /// The window of the thread `key` of the chat pane in `body`, `w` wide; `hold`: its rows stay
    /// frozen (PANES-51); `focused`: the chat has the focus, so a transcript with the keys shows
    /// its cursor and its selection (PANES-46). It tells what the cache of the frame keeps.
    pub(in crate::core::agent) fn draw(
        &self,
        f: &mut Frame,
        at: (Rect, usize),
        (key, hold, focused): (&str, bool, bool),
        look: ChatLook,
    ) -> Drawn {
        self.view
            .draw(f, at, (&self.threads, key, hold, focused), look)
    }

    /// The last `n` rows of the thread `key` for the session view that waits (HANDOFF-1).
    pub(in crate::core::agent) fn tail_lines(
        &self,
        key: &str,
        n: usize,
        look: ChatLook,
    ) -> Vec<Line<'static>> {
        self.view.tail_lines((&self.threads, key, n), look)
    }
}

impl Conversation {
    /// The title of the step of the thread `key` under the cursor, and what `a` puts into the
    /// question for it: its title, its input, its exit code and the end of its output; none
    /// without a step or while the transcript selects (INTER-10).
    pub(in crate::core::agent) fn step_chip(&self, key: &str) -> Option<(String, String)> {
        self.view.step_chip(&self.threads, key)
    }
}

impl Conversation {
    /// The agent answers in a chat thread.
    pub(in crate::core::agent) fn answers(&self) -> bool {
        self.threads.any_busy()
    }

    /// The chat threads: their items, turns and queues.
    pub(in crate::core::agent) fn threads(&self) -> &Threads {
        &self.threads
    }

    /// The question that the thread `key` asks, while one waits for the user (ACT-5).
    pub(in crate::core::agent) fn asking(&self, key: &str) -> Option<&Ask> {
        self.threads.get(key).and_then(|t| t.asking())
    }

    /// Questions of the thread `key` wait in its queue (CLAUDE-66).
    pub(in crate::core::agent) fn queued(&self, key: &str) -> bool {
        self.threads
            .get(key)
            .is_some_and(|t| !t.waiting_messages().is_empty())
    }

    /// The last question of the user in the thread `key`.
    pub(in crate::core::agent) fn last_question(&self, key: &str) -> Option<String> {
        let items = &self.threads.get(key)?.items;
        items.iter().rev().find_map(|i| match i {
            Item::User(q) | Item::Steered(q) => Some(q.clone()),
            _ => None,
        })
    }

    /// The Claude session of the thread `key`, while it has one.
    pub(in crate::core::agent) fn thread_session(&self, key: &str) -> Option<String> {
        self.threads.get(key)?.session.clone()
    }

    /// The session view that waits for the end of a turn (HANDOFF-1).
    pub(in crate::core::agent) fn hold(&self) -> Option<Held> {
        self.hold.as_ref().map(Hold::view)
    }

    /// The time from which a second `ctrl-o` holds again after a stop: the screen wakes then
    /// (HANDOFF-1, VIEW-9).
    pub(in crate::core::agent) fn hold_again_at(&self) -> Option<Instant> {
        let stopped = self.hold.as_ref().and_then(Hold::stopped)?;
        Some(stopped + HOLD_AGAIN)
    }
}

/// What the tests of the agent group read of the view of the chat pane.
#[cfg(test)]
impl Conversation {
    /// The view of the chat pane, to read it in a test.
    pub(in crate::core::agent) fn view_in_test(&self) -> &ChatView {
        &self.view
    }
}

#[cfg(test)]
#[path = "steps_at_tests.rs"]
mod steps_tests;
