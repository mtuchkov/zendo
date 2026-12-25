//! The view functions of the chat pane (VIEW-1, step S6): the rows after the items as a fit lays
//! them.
use super::transcript::lay::Known;
use super::{Agent, Msg, Out};
use crate::core::app::ChatView;
use crate::core::shared::At;
use crate::core::shared::agent::AfterFacts;
use crate::core::shared::theme::Theme;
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
}
