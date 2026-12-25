//! The view functions of the chat pane, which the view and the code asks of the root call (VIEW-1,
//! DOC-3, step S6): the window of the transcript, the end of the thread in the session view that
//! waits, the rows that they show, and the rows after the items as a fit lays them.
use super::transcript::lay::Known;
use super::transcript::{ChatView, Drawn, Shown};
use super::{Agent, Msg, Out};
use crate::core::shared::At;
use crate::core::shared::agent::AfterFacts;
use crate::core::shared::paint::ChatLook;
use crate::core::shared::theme::Theme;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;

impl Agent {
    /// What the group knows for the rows after the items of a thread, with the Claude Code session
    /// of the terminal `slot` (SESSIONS-20).
    pub(super) fn known(&self, slot: usize) -> Known {
        (
            self.agent_down(),
            self.agent_starts(),
            self.slot_state(slot),
            self.born(),
        )
    }

    /// The view lays the rows after the items of the thread `key`, `w` wide, from the facts of the
    /// root and from what the group knows: those of the chat pane (`pane`), else those of the
    /// session view that waits (MODEL-7, HANDOFF-1).
    pub(super) fn lay_after(
        &mut self,
        (key, w, pane): (String, usize, bool),
        facts: Box<AfterFacts>,
        at: At,
        out: &mut Vec<Out>,
    ) {
        let known = self.known(facts.slot);
        let msg = Msg::view_lay((key, w, pane), facts, known, at.instant);
        self.route(msg, at, out);
    }

    /// The rows after the items of the thread `key`, `w` wide, laid from the facts of the root as a
    /// fit lays them, in the colors of `t` with their places filled at `now`: those of the chat
    /// pane (`pane`), else those of the session view that waits (MODEL-7, VIEW-8, KEYMAP-11).
    pub fn after_lines(
        &self,
        (key, w, pane): (&str, usize, bool),
        facts: &AfterFacts,
        (t, now): (&Theme, At),
    ) -> Vec<Line<'static>> {
        let known = self.known(facts.slot);
        ChatView::after_lines(&self.threads, (key, w, pane), (facts, known), (t, now))
    }

    /// The rows of the end of the thread `key` in the session view that waits, with the clocks and
    /// the places at `now`: the root builds the asks of their code on them (HANDOFF-1, DOC-3).
    pub fn chat_tail(&self, key: &str, now: At) -> Shown<'_> {
        self.view.tail(key, &self.threads, now)
    }

    /// The rows that the chat pane draws, and the first row of its window of `h` rows; while the
    /// transcript has the keys (`on`), the window follows its cursor (VIEW-1, DOC-3).
    pub fn chat_window(&self, h: usize, on: bool) -> (Shown<'_>, usize) {
        let rows = self.view.rows(&self.threads).drawn();
        let start = self.view.start_rows(&rows, h, on);
        (rows, start)
    }

    /// The window of the thread `key` of the chat pane in `body`, `w` wide; `hold`: its rows stay
    /// frozen (PANES-51); `focused`: the chat has the focus, so a transcript with the keys shows
    /// its cursor and its selection (PANES-46). It tells what the cache of the frame keeps.
    pub fn draw_transcript(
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
    pub fn tail_lines(&self, key: &str, n: usize, look: ChatLook) -> Vec<Line<'static>> {
        self.view.tail_lines((&self.threads, key, n), look)
    }
}

#[cfg(test)]
#[path = "chat_draw_tests.rs"]
mod cases;
